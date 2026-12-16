//! Port of `PersistentObjectFactory`, with what it inherits from
//! `ObjectFactory` and `Factory`: a factory of objects that it persists.
//!
//! A PHP factory is a subclass that gives `class()` and `defaults()`; a
//! Rust factory is a [`FactoryDefinition`]. The static helpers
//! (`createOne()`, `createMany()`, `new()`) are
//! [`PersistentObjectFactory::create_one`] and its neighbours, which take
//! the definition.
//!
//! Not ported: the factory registry (`Configuration::$factories`),
//! `reuse()`, sequences and ranges, the repository helpers (`find()`,
//! `random()`, `repository()`, ...), Doctrine events scopes
//! (`withoutDoctrineEvents()`), auto-refresh, data providers, Foundry's
//! events, and the wiring of the inverse side of bidirectional
//! relationships (a factory that needs it fails with a
//! `LogicException`).
//!
//! Upstream: zenstruck/foundry src/Persistence/PersistentObjectFactory.php src/ObjectFactory.php src/Factory.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory's definition and hooks are shared by its clones (Arc), as PHP clones share them"
)]

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};
use std::{fmt, mem};

use faker::Generator;
use php_value::object::EnumCase;
use php_value::{Key, Object, PhpArray, PhpObject, Thrown, Value};

use super::factory_collection::FactoryCollection;
use super::persist_mode::PersistMode;
use super::persistence_manager::AfterPersistCallback;
use super::relationship::RelationshipMetadata;
use crate::configuration::Configuration;
use crate::exception::{logic, not_ported};
use crate::lazy_value::LazyValue;
use crate::object::hydrator;
use crate::object::instantiator::Instantiator;
use crate::poison::ignore_poison;

/// `array|callable $attributes`: an array, or a callable that gets the
/// index of the object in its collection.
#[derive(Clone)]
pub enum Attributes {
    /// An array of attributes.
    Array(PhpArray),
    /// `callable(int): array`.
    Callable(Arc<dyn Fn(i64) -> Result<PhpArray, Thrown> + Send + Sync>),
}

impl fmt::Debug for Attributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Array(array) => f.debug_tuple("Array").field(array).finish(),
            Self::Callable(_) => f.write_str("Callable"),
        }
    }
}

impl Default for Attributes {
    fn default() -> Self {
        Self::Array(PhpArray::new())
    }
}

impl From<PhpArray> for Attributes {
    fn from(array: PhpArray) -> Self {
        Self::Array(array)
    }
}

impl Attributes {
    /// `callable(int): array` attributes.
    pub fn callable(
        callable: impl Fn(i64) -> Result<PhpArray, Thrown> + Send + Sync + 'static,
    ) -> Self {
        Self::Callable(Arc::new(callable))
    }

    /// `is_callable($attr) ? $attr($index) : $attr`.
    fn resolve(&self, index: i64) -> Result<PhpArray, Thrown> {
        match self {
            Self::Array(array) => Ok(array.clone()),
            Self::Callable(callable) => callable(index),
        }
    }
}

/// What a PHP factory subclass gives: its class, the class of its
/// objects, and the defaults of their attributes.
pub trait FactoryDefinition: Send + Sync + 'static {
    /// `static::class`: the factory's class.
    fn factory_class(&self) -> &str;

    /// `static::class()`: the class of the objects.
    fn class(&self) -> &str;

    /// `defaults()`.
    ///
    /// # Errors
    ///
    /// What the defaults throw.
    fn defaults(&self) -> Result<Attributes, Thrown>;

    /// `initialize()`: the factory's states.
    ///
    /// # Errors
    ///
    /// What the initialization throws.
    fn initialize(
        &self,
        factory: PersistentObjectFactory,
    ) -> Result<PersistentObjectFactory, Thrown> {
        Ok(factory)
    }
}

/// A `beforeInstantiate()` hook: `($parameters, $class, $factory)`.
pub type BeforeInstantiate =
    Arc<dyn Fn(PhpArray, &str, &PersistentObjectFactory) -> Result<PhpArray, Thrown> + Send + Sync>;

/// An `afterInstantiate()` hook: `($object, $parameters, $factory)`.
pub type AfterInstantiate =
    Arc<dyn Fn(&Object, &PhpArray, &PersistentObjectFactory) -> Result<(), Thrown> + Send + Sync>;

/// An `afterPersist()` hook: `($object, $parameters, $factory)`; `false`
/// means no flush after it.
pub type AfterPersist = Arc<
    dyn Fn(&Object, &PhpArray, &PersistentObjectFactory) -> Result<Value, Thrown> + Send + Sync,
>;

/// The hooks by priority (`krsort`: the highest first).
type Hooks<T> = BTreeMap<i64, Vec<T>>;

/// The hooks in the order PHP runs them: `array_merge(...$hooks)` after
/// `krsort($hooks)`.
fn ordered<T: Clone>(hooks: &Hooks<T>) -> Vec<T> {
    hooks
        .iter()
        .rev()
        .flat_map(|(_, hooks)| hooks.iter().cloned())
        .collect()
}

/// `PersistentObjectFactory::PRIORITY_SCHEDULE_FOR_INSERT`.
pub const PRIORITY_SCHEDULE_FOR_INSERT: i64 = -10;

/// `Zenstruck\Foundry\Persistence\PersistentObjectFactory`.
#[expect(clippy::struct_excessive_bools, reason = "upstream's flags")]
#[derive(Clone)]
pub struct PersistentObjectFactory {
    definition: Arc<dyn FactoryDefinition>,
    attributes: Vec<Attributes>,
    before_instantiate: Hooks<BeforeInstantiate>,
    after_instantiate: Hooks<AfterInstantiate>,
    instantiator: Option<Instantiator>,
    persist: PersistMode,
    after_persist: Hooks<AfterPersist>,
    is_root_factory: bool,
    /// An outer factory's Doctrine events scope is open.
    in_events_scope: bool,
    /// `$inverseRelationshipCallbacks`: what the normalization of the
    /// parameters left for the new object. Clones share it; a `create()`
    /// takes them all in its `afterInstantiate()` hook.
    inverse_relationship_callbacks: Arc<Mutex<Vec<InverseRelationshipCallback>>>,
}

/// An inverse relationship callback: wires the new object on the other
/// side of a relationship.
type InverseRelationshipCallback = Box<dyn FnOnce(&Object) -> Result<(), Thrown> + Send>;

/// `PersistentObjectFactory`'s priority of the hook that runs the inverse
/// relationship callbacks.
const PRIORITY_INVERSE_RELATIONSHIP_CALLBACKS: i64 = 1000;

impl fmt::Debug for PersistentObjectFactory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PersistentObjectFactory")
            .field("factory_class", &self.definition.factory_class())
            .field("class", &self.definition.class())
            .field("attributes", &self.attributes)
            .field("persist", &self.persist)
            .field("is_root_factory", &self.is_root_factory)
            .finish_non_exhaustive()
    }
}

impl PersistentObjectFactory {
    /// `Factory::new($attributes)`.
    ///
    /// # Errors
    ///
    /// What the definition's `initialize()` throws.
    pub fn new(
        definition: Arc<dyn FactoryDefinition>,
        attributes: Attributes,
    ) -> Result<Self, Thrown> {
        let factory = Self {
            definition,
            attributes: Vec::new(),
            before_instantiate: BTreeMap::new(),
            after_instantiate: BTreeMap::new(),
            instantiator: None,
            persist: PersistMode::Persist,
            after_persist: BTreeMap::new(),
            is_root_factory: true,
            in_events_scope: false,
            inverse_relationship_callbacks: Arc::default(),
        };

        let definition = Arc::clone(&factory.definition);
        Ok(definition
            .initialize(factory.initialize_internal())?
            .with(attributes))
    }

    /// `Factory::createOne($attributes)`.
    ///
    /// # Errors
    ///
    /// What the creation throws.
    pub fn create_one(
        definition: Arc<dyn FactoryDefinition>,
        attributes: Attributes,
    ) -> Result<Object, Thrown> {
        Self::new(definition, Attributes::default())?.create(attributes)
    }

    /// `Factory::createMany($number, $attributes)`.
    ///
    /// # Errors
    ///
    /// What the creation throws.
    pub fn create_many(
        definition: Arc<dyn FactoryDefinition>,
        number: usize,
        attributes: Attributes,
    ) -> Result<Vec<Object>, Thrown> {
        Self::new(definition, Attributes::default())?
            .many(number)?
            .create(attributes)
    }

    /// `static::class`.
    #[must_use]
    pub fn factory_class(&self) -> &str {
        self.definition.factory_class()
    }

    /// `static::class()`.
    #[must_use]
    pub fn class(&self) -> &str {
        self.definition.class()
    }

    /// `Factory::faker()`.
    ///
    /// # Errors
    ///
    /// `FoundryNotBooted`.
    pub fn faker() -> Result<Arc<Generator>, Thrown> {
        Ok(Configuration::instance()?.faker())
    }

    /// The factory as a PHP value (a factory in the attributes of another).
    #[must_use]
    pub fn value(&self) -> Value {
        Value::new_object(FactoryObject(self.clone()))
    }

    /// The factory a value is.
    #[must_use]
    pub fn of(value: &Value) -> Option<&Self> {
        value
            .as_object()?
            .downcast_ref::<FactoryObject>()
            .map(|object| &object.0)
    }

    /// `many($count)`.
    ///
    /// # Errors
    ///
    /// `FoundryNotBooted`... from the persist mode.
    pub fn many(&self, count: usize) -> Result<FactoryCollection, Thrown> {
        FactoryCollection::many(self.clone(), count)
    }

    /// `with($attributes)`.
    #[must_use]
    pub fn with(&self, attributes: Attributes) -> Self {
        let mut clone = self.clone();
        clone.attributes.push(attributes);
        clone
    }

    /// `instantiateWith($instantiator)`.
    #[must_use]
    pub fn instantiate_with(&self, instantiator: Instantiator) -> Self {
        let mut clone = self.clone();
        clone.instantiator = Some(instantiator);
        clone
    }

    /// `instantiator()`.
    ///
    /// # Errors
    ///
    /// `FoundryNotBooted`.
    pub fn instantiator(&self) -> Result<Instantiator, Thrown> {
        match &self.instantiator {
            Some(instantiator) => Ok(instantiator.clone()),
            None => Ok(Configuration::instance()?.instantiator.clone()),
        }
    }

    /// `beforeInstantiate($callback, $priority)`.
    #[must_use]
    pub fn before_instantiate(&self, callback: BeforeInstantiate, priority: i64) -> Self {
        let mut clone = self.clone();
        clone
            .before_instantiate
            .entry(priority)
            .or_default()
            .push(callback);
        clone
    }

    /// `afterInstantiate($callback, $priority)`.
    #[must_use]
    pub fn after_instantiate(&self, callback: AfterInstantiate, priority: i64) -> Self {
        let mut clone = self.clone();
        clone
            .after_instantiate
            .entry(priority)
            .or_default()
            .push(callback);
        clone
    }

    /// `afterPersist($callback, $priority)`.
    #[must_use]
    pub fn after_persist(&self, callback: AfterPersist, priority: i64) -> Self {
        let mut clone = self.clone();
        clone
            .after_persist
            .entry(priority)
            .or_default()
            .push(callback);
        clone
    }

    /// `andPersist()`.
    #[must_use]
    pub fn and_persist(&self) -> Self {
        self.with_persist_mode(PersistMode::Persist)
    }

    /// `withoutPersisting()`.
    #[must_use]
    pub fn without_persisting(&self) -> Self {
        self.with_persist_mode(PersistMode::WithoutPersisting)
    }

    /// `withPersistMode($persistMode)`.
    #[must_use]
    pub fn with_persist_mode(&self, persist_mode: PersistMode) -> Self {
        let mut clone = self.clone();
        clone.persist = persist_mode;
        clone
    }

    /// `notRootFactory()`.
    #[must_use]
    pub fn not_root_factory(&self) -> Self {
        let mut clone = self.clone();
        clone.is_root_factory = false;
        clone
    }

    /// `withDoctrineEventsScope($scope)` with the scope of an outer
    /// factory.
    fn in_outer_events_scope(&self) -> Self {
        let mut clone = self.clone();
        clone.in_events_scope = true;
        clone
    }

    /// `persistMode()`.
    ///
    /// # Errors
    ///
    /// What booting Foundry throws (but `FoundryNotBooted`).
    pub fn persist_mode(&self) -> Result<PersistMode, Thrown> {
        Ok(
            if is_persistence_enabled()? && !Configuration::instance()?.is_in_memory_enabled() {
                self.persist
            } else {
                PersistMode::WithoutPersisting
            },
        )
    }

    /// `isPersisting()`.
    ///
    /// # Errors
    ///
    /// What booting Foundry throws (but `FoundryNotBooted`).
    pub fn is_persisting(&self) -> Result<bool, Thrown> {
        Ok(self.persist_mode()?.is_persisting())
    }

    /// `create($attributes)`.
    ///
    /// # Errors
    ///
    /// What the creation or Doctrine throws.
    pub fn create(&self, attributes: Attributes) -> Result<Object, Thrown> {
        let configuration = Configuration::instance()?;

        if !configuration.is_persistence_available() {
            return self.do_create(attributes);
        }

        // a scope opened here must be closed here, once the root flush is done
        let owned_scope = !self.in_events_scope;

        let result = self.do_create(attributes);
        if result.is_err() && owned_scope {
            configuration.persistence()?.discard_scheduled();
        }
        result
    }

    /// `doCreate($attributes)`.
    fn do_create(&self, attributes: Attributes) -> Result<Object, Thrown> {
        let configuration = Configuration::instance()?;

        let object = self.object_create(attributes)?;

        if self.persist_mode()? != PersistMode::Persist {
            return Ok(object);
        }

        if configuration.flush_once && !self.is_root_factory {
            return Ok(object);
        }

        if !configuration.is_persistence_available() {
            return Err(logic("Persistence cannot be used in unit tests."));
        }

        configuration.persistence()?.save(&object)?;

        Ok(object)
    }

    /// `ObjectFactory::create($attributes)`.
    fn object_create(&self, attributes: Attributes) -> Result<Object, Thrown> {
        let mut parameters = self.normalize_attributes(attributes)?;

        for hook in ordered(&self.before_instantiate) {
            parameters = hook(parameters, self.class(), self)?;
        }

        let parameters = self.normalize_parameters(&parameters)?;

        let object = self.instantiator()?.invoke(&parameters, self.class())?;

        for hook in ordered(&self.after_instantiate) {
            hook(&object, &parameters, self)?;
        }

        Ok(object)
    }

    /// `normalizeAttributes($attributes)`.
    fn normalize_attributes(&self, attributes: Attributes) -> Result<PhpArray, Thrown> {
        let mut merged_attributes = vec![self.definition.defaults()?];
        merged_attributes.extend(self.attributes.iter().cloned());
        merged_attributes.push(attributes);

        let mut index = 1;

        // find if an index was set by factory collection
        let index_key = Key::from("__index");
        if let Some(position) = merged_attributes.iter().position(|attr| {
            matches!(attr, Attributes::Array(array) if array.get(&index_key).is_some_and(|value| !value.is_null()))
        }) {
            if let Attributes::Array(array) = &merged_attributes[position]
                && let Some(Value::Int(value)) = array.get(&index_key)
            {
                index = *value;
            }
            merged_attributes.remove(position);
        }

        let mut resolved = Vec::with_capacity(merged_attributes.len());
        for attr in &merged_attributes {
            resolved.push(attr.resolve(index)?);
        }
        Ok(array_merge(&resolved))
    }

    /// `normalizeParameters($parameters)`.
    fn normalize_parameters(&self, parameters: &PhpArray) -> Result<PhpArray, Thrown> {
        let mut normalized = PhpArray::new();
        for (key, value) in parameters.iter() {
            let field = String::from_utf8_lossy(&key.bytes()).into_owned();
            normalized.insert(
                key.clone(),
                self.normalize_parameter(&field, value.clone())?,
            );
        }
        Ok(normalized)
    }

    /// `normalizeParameter($field, $value)` (`PersistentObjectFactory`).
    fn normalize_parameter(&self, field: &str, value: Value) -> Result<Value, Thrown> {
        let configuration = Configuration::instance()?;
        if !configuration.is_persistence_available() {
            return self.normalize_parameter_base(field, value);
        }

        let mut value = value;
        if let Some(factory) = Self::of(&value) {
            let factory = factory
                .with_persist_mode(self.persist)
                .not_root_factory()
                .in_outer_events_scope();

            let relationship_metadata = configuration
                .persistence()?
                .bidirectional_relationship_metadata(self.class(), factory.class(), field)?;

            // handle inverse OneToOne
            if let Some(RelationshipMetadata::OneToOne {
                is_owning: false, ..
            }) = relationship_metadata
            {
                return Err(not_ported(
                    "The inverse side of a OneToOne relationship in a factory",
                ));
            }

            value = factory.value();
        }

        self.normalize_parameter_base(field, value)
    }

    /// `Factory::normalizeParameter($field, $value)`.
    fn normalize_parameter_base(&self, field: &str, value: Value) -> Result<Value, Thrown> {
        let mut value = value;

        if let Some(lazy) = LazyValue::of(&value) {
            value = lazy.invoke()?;
        }

        if let Some(factory) = Self::of(&value) {
            value = Value::Object(factory.create(Attributes::default())?);
        }

        if let Value::Array(array) = &value
            && FactoryCollection::accepts(array)
        {
            let collection = FactoryCollection::from_factories_list(array)?;
            value = Value::Array(self.normalize_collection(field, collection)?);
        }

        match value {
            Value::Array(array) => {
                let mut normalized = PhpArray::new();
                for (key, item) in array.iter() {
                    normalized.insert(key.clone(), self.normalize_parameter(field, item.clone())?);
                }
                Ok(Value::Array(normalized))
            }
            Value::Object(object) => Ok(Value::Object(self.normalize_object(field, object)?)),
            value => Ok(value),
        }
    }

    /// `normalizeCollection($field, $collection)`.
    fn normalize_collection(
        &self,
        field: &str,
        collection: FactoryCollection,
    ) -> Result<PhpArray, Thrown> {
        let mut collection = collection;
        let configuration = Configuration::instance()?;
        if configuration.is_persistence_available() {
            let inverse_relationship_metadata = configuration
                .persistence()?
                .bidirectional_relationship_metadata(
                    self.class(),
                    collection.factory.class(),
                    field,
                )?;

            collection = collection.not_root_factory();

            if let Some(RelationshipMetadata::OneToMany { .. }) = inverse_relationship_metadata {
                return Err(not_ported(
                    "The inverse side of a OneToMany relationship in a factory",
                ));
            }
        }

        let mut normalized = Vec::new();
        for factory in collection.all()? {
            normalized.push(self.normalize_parameter(field, factory.value())?);
        }
        Ok(PhpArray::list(normalized))
    }

    /// `normalizeObject($field, $object)`.
    fn normalize_object(&self, field: &str, object: Object) -> Result<Object, Thrown> {
        let configuration = Configuration::instance()?;

        if !configuration.is_persistence_available() {
            return Ok(object);
        }

        let persistence_manager = configuration.persistence()?;

        if !persistence_manager.has_persistence_for(&object)? {
            return Ok(object);
        }

        let inverse_relationship = persistence_manager.bidirectional_relationship_metadata(
            self.class(),
            object.class(),
            field,
        )?;

        match inverse_relationship {
            Some(RelationshipMetadata::OneToOne { .. }) => {
                return Err(not_ported(
                    "The inverse side of a OneToOne relationship in a factory",
                ));
            }
            Some(RelationshipMetadata::ManyToOne {
                inverse_field,
                collection_index_by_path,
            }) => {
                // `skipInverseWiringFor()` is not ported: no field is skipped
                let inverse_object = object.clone();
                self.push_inverse_relationship_callback(Box::new(move |new_object| {
                    let key = match &collection_index_by_path {
                        Some(path) => index_key(new_object, path)?,
                        None => None,
                    };
                    hydrator::add(
                        &inverse_object,
                        &inverse_field,
                        &Value::Object(new_object.clone()),
                        key,
                    )
                }));
            }
            _ => {}
        }

        if !self.is_persisting()? {
            return Ok(object);
        }

        if !persistence_manager.is_persisted(&object)? {
            persistence_manager.schedule_for_insert(&object, Vec::new());
            return Ok(object);
        }

        // swap a detached object for its managed instance; a managed one is used as-is
        persistence_manager.reattach(&object)
    }

    /// `initializeInternal()`: schedules every new object for insert
    /// right after instantiation.
    fn initialize_internal(self) -> Self {
        self.after_instantiate(Arc::new(schedule_for_insert), PRIORITY_SCHEDULE_FOR_INSERT)
            // Always register the callback that executes inverse relationship callbacks.
            // This is needed even when Foundry is not booted (e.g., when factories are created in data providers
            // without the PHPUnit extension), because the callbacks are populated later during create().
            .after_instantiate(
                Arc::new(|object, _parameters, factory_used| {
                    let temp_after_instantiate_callbacks =
                        mem::take(&mut *lock(&factory_used.inverse_relationship_callbacks));
                    for temp_after_instantiate_callback in temp_after_instantiate_callbacks {
                        temp_after_instantiate_callback(object)?;
                    }
                    Ok(())
                }),
                PRIORITY_INVERSE_RELATIONSHIP_CALLBACKS,
            )
    }

    /// `$this->inverseRelationshipCallbacks[] = $callback`.
    fn push_inverse_relationship_callback(&self, callback: InverseRelationshipCallback) {
        lock(&self.inverse_relationship_callbacks).push(callback);
    }
}

/// The `afterInstantiate()` hook of `initializeInternal()`.
fn schedule_for_insert(
    object: &Object,
    parameters: &PhpArray,
    factory_used: &PersistentObjectFactory,
) -> Result<(), Thrown> {
    if !factory_used.is_persisting()? {
        return Ok(());
    }

    let mut after_persist_callbacks: Vec<AfterPersistCallback> = Vec::new();
    for after_persist in ordered(&factory_used.after_persist) {
        let object = object.clone();
        let parameters = parameters.clone();
        let factory = factory_used.clone();
        after_persist_callbacks.push(Box::new(move || {
            // this condition is needed to avoid BC breaks: only avoid flush if the callback explicitly returns false
            Ok(!matches!(
                after_persist(&object, &parameters, &factory)?,
                Value::Bool(false)
            ))
        }));
    }

    let configuration = Configuration::instance()?;
    let persistence_manager = configuration.persistence()?;
    persistence_manager.schedule_for_insert(object, after_persist_callbacks);

    // the root factory's hook is the single point where the whole object graph
    // is guaranteed instantiated and wired: persist everything now
    if factory_used.is_root_factory && factory_used.persist_mode()? == PersistMode::Persist {
        persistence_manager.persist_scheduled()?;
    }

    Ok(())
}

/// The inverse relationship callbacks, locked.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(ignore_poison)
}

/// `indexKey($object, $indexByPath)`: null when the key is not known yet
/// (ie: an auto-generated id not flushed yet).
fn index_key(object: &Object, index_by_path: &[String]) -> Result<Option<Key>, Thrown> {
    let mut key = Value::Object(object.clone());
    for property in index_by_path {
        key = match &key {
            Value::Object(value) => hydrator::get(value, property)?,
            _ => Value::Null,
        };
    }

    Ok(match &key {
        Value::Int(int) => Some(Key::Int(*int)),
        Value::String(string) => Some(Key::from(string.clone())),
        Value::Object(object) => {
            match object.downcast_ref::<EnumCase>().and_then(EnumCase::value) {
                Some(Value::Int(int)) => Some(Key::Int(*int)),
                Some(Value::String(string)) => Some(Key::from(string.clone())),
                _ => key.to_php_string_or_stringable().map(Key::from),
            }
        }
        _ => None,
    })
}

/// `isPersistenceEnabled()`: `false` when Foundry is not booted.
fn is_persistence_enabled() -> Result<bool, Thrown> {
    match Configuration::instance() {
        Ok(configuration) => Ok(configuration.is_persistence_enabled()),
        Err(e) if e.class == "Zenstruck\\Foundry\\Exception\\FoundryNotBooted" => Ok(false),
        Err(e) => Err(e),
    }
}

/// `array_merge(...$arrays)`: string keys overwrite, integer keys are
/// renumbered.
fn array_merge(arrays: &[PhpArray]) -> PhpArray {
    let mut merged = PhpArray::new();
    let mut next = 0;
    for array in arrays {
        for (key, value) in array.iter() {
            match key {
                Key::Int(_) => {
                    merged.insert(Key::Int(next), value.clone());
                    next += 1;
                }
                Key::Str(_) => merged.insert(key.clone(), value.clone()),
            }
        }
    }
    merged
}

/// A factory as a PHP object.
#[derive(Debug)]
struct FactoryObject(PersistentObjectFactory);

impl PhpObject for FactoryObject {
    fn class(&self) -> &str {
        self.0.factory_class()
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        [
            "Zenstruck\\Foundry\\Factory",
            "Zenstruck\\Foundry\\ObjectFactory",
            "Zenstruck\\Foundry\\Persistence\\PersistentObjectFactory",
        ]
        .iter()
        .any(|parent| parent.eq_ignore_ascii_case(class.trim_start_matches('\\')))
    }
}

#[cfg(test)]
mod tests {
    use php_value::{PhpArray, Value, php_array};

    use super::array_merge;

    #[test]
    fn array_merge_overwrites_string_keys_and_renumbers_int_keys() {
        let merged = array_merge(&[
            php_array!["name" => "a", 5 => "x"],
            php_array!["name" => "b", 9 => "y"],
        ]);
        let expected: PhpArray = php_array!["name" => "b", 0 => "x", 1 => "y"];
        assert_eq!(Value::Array(merged), Value::Array(expected));
    }
}

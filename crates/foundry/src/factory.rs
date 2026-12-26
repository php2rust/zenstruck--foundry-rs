//! Port of `Factory`: what every factory has (the attributes and their
//! normalization, collections, the static create helpers).
//!
//! PHP's factories are a class hierarchy: `Factory`, its subclasses
//! `ArrayFactory` and `ObjectFactory`, and `ObjectFactory`'s subclass
//! `PersistentObjectFactory`; a user's factory extends one of them and
//! gives `defaults()` (and `class()` for an object factory). Here a
//! factory is one type, [`Factory`], whose [`FactoryDefinition`] is the
//! user's subclass: its kind ([`FactoryKind`]) says which of upstream's
//! classes it extends, and the methods each class overrides dispatch on
//! it. The behaviour of each class is in its own module:
//! `array_factory`, `object_factory` and
//! `persistence::persistent_object_factory`.
//!
//! The static helpers (`createOne()`, `createMany()`, `createRange()`,
//! `createSequence()`, `new()`) take the definition; `__callStatic()` and
//! `__call()` are [`Factory::call_static`] and [`Factory::call`]. A
//! subclass's own methods (its states) are [`FactoryMethod`]s, which
//! `FactoryCollection::applyStateMethod()` reflects and calls.
//!
//! Upstream: zenstruck/foundry src/Factory.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory's definition and hooks are shared by its clones (Arc), as PHP clones share them"
)]

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::{fmt, mem};

use php2rs_compatibility_tools::value::{Key, Object, PhpArray, PhpObject, Thrown, Value};
use php2rs_fakerphp_faker::Generator;

use crate::configuration::Configuration;
use crate::exception::logic;
use crate::factory_collection::{FactoryCollection, Sequence};
use crate::lazy_value::LazyValue;
use crate::object::instantiator::{InstantiatorCallable, Parameter};
use crate::persistence::doctrine_events_scope::DoctrineEventsScope;
use crate::persistence::persist_mode::PersistMode;
use crate::poison::ignore_poison;

/// `Zenstruck\Foundry\Factory`.
pub const FACTORY: &str = "Zenstruck\\Foundry\\Factory";
/// `Zenstruck\Foundry\ObjectFactory`.
pub const OBJECT_FACTORY: &str = "Zenstruck\\Foundry\\ObjectFactory";
/// `Zenstruck\Foundry\ArrayFactory`.
pub const ARRAY_FACTORY: &str = "Zenstruck\\Foundry\\ArrayFactory";
/// `Zenstruck\Foundry\Persistence\PersistentObjectFactory`.
pub const PERSISTENT_OBJECT_FACTORY: &str =
    "Zenstruck\\Foundry\\Persistence\\PersistentObjectFactory";

/// Which of upstream's factory classes a factory extends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FactoryKind {
    /// `ArrayFactory`: it creates arrays.
    Array,
    /// `ObjectFactory`: it creates objects.
    Object,
    /// `PersistentObjectFactory`: it creates objects and persists them.
    PersistentObject,
}

impl FactoryKind {
    /// `$factory instanceof ObjectFactory`.
    #[must_use]
    pub const fn is_object(self) -> bool {
        matches!(self, Self::Object | Self::PersistentObject)
    }

    /// The upstream classes a factory of this kind is an instance of.
    const fn classes(self) -> &'static [&'static str] {
        match self {
            Self::Array => &[FACTORY, ARRAY_FACTORY],
            Self::Object => &[FACTORY, OBJECT_FACTORY],
            Self::PersistentObject => &[FACTORY, OBJECT_FACTORY, PERSISTENT_OBJECT_FACTORY],
        }
    }
}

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

    /// The attributes a PHP value is (an array).
    ///
    /// # Errors
    ///
    /// PHP's `TypeError` for another value (`$method` names the method
    /// that takes it).
    pub fn from_value(value: &Value, method: &str) -> Result<Self, Thrown> {
        match value {
            Value::Array(array) => Ok(Self::Array(array.clone())),
            other => Err(Thrown::new(
                "TypeError",
                format!(
                    "{method}(): Argument #1 ($attributes) must be of type callable|array, {} given",
                    debug_type(other)
                ),
                0,
            )),
        }
    }

    /// `is_callable($attr) ? $attr($index) : $attr`.
    pub(crate) fn resolve(&self, index: i64) -> Result<PhpArray, Thrown> {
        match self {
            Self::Array(array) => Ok(array.clone()),
            Self::Callable(callable) => callable(index),
        }
    }
}

/// `get_debug_type($value)`.
pub(crate) fn debug_type(value: &Value) -> String {
    value.debug_type()
}

/// The body of a method of a factory subclass: what it returns for the
/// factory (`$this`) and its arguments.
pub type MethodBody = Arc<dyn Fn(&Factory, &[Value]) -> Result<Value, Thrown> + Send + Sync>;

/// A method that a factory subclass declares (a state, typically), as
/// reflection reads it.
#[derive(Clone)]
pub struct FactoryMethod {
    /// The name.
    pub name: String,
    /// `isStatic()`.
    pub is_static: bool,
    /// `getParameters()`.
    pub parameters: Vec<Parameter>,
    /// The body.
    pub body: MethodBody,
}

impl fmt::Debug for FactoryMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FactoryMethod")
            .field("name", &self.name)
            .field("is_static", &self.is_static)
            .field("parameters", &self.parameters)
            .finish_non_exhaustive()
    }
}

impl FactoryMethod {
    /// A public method.
    pub fn new(
        name: impl Into<String>,
        parameters: Vec<Parameter>,
        body: impl Fn(&Factory, &[Value]) -> Result<Value, Thrown> + Send + Sync + 'static,
    ) -> Self {
        Self {
            name: name.into(),
            is_static: false,
            parameters,
            body: Arc::new(body),
        }
    }

    /// `getNumberOfRequiredParameters()`.
    #[must_use]
    pub fn number_of_required_parameters(&self) -> usize {
        self.parameters
            .iter()
            .rposition(|parameter| !parameter.is_optional())
            .map_or(0, |last| last + 1)
    }
}

/// The methods a factory subclass inherits from upstream's classes, with
/// whether each is static, as `new ReflectionMethod($factory, $name)`
/// finds them.
const INHERITED_METHODS: &[(&str, bool)] = &[
    // Factory
    ("__construct", false),
    ("__callStatic", true),
    ("__call", false),
    ("new", true),
    ("create", false),
    ("memoize", false),
    ("many", false),
    ("range", false),
    ("sequence", false),
    ("distribute", false),
    ("with", false),
    ("faker", true),
    ("initialize", false),
    ("normalizeAttributes", false),
    ("initializeInternal", false),
    ("normalizeParameters", false),
    ("normalizeParameter", false),
    ("normalizeCollection", false),
    ("normalizeObject", false),
    ("defaults", false),
    ("doCreateOne", true),
    ("doCreateMany", true),
    ("doCreateRange", true),
    ("doCreateSequence", true),
    ("instanceEquivalent", true),
];

/// The methods `ObjectFactory` adds.
const OBJECT_FACTORY_METHODS: &[(&str, bool)] = &[
    ("class", true),
    ("instantiateWith", false),
    ("instantiator", false),
    ("beforeInstantiate", false),
    ("afterInstantiate", false),
    ("reuse", false),
    ("hydrator", false),
    ("normalizeReusedAttributes", false),
    ("reusedObjects", false),
];

/// What a PHP factory subclass gives: its class, which of upstream's
/// classes it extends, the class of its objects, the defaults of their
/// attributes, and its own methods.
pub trait FactoryDefinition: Send + Sync + 'static {
    /// `static::class`: the factory's class.
    fn factory_class(&self) -> &str;

    /// Which of upstream's classes the factory extends.
    fn kind(&self) -> FactoryKind;

    /// `static::class()`: the class of the objects (unused for an
    /// `ArrayFactory`).
    fn class(&self) -> &str;

    /// Whether the factory class extends `PersistentProxyObjectFactory`,
    /// whose `create()` throws with Symfony 8.
    fn is_proxy_factory(&self) -> bool {
        false
    }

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
    fn initialize(&self, factory: Factory) -> Result<Factory, Thrown> {
        Ok(factory)
    }

    /// The methods the subclass declares (its states).
    fn methods(&self) -> Vec<FactoryMethod> {
        Vec::new()
    }
}

/// A `beforeInstantiate()` hook: `($parameters, $class, $factory)`.
pub type BeforeInstantiate =
    Arc<dyn Fn(PhpArray, &str, &Factory) -> Result<PhpArray, Thrown> + Send + Sync>;

/// An `afterInstantiate()` hook: `($object, $parameters, $factory)`.
pub type AfterInstantiate =
    Arc<dyn Fn(&Object, &PhpArray, &Factory) -> Result<(), Thrown> + Send + Sync>;

/// An `afterPersist()` hook: `($object, $parameters, $factory)`; `false`
/// means no flush after it.
pub type AfterPersist =
    Arc<dyn Fn(&Object, &PhpArray, &Factory) -> Result<Value, Thrown> + Send + Sync>;

/// The hooks by priority (`krsort`: the highest first).
pub(crate) type Hooks<T> = BTreeMap<i64, Vec<T>>;

/// The hooks in the order PHP runs them: `array_merge(...$hooks)` after
/// `krsort($hooks)`.
pub(crate) fn ordered<T: Clone>(hooks: &Hooks<T>) -> Vec<T> {
    hooks
        .iter()
        .rev()
        .flat_map(|(_, hooks)| hooks.iter().cloned())
        .collect()
}

/// An inverse relationship callback: wires the new object on the other
/// side of a relationship.
pub(crate) type InverseRelationshipCallback = Box<dyn FnOnce(&Object) -> Result<(), Thrown> + Send>;

/// `$inverseRelationshipCallbacks`: what the normalization of the
/// parameters left for the new object, which the `afterInstantiate()`
/// hook of the same `create()` takes. A clone starts without any (PHP
/// copies the array, which is empty outside `create()`).
#[derive(Default)]
pub(crate) struct InverseRelationshipCallbacks(Mutex<Vec<InverseRelationshipCallback>>);

impl Clone for InverseRelationshipCallbacks {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl InverseRelationshipCallbacks {
    /// `$this->inverseRelationshipCallbacks[] = $callback`.
    pub(crate) fn push(&self, callback: InverseRelationshipCallback) {
        self.0.lock().unwrap_or_else(ignore_poison).push(callback);
    }

    /// Takes the callbacks, leaving none.
    pub(crate) fn take(&self) -> Vec<InverseRelationshipCallback> {
        mem::take(&mut *self.0.lock().unwrap_or_else(ignore_poison))
    }
}

/// A factory: `Factory`, `ArrayFactory`, `ObjectFactory` or
/// `PersistentObjectFactory`, as its definition says.
#[derive(Clone)]
pub struct Factory {
    pub(crate) definition: Arc<dyn FactoryDefinition>,
    /// `Factory::$attributes`.
    pub(crate) attributes: Vec<Attributes>,
    /// `ObjectFactory::$beforeInstantiate`.
    pub(crate) before_instantiate: Hooks<BeforeInstantiate>,
    /// `ObjectFactory::$afterInstantiate`.
    pub(crate) after_instantiate: Hooks<AfterInstantiate>,
    /// `ObjectFactory::$instantiator`.
    pub(crate) instantiator: Option<InstantiatorCallable>,
    /// `ObjectFactory::$reusedObjects`: by class, in insertion order.
    pub(crate) reused_objects: Vec<(String, Object)>,
    /// `PersistentObjectFactory::$persist`.
    pub(crate) persist: PersistMode,
    /// `PersistentObjectFactory::$afterPersist`.
    pub(crate) after_persist: Hooks<AfterPersist>,
    /// `PersistentObjectFactory::$autorefreshEnabled`: `None` for the
    /// configuration's value.
    pub(crate) autorefresh_enabled: Option<bool>,
    /// `PersistentObjectFactory::$isRootFactory`.
    pub(crate) is_root: bool,
    /// `PersistentObjectFactory::$doctrineEventsScope`.
    pub(crate) doctrine_events_scope: Option<Arc<DoctrineEventsScope>>,
    /// `PersistentObjectFactory::$disabledDoctrineEventClasses`: `None`
    /// when not requested, an empty list for all.
    pub(crate) disabled_doctrine_event_classes: Option<Vec<String>>,
    /// `$inverseRelationshipCallbacks`.
    pub(crate) inverse_relationship_callbacks: InverseRelationshipCallbacks,
    /// `PersistentObjectFactory::$skipInverseWiringFields`.
    pub(crate) skip_inverse_wiring_fields: Vec<String>,
}

impl fmt::Debug for Factory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Factory")
            .field("factory_class", &self.definition.factory_class())
            .field("kind", &self.definition.kind())
            .field("attributes", &self.attributes)
            .field("persist", &self.persist)
            .field("is_root", &self.is_root)
            .finish_non_exhaustive()
    }
}

/// `Factory::CREATE_HELPERS`.
const CREATE_HELPERS: [&str; 4] = ["createOne", "createMany", "createRange", "createSequence"];

impl Factory {
    /// `Factory::new($attributes)`: the factory service of the class when
    /// Foundry is booted and the class is one, else `definition` (PHP:
    /// `new static()`).
    ///
    /// # Errors
    ///
    /// What booting Foundry, the factory registry or the definition's
    /// `initialize()` throws.
    pub fn new(
        definition: Arc<dyn FactoryDefinition>,
        attributes: Attributes,
    ) -> Result<Self, Thrown> {
        let definition = if Configuration::is_booted() {
            Configuration::instance()?
                .factories
                .get(definition.factory_class())?
                .unwrap_or(definition)
        } else {
            definition
        };

        let factory = Self {
            definition,
            attributes: Vec::new(),
            before_instantiate: BTreeMap::new(),
            after_instantiate: BTreeMap::new(),
            instantiator: None,
            reused_objects: Vec::new(),
            persist: PersistMode::Persist,
            after_persist: BTreeMap::new(),
            autorefresh_enabled: None,
            is_root: true,
            doctrine_events_scope: None,
            disabled_doctrine_event_classes: None,
            inverse_relationship_callbacks: InverseRelationshipCallbacks::default(),
            skip_inverse_wiring_fields: Vec::new(),
        };
        let factory = if Configuration::is_booted() {
            Configuration::instance()?.factories.prepare(factory)?
        } else {
            factory
        };

        let definition = Arc::clone(&factory.definition);
        Ok(definition
            .initialize(factory.initialize_internal()?)?
            .with(attributes))
    }

    /// `Factory::createOne($attributes)` (`doCreateOne()`).
    ///
    /// # Errors
    ///
    /// What the creation throws.
    pub fn create_one(
        definition: Arc<dyn FactoryDefinition>,
        attributes: Attributes,
    ) -> Result<Value, Thrown> {
        Self::new(definition, Attributes::default())?.create(attributes)
    }

    /// `Factory::createMany($number, $attributes)` (`doCreateMany()`).
    ///
    /// # Errors
    ///
    /// What the creation throws.
    pub fn create_many(
        definition: Arc<dyn FactoryDefinition>,
        number: usize,
        attributes: Attributes,
    ) -> Result<Vec<Value>, Thrown> {
        Self::new(definition, Attributes::default())?
            .many(number)?
            .create(attributes)
    }

    /// `Factory::createRange($min, $max, $attributes)`
    /// (`doCreateRange()`).
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` when `min > max`, or what the
    /// creation throws.
    pub fn create_range(
        definition: Arc<dyn FactoryDefinition>,
        min: i64,
        max: i64,
        attributes: Attributes,
    ) -> Result<Vec<Value>, Thrown> {
        Self::new(definition, Attributes::default())?
            .range(min, max)?
            .create(attributes)
    }

    /// `Factory::createSequence($sequence)` (`doCreateSequence()`).
    ///
    /// # Errors
    ///
    /// What the sequence or the creation throws.
    pub fn create_sequence(
        definition: Arc<dyn FactoryDefinition>,
        sequence: Sequence,
    ) -> Result<Vec<Value>, Thrown> {
        Self::new(definition, Attributes::default())?
            .sequence(sequence)?
            .create(Attributes::default())
    }

    /// `Factory::__callStatic($name, $arguments)`: the create helpers.
    ///
    /// # Errors
    ///
    /// A `BadMethodCallException` for another method, or what the helper
    /// throws.
    pub fn call_static(
        definition: Arc<dyn FactoryDefinition>,
        name: &str,
        arguments: &[Value],
    ) -> Result<Value, Thrown> {
        if !CREATE_HELPERS.contains(&name) {
            return Err(undefined_method(definition.factory_class(), name));
        }

        Self::new(definition, Attributes::default())?.create_helper(name, arguments)
    }

    /// `$factory->__call($name, $arguments)`: a create helper called on
    /// an instance, which keeps the instance's state (deprecated).
    ///
    /// # Errors
    ///
    /// A `BadMethodCallException` for another method, or what the helper
    /// throws.
    pub fn call(&self, name: &str, arguments: &[Value]) -> Result<Value, Thrown> {
        if !CREATE_HELPERS.contains(&name) {
            return Err(undefined_method(self.factory_class(), name));
        }

        symfony_deprecation_contracts::trigger_deprecation(
            b"zenstruck/foundry",
            b"2.13",
            format!(
                "Calling \"{name}()\" on a factory instance is deprecated and will throw in Foundry 3. Use \"{}\" instead.",
                instance_equivalent(name)
            )
            .as_bytes(),
        );

        self.create_helper(name, arguments)
    }

    /// The create helper `name` with PHP's arguments, on this factory.
    fn create_helper(&self, name: &str, arguments: &[Value]) -> Result<Value, Thrown> {
        let attributes = |index: usize| -> Result<Attributes, Thrown> {
            arguments.get(index).map_or_else(
                || Ok(Attributes::default()),
                |value| Attributes::from_value(value, &format!("{}::{name}", self.factory_class())),
            )
        };
        let int = |index: usize| -> Result<i64, Thrown> {
            match arguments.get(index) {
                Some(Value::Int(int)) => Ok(*int),
                _ => Err(Thrown::new(
                    "TypeError",
                    format!(
                        "{}::{name}(): Argument #{} must be of type int",
                        self.factory_class(),
                        index + 1
                    ),
                    0,
                )),
            }
        };

        let list = |values: Vec<Value>| Value::Array(PhpArray::list(values));

        match name {
            "createOne" => self.create(attributes(0)?),
            "createMany" => {
                let count = usize::try_from(int(0)?).unwrap_or_default();
                Ok(list(self.many(count)?.create(attributes(1)?)?))
            }
            "createRange" => Ok(list(self.range(int(0)?, int(1)?)?.create(attributes(2)?)?)),
            _ => {
                let sequence = match arguments.first() {
                    Some(Value::Array(array)) => Sequence::array(array.clone()),
                    other => {
                        return Err(Thrown::new(
                            "TypeError",
                            format!(
                                "{}::sequence(): Argument #1 ($sequence) must be of type callable|iterable, {} given",
                                FACTORY,
                                other.map_or_else(|| "null".to_owned(), debug_type)
                            ),
                            0,
                        ));
                    }
                };
                Ok(list(
                    self.sequence(sequence)?.create(Attributes::default())?,
                ))
            }
        }
    }

    /// `static::class`.
    #[must_use]
    pub fn factory_class(&self) -> &str {
        self.definition.factory_class()
    }

    /// Which of upstream's classes the factory extends.
    #[must_use]
    pub fn kind(&self) -> FactoryKind {
        self.definition.kind()
    }

    /// `static::class()`.
    #[must_use]
    pub fn class(&self) -> &str {
        self.definition.class()
    }

    /// The definition (the PHP subclass).
    #[must_use]
    pub fn definition(&self) -> &Arc<dyn FactoryDefinition> {
        &self.definition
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
        Self::of_object(value.as_object()?)
    }

    /// The factory an object is.
    #[must_use]
    pub fn of_object(object: &Object) -> Option<&Self> {
        object
            .downcast_ref::<FactoryObject>()
            .map(|object| &object.0)
    }

    /// `new ReflectionMethod($factory, $name)`: the method of the subclass
    /// or one it inherits; `None` where PHP throws a
    /// `ReflectionException`.
    #[must_use]
    pub fn reflection_method(&self, name: &str) -> Option<ReflectedMethod> {
        if let Some(method) = self
            .definition
            .methods()
            .into_iter()
            .find(|method| method.name.eq_ignore_ascii_case(name))
        {
            return Some(ReflectedMethod::Declared(method));
        }

        let object_methods: &[(&str, bool)] = if self.kind().is_object() {
            OBJECT_FACTORY_METHODS
        } else {
            &[]
        };

        INHERITED_METHODS
            .iter()
            .chain(object_methods)
            .find(|(known, _)| known.eq_ignore_ascii_case(name))
            .map(|(known, is_static)| ReflectedMethod::Inherited {
                name: (*known).to_owned(),
                is_static: *is_static,
            })
    }

    /// `memoize()`: creates the object once, and returns the same one
    /// every time the value is used.
    #[must_use]
    pub fn memoize(&self) -> Value {
        let factory = self.clone();
        LazyValue::memoize_from_factory(Arc::new(move || factory.create(Attributes::default())))
    }

    /// `many($count)`.
    ///
    /// # Errors
    ///
    /// What booting Foundry throws (from the persist mode).
    pub fn many(&self, count: usize) -> Result<FactoryCollection, Thrown> {
        FactoryCollection::many(self.clone(), count)
    }

    /// `range($min, $max)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` when `min > max`.
    pub fn range(&self, min: i64, max: i64) -> Result<FactoryCollection, Thrown> {
        FactoryCollection::range(self.clone(), min, max)
    }

    /// `sequence($sequence)`.
    ///
    /// # Errors
    ///
    /// What the sequence's callable throws.
    pub fn sequence(&self, sequence: Sequence) -> Result<FactoryCollection, Thrown> {
        let sequence = sequence.into_iterable()?;
        FactoryCollection::sequence(self.clone(), sequence)
    }

    /// `distribute($field, $values)`.
    ///
    /// # Errors
    ///
    /// What booting Foundry throws (from the persist mode).
    pub fn distribute(&self, field: &str, values: &[Value]) -> Result<FactoryCollection, Thrown> {
        let mut sequence = Vec::with_capacity(values.len());
        for value in values {
            let mut attributes = PhpArray::new();
            attributes.insert(field, value.clone());
            sequence.push(Value::Array(attributes));
        }
        self.sequence(Sequence::array(PhpArray::list(sequence)))
    }

    /// `with($attributes)`.
    #[must_use]
    pub fn with(&self, attributes: Attributes) -> Self {
        let mut clone = self.clone();
        clone.attributes.push(attributes);
        clone
    }

    /// `create($attributes)`: an array for an `ArrayFactory`, an object
    /// for the others.
    ///
    /// # Errors
    ///
    /// What the creation throws.
    pub fn create(&self, attributes: Attributes) -> Result<Value, Thrown> {
        match self.kind() {
            FactoryKind::Array => self.array_create(attributes).map(Value::Array),
            FactoryKind::Object => self.object_create(attributes).map(Value::Object),
            FactoryKind::PersistentObject => self.persistent_create(attributes).map(Value::Object),
        }
    }

    /// `create($attributes)` of an object factory, as an object.
    ///
    /// # Errors
    ///
    /// What the creation throws; a `LogicException` for an
    /// `ArrayFactory`.
    pub fn create_object(&self, attributes: Attributes) -> Result<Object, Thrown> {
        match self.create(attributes)? {
            Value::Object(object) => Ok(object),
            _ => Err(logic(format!(
                "\"{}\" does not create objects.",
                self.factory_class()
            ))),
        }
    }

    /// `initializeInternal()`.
    fn initialize_internal(self) -> Result<Self, Thrown> {
        match self.kind() {
            FactoryKind::Array => Ok(self),
            FactoryKind::Object => self.object_initialize_internal(),
            FactoryKind::PersistentObject => self.persistent_initialize_internal(),
        }
    }

    /// `normalizeAttributes($attributes)`.
    pub(crate) fn normalize_attributes(&self, attributes: Attributes) -> Result<PhpArray, Thrown> {
        let mut merged_attributes = vec![self.definition.defaults()?];

        // "reused" attributes will override the ones from "defaults()"
        // but should be overridden by the other states of the factory
        if self.kind().is_object() {
            merged_attributes.push(Attributes::Array(self.normalize_reused_attributes()));
        }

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
    pub(crate) fn normalize_parameters(&self, parameters: &PhpArray) -> Result<PhpArray, Thrown> {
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

    /// `$this->normalizeParameter($field, $value)`: the override of the
    /// factory's class.
    pub(crate) fn normalize_parameter(&self, field: &str, value: Value) -> Result<Value, Thrown> {
        match self.kind() {
            FactoryKind::Array => self.factory_normalize_parameter(field, value),
            FactoryKind::Object => self.object_normalize_parameter(field, value),
            FactoryKind::PersistentObject => self.persistent_normalize_parameter(field, value),
        }
    }

    /// `Factory::normalizeParameter($field, $value)`.
    pub(crate) fn factory_normalize_parameter(
        &self,
        field: &str,
        value: Value,
    ) -> Result<Value, Thrown> {
        let mut value = value;

        if let Some(lazy) = LazyValue::of(&value) {
            value = lazy.invoke()?;
        }

        if let Some(factory) = Self::of(&value) {
            value = factory.create(Attributes::default())?;
        }

        if let Value::Array(array) = &value
            && FactoryCollection::accepts(array)
        {
            value = FactoryCollection::from_factories_list(array)?.value();
        }

        if let Some(collection) = FactoryCollection::of(&value) {
            let collection = collection.clone();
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

    /// `$this->normalizeCollection($field, $collection)`.
    pub(crate) fn normalize_collection(
        &self,
        field: &str,
        collection: FactoryCollection,
    ) -> Result<PhpArray, Thrown> {
        match self.kind() {
            FactoryKind::PersistentObject => {
                self.persistent_normalize_collection(field, collection)
            }
            _ => self.factory_normalize_collection(field, &collection),
        }
    }

    /// `Factory::normalizeCollection($field, $collection)`.
    pub(crate) fn factory_normalize_collection(
        &self,
        field: &str,
        collection: &FactoryCollection,
    ) -> Result<PhpArray, Thrown> {
        let mut normalized = Vec::new();
        for factory in collection.all()? {
            normalized.push(self.normalize_parameter(field, factory.value())?);
        }
        Ok(PhpArray::list(normalized))
    }

    /// `$this->normalizeObject($field, $object)`.
    fn normalize_object(&self, field: &str, object: Object) -> Result<Object, Thrown> {
        match self.kind() {
            FactoryKind::PersistentObject => self.persistent_normalize_object(field, object),
            _ => Ok(object),
        }
    }
}

/// What `new ReflectionMethod($factory, $name)` finds.
#[derive(Debug, Clone)]
pub enum ReflectedMethod {
    /// A method the subclass declares.
    Declared(FactoryMethod),
    /// A method inherited from upstream's classes.
    Inherited {
        /// Its name.
        name: String,
        /// `isStatic()`.
        is_static: bool,
    },
}

impl ReflectedMethod {
    /// `isStatic()`.
    #[must_use]
    pub const fn is_static(&self) -> bool {
        match self {
            Self::Declared(method) => method.is_static,
            Self::Inherited { is_static, .. } => *is_static,
        }
    }
}

/// `new \BadMethodCallException("Call to undefined method ...")`.
fn undefined_method(factory_class: &str, name: &str) -> Thrown {
    Thrown::new(
        "BadMethodCallException",
        format!("Call to undefined method {factory_class}::{name}()."),
        0,
    )
}

/// `instanceEquivalent($name)`.
fn instance_equivalent(name: &str) -> &'static str {
    match name {
        "createOne" => "create()",
        "createMany" => "many()->create()",
        "createRange" => "range()->create()",
        _ => "sequence()->create()",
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
struct FactoryObject(Factory);

impl PhpObject for FactoryObject {
    fn class(&self) -> &str {
        self.0.factory_class()
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        let class = class.trim_start_matches('\\');
        class.eq_ignore_ascii_case(self.0.factory_class())
            || self
                .0
                .kind()
                .classes()
                .iter()
                .any(|parent| parent.eq_ignore_ascii_case(class))
    }
}

#[cfg(test)]
mod tests {
    use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};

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

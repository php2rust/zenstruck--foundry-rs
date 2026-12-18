//! Port of `PersistentObjectFactory`: a factory of objects that it
//! persists ([`FactoryKind::PersistentObject`]); what it inherits from
//! `ObjectFactory` and `Factory` is in [`crate::object_factory`] and
//! [`crate::factory`].
//!
//! Not ported: the repository helpers (`find()`, `random()`,
//! `repository()`, ...: `findOrCreate()` and `randomOrCreate()` create
//! when persistence is not available or disabled, and fail otherwise),
//! auto-refresh, data providers, Foundry's events, and the wiring of the
//! inverse side of a `OneToOne` or a `OneToMany` (a factory that needs it
//! fails with a `LogicException`).
//!
//! [`FactoryKind::PersistentObject`]: crate::factory::FactoryKind::PersistentObject
//!
//! Upstream: zenstruck/foundry src/Persistence/PersistentObjectFactory.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory's definition and hooks are shared by its clones (Arc), as PHP clones share them"
)]

use std::mem;
use std::sync::{Arc, Mutex, MutexGuard};

use php_value::object::EnumCase;
use php_value::{Key, Object, PhpArray, Thrown, Value};

use super::doctrine_events_scope::DoctrineEventsScope;
use super::persist_mode::PersistMode;
use super::persistence_manager::AfterPersistCallback;
use super::relationship::RelationshipMetadata;
use crate::configuration::Configuration;
use crate::exception::{logic, not_ported};
use crate::factory::{
    AfterPersist, Attributes, Factory, FactoryDefinition, FactoryKind, InverseRelationshipCallback,
    ordered,
};
use crate::factory_collection::FactoryCollection;
use crate::object::hydrator;
use crate::poison::ignore_poison;

/// `PersistentObjectFactory::PRIORITY_SCHEDULE_FOR_INSERT`.
pub const PRIORITY_SCHEDULE_FOR_INSERT: i64 = -10;

/// `PersistentObjectFactory`'s priority of the hook that runs the inverse
/// relationship callbacks.
const PRIORITY_INVERSE_RELATIONSHIP_CALLBACKS: i64 = 1000;

/// `PersistenceNotAvailable`.
const PERSISTENCE_NOT_AVAILABLE: &str = "Zenstruck\\Foundry\\Exception\\PersistenceNotAvailable";

/// `PersistenceDisabled`.
const PERSISTENCE_DISABLED: &str = "Zenstruck\\Foundry\\Exception\\PersistenceDisabled";

impl Factory {
    /// `PersistentObjectFactory::findOrCreate($criteria)`.
    ///
    /// # Errors
    ///
    /// What the creation throws; a `LogicException` when persistence is
    /// enabled (the repository is not ported).
    pub fn find_or_create(
        definition: Arc<dyn FactoryDefinition>,
        criteria: PhpArray,
    ) -> Result<Value, Thrown> {
        let e = Self::repository_error();
        if e.class == PERSISTENCE_NOT_AVAILABLE || e.class == PERSISTENCE_DISABLED {
            return Self::create_one(definition, Attributes::Array(criteria));
        }
        Err(e)
    }

    /// `PersistentObjectFactory::randomOrCreate($criteria)`.
    ///
    /// # Errors
    ///
    /// What the creation throws; a `LogicException` when persistence is
    /// enabled (the repository is not ported).
    pub fn random_or_create(
        definition: Arc<dyn FactoryDefinition>,
        criteria: PhpArray,
    ) -> Result<Value, Thrown> {
        Self::find_or_create(definition, criteria)
    }

    /// What `PersistentObjectFactory::repository()` throws before it makes
    /// the repository, which is not ported.
    fn repository_error() -> Thrown {
        match Configuration::instance().and_then(|configuration| {
            configuration.assert_persistence_enabled()
        }) {
            Err(e) => e,
            Ok(()) => not_ported("PersistentObjectFactory::repository()"),
        }
    }

    /// `PersistentObjectFactory::create($attributes)`.
    pub(crate) fn persistent_create(&self, attributes: Attributes) -> Result<Object, Thrown> {
        let configuration = Configuration::instance()?;

        if !configuration.is_persistence_available() {
            return self.do_create(attributes);
        }

        // a scope opened here must be closed here, once the root flush is done
        let owned_scope = if self
            .doctrine_events_scope
            .as_ref()
            .is_some_and(|scope| scope.is_open())
        {
            None
        } else {
            let persistence_manager = Arc::clone(configuration.persistence()?);
            Some(Arc::new(DoctrineEventsScope::new(persistence_manager)))
        };
        let factory = self.with_doctrine_events_scope(owned_scope.clone());

        if let Some(scope) = &factory.doctrine_events_scope {
            scope.disable(self.class(), self.disabled_doctrine_event_classes.as_deref())?;
        }

        let result = factory.do_create(attributes);

        if result.is_err() && owned_scope.is_some() {
            configuration.persistence()?.discard_scheduled();
        }

        if let Some(scope) = owned_scope {
            scope.close();
        }

        result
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

    /// `withoutDoctrineEvents(...$classes)`: no class for all listeners.
    #[must_use]
    pub fn without_doctrine_events(&self, classes: &[&str]) -> Self {
        let mut clone = self.clone();
        clone.disabled_doctrine_event_classes =
            Some(classes.iter().map(|class| (*class).to_owned()).collect());
        clone
    }

    /// `withDoctrineEventsScope($scope)`: an outer open scope always wins.
    #[must_use]
    pub fn with_doctrine_events_scope(&self, scope: Option<Arc<DoctrineEventsScope>>) -> Self {
        if scope.is_none()
            || self
                .doctrine_events_scope
                .as_ref()
                .is_some_and(|scope| scope.is_open())
        {
            return self.clone();
        }

        let mut clone = self.clone();
        clone.doctrine_events_scope = scope;
        clone
    }

    /// `withPersistMode($persistMode)`.
    #[must_use]
    pub fn with_persist_mode(&self, persist_mode: PersistMode) -> Self {
        let mut clone = self.clone();
        clone.persist = persist_mode;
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

    /// `notRootFactory()`.
    #[must_use]
    pub fn not_root_factory(&self) -> Self {
        let mut clone = self.clone();
        clone.is_root_factory = false;
        clone
    }

    /// `persistMode()`.
    ///
    /// # Errors
    ///
    /// What booting Foundry throws (but `FoundryNotBooted`).
    pub fn persist_mode(&self) -> Result<PersistMode, Thrown> {
        Ok(
            if is_persistence_enabled()? && !is_in_memory_enabled()? {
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

    /// `PersistentObjectFactory::normalizeParameter($field, $value)`.
    pub(crate) fn persistent_normalize_parameter(
        &self,
        field: &str,
        value: Value,
    ) -> Result<Value, Thrown> {
        let configuration = Configuration::instance()?;
        if !configuration.is_persistence_available() {
            // ProxyGenerator::unwrap(): no proxies here
            return self.object_normalize_parameter(field, value);
        }

        let mut value = value;
        if let Some(factory) = Self::of(&value)
            && factory.kind() == FactoryKind::PersistentObject
        {
            let factory = factory
                .with_persist_mode(self.persist)
                .not_root_factory()
                .with_doctrine_events_scope(self.doctrine_events_scope.clone());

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

        self.object_normalize_parameter(field, value)
    }

    /// `PersistentObjectFactory::normalizeCollection($field, $collection)`.
    pub(crate) fn persistent_normalize_collection(
        &self,
        field: &str,
        collection: FactoryCollection,
    ) -> Result<PhpArray, Thrown> {
        let configuration = Configuration::instance()?;
        if !configuration.is_persistence_available()
            || collection.factory.kind() != FactoryKind::PersistentObject
        {
            return self.factory_normalize_collection(field, &collection);
        }

        let inverse_relationship_metadata = configuration
            .persistence()?
            .bidirectional_relationship_metadata(self.class(), collection.factory.class(), field)?;

        let mut collection = collection;

        // scope rides on the item factories themselves, so it survives any collection
        // reconstruction (reuse(), distribute()) without FactoryCollection knowing about it
        if let Some(scope) = self.doctrine_events_scope.clone() {
            collection = collection.map(move |factory| {
                Ok(if factory.kind() == FactoryKind::PersistentObject {
                    factory.with_doctrine_events_scope(Some(Arc::clone(&scope)))
                } else {
                    factory.clone()
                })
            })?;
        }

        let collection = collection.not_root_factory();

        if let Some(RelationshipMetadata::OneToMany { .. }) = inverse_relationship_metadata {
            return Err(not_ported(
                "The inverse side of a OneToMany relationship in a factory",
            ));
        }

        self.factory_normalize_collection(field, &collection)
    }

    /// `PersistentObjectFactory::normalizeObject($field, $object)`.
    pub(crate) fn persistent_normalize_object(
        &self,
        field: &str,
        object: Object,
    ) -> Result<Object, Thrown> {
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

    /// `PersistentObjectFactory::initializeInternal()`: schedules every new
    /// object for insert right after instantiation.
    pub(crate) fn persistent_initialize_internal(self) -> Self {
        self.object_initialize_internal()
            .after_instantiate(Arc::new(schedule_for_insert), PRIORITY_SCHEDULE_FOR_INSERT)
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
    factory_used: &Factory,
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

/// `isInMemoryEnabled()`: `false` when Foundry is not booted.
fn is_in_memory_enabled() -> Result<bool, Thrown> {
    match Configuration::instance() {
        Ok(configuration) => Ok(configuration.is_in_memory_enabled()),
        Err(e) if e.class == "Zenstruck\\Foundry\\Exception\\FoundryNotBooted" => Ok(false),
        Err(e) => Err(e),
    }
}

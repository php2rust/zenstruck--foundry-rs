//! Port of `PersistenceManager`: persists and finds the objects of the
//! factories through the persistence strategies.
//!
//! The strategies are a tagged iterator in the container: they are read
//! at each use, as PHP iterates them ([`Strategies`]).
//!
//! Not ported: proxies.
//!
//! Upstream: zenstruck/foundry src/Persistence/PersistenceManager.php

#![expect(
    clippy::disallowed_types,
    reason = "the strategies and managers are shared objects (Arc), as PHP shares objects"
)]

use std::sync::{Arc, Mutex, MutexGuard};
use std::{fmt, mem};

use php2rs_compatibility_tools::value::value::same_object;
use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_doctrine_persistence::mapping::ClassMetadata;
use php2rs_doctrine_persistence::{ManagerRegistry, ObjectManager, ObjectRepository};

use super::doctrine_events_scope::{DisableDoctrineEvents, Restorer};
use super::persistence_strategy::PersistenceStrategy;
use super::relationship::RelationshipMetadata;
use super::repository_class::RepositoryClass;
use super::reset_database::reset_database_manager::ResetDatabaseManager;
use crate::exception::{
    NO_PERSISTENCE_STRATEGY, no_persistence_strategy, object_has_unsaved_changes,
    object_no_longer_exist,
};
use crate::object::{hydrator, managed};
use crate::poison::ignore_poison;

/// `iterable $strategies`: read at each use.
pub type Strategies =
    Box<dyn Fn() -> Result<Vec<Arc<dyn PersistenceStrategy>>, Thrown> + Send + Sync>;

/// A callback that runs after the objects are persisted: `true` asks for
/// another flush.
pub type AfterPersistCallback = Box<dyn FnOnce() -> Result<bool, Thrown> + Send + Sync>;

/// The state PHP keeps in the manager's properties.
#[expect(clippy::struct_excessive_bools, reason = "upstream's flags")]
#[derive(Default)]
struct State {
    flush: bool,
    persist: bool,
    after_persist_callbacks: Vec<AfterPersistCallback>,
    pending_for_insert: Vec<Object>,
}

/// `Zenstruck\Foundry\Persistence\PersistenceManager`.
pub struct PersistenceManager {
    strategies: Strategies,
    reset_database_manager: Arc<ResetDatabaseManager>,
    state: Mutex<State>,
}

impl fmt::Debug for PersistenceManager {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PersistenceManager").finish_non_exhaustive()
    }
}

impl PersistenceManager {
    /// `PersistenceManager::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\Persistence\\PersistenceManager";

    /// `new PersistenceManager($strategies, $resetDatabaseManager)`.
    #[must_use]
    pub fn new(strategies: Strategies, reset_database_manager: Arc<ResetDatabaseManager>) -> Self {
        Self {
            strategies,
            reset_database_manager,
            state: Mutex::new(State {
                flush: true,
                persist: true,
                ..State::default()
            }),
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(ignore_poison)
    }

    /// `isEnabled()`.
    #[must_use]
    pub fn is_enabled(&self) -> bool {
        self.state().persist
    }

    /// `disablePersisting()`.
    pub fn disable_persisting(&self) {
        self.state().persist = false;
    }

    /// `enablePersisting()`.
    pub fn enable_persisting(&self) {
        self.state().persist = true;
    }

    /// `save($object)`.
    ///
    /// # Errors
    ///
    /// `NoPersistenceStrategy`, or what Doctrine throws.
    pub fn save(&self, object: &Object) -> Result<(), Thrown> {
        self.persist_scheduled()?;

        let om = self
            .strategy_for(object.class())?
            .object_manager_for(object.class())?;
        om.persist(object)?;
        self.flush(&om)?;

        if self.call_post_persist_callbacks()? {
            self.flush(&om)?;
        }

        Ok(())
    }

    /// `scheduleForInsert($object, $afterPersistCallbacks)`.
    pub fn schedule_for_insert(
        &self,
        object: &Object,
        after_persist_callbacks: Vec<AfterPersistCallback>,
    ) {
        let mut state = self.state();
        if !state
            .pending_for_insert
            .iter()
            .any(|pending| same_object(pending, object))
        {
            state.pending_for_insert.push(object.clone());
        }
        state
            .after_persist_callbacks
            .extend(after_persist_callbacks);
    }

    /// `persistScheduled()`.
    ///
    /// # Errors
    ///
    /// `NoPersistenceStrategy`, or what Doctrine throws.
    pub fn persist_scheduled(&self) -> Result<(), Thrown> {
        // a "pre persist" listener may schedule new objects: keep draining until empty
        loop {
            let object = {
                let mut state = self.state();
                if state.pending_for_insert.is_empty() {
                    break;
                }
                state.pending_for_insert.remove(0)
            };
            self.strategy_for(object.class())?
                .object_manager_for(object.class())?
                .persist(&object)?;
        }
        Ok(())
    }

    /// `transactional($callback)`: runs the callback once, inside the
    /// transaction of every strategy (the last strategy's outermost).
    ///
    /// # Errors
    ///
    /// What the callback or a strategy throws.
    pub fn transactional(
        &self,
        callback: &mut dyn FnMut() -> Result<Value, Thrown>,
    ) -> Result<Value, Thrown> {
        let strategies = (self.strategies)()?;
        nest_transactions(&strategies, callback)
    }

    /// `disableDoctrineEvents($entityClass, $disabledClasses)`.
    ///
    /// # Errors
    ///
    /// A `LogicException` inside `flush_after()`, `NoPersistenceStrategy`,
    /// or what the strategy throws.
    pub fn disable_doctrine_events(
        &self,
        entity_class: &str,
        disabled_classes: &[String],
    ) -> Result<Restorer, Thrown> {
        if !self.state().flush {
            return Err(Thrown::new(
                "LogicException",
                "withoutDoctrineEvents() cannot be used inside flush_after().",
                0,
            ));
        }

        self.strategy_for(entity_class)?
            .disable_doctrine_events(entity_class, disabled_classes)
    }

    /// `discardScheduled()`.
    pub fn discard_scheduled(&self) {
        self.state().pending_for_insert.clear();
    }

    /// `flushAfter($callback)`: runs the callback without flushing, then
    /// persists and flushes what it scheduled.
    ///
    /// # Errors
    ///
    /// What the callback, a strategy or Doctrine throws.
    pub fn flush_after<T>(
        &self,
        callback: impl FnOnce() -> Result<T, Thrown>,
    ) -> Result<T, Thrown> {
        self.state().flush = false;

        // as PHP: a callback that throws leaves flushing disabled
        let result = callback()?;

        self.state().flush = true;

        self.persist_scheduled()?;
        self.flush_all_strategies()?;

        if self.call_post_persist_callbacks()? {
            self.flush_all_strategies()?;
        }

        Ok(result)
    }

    /// `flushAllStrategies()`.
    fn flush_all_strategies(&self) -> Result<(), Thrown> {
        for strategy in (self.strategies)()? {
            for om in strategy.object_managers()? {
                self.flush(&om)?;
            }
        }
        Ok(())
    }

    /// `repositoryFor($class)`.
    ///
    /// # Errors
    ///
    /// `NoPersistenceStrategy`, or what Doctrine throws.
    pub fn repository_for(&self, class: &str) -> Result<Arc<dyn ObjectRepository>, Thrown> {
        self.object_manager_for(class)?.get_repository(class)
    }

    /// `$this->repositoryFor($class)::class`.
    ///
    /// # Errors
    ///
    /// `NoPersistenceStrategy`, or what Doctrine throws.
    pub fn repository_class(&self, class: &str) -> Result<RepositoryClass, Thrown> {
        self.strategy_for(class)?.repository_class(class)
    }

    /// `metadataFor($class)`.
    ///
    /// # Errors
    ///
    /// `NoPersistenceStrategy`, or what Doctrine throws.
    pub fn metadata_for(&self, class: &str) -> Result<Arc<dyn ClassMetadata>, Thrown> {
        self.object_manager_for(class)?.get_class_metadata(class)
    }

    /// `allMetadata()`.
    ///
    /// # Errors
    ///
    /// What the registries and the mapping throw.
    pub fn all_metadata(&self) -> Result<Vec<Arc<dyn ClassMetadata>>, Thrown> {
        let mut all = Vec::new();
        for strategy in (self.strategies)()? {
            for object_manager in strategy.object_managers()? {
                all.extend(object_manager.get_metadata_factory().get_all_metadata()?);
            }
        }
        Ok(all)
    }

    /// `managedNamespaces()`.
    ///
    /// # Errors
    ///
    /// What the registries throw.
    pub fn managed_namespaces(&self) -> Result<Vec<String>, Thrown> {
        let mut namespaces = Vec::new();
        for strategy in (self.strategies)()? {
            for namespace in strategy.managed_namespaces()? {
                if !namespaces.contains(&namespace) {
                    namespaces.push(namespace);
                }
            }
        }
        Ok(namespaces)
    }

    /// The object manager of `$class`, from its strategy.
    pub(crate) fn object_manager_for(&self, class: &str) -> Result<Arc<dyn ObjectManager>, Thrown> {
        self.strategy_for(class)?.object_manager_for(class)
    }

    /// `truncate($class)`.
    ///
    /// # Errors
    ///
    /// `NoPersistenceStrategy`, or what Doctrine throws.
    pub fn truncate(&self, class: &str) -> Result<(), Thrown> {
        self.strategy_for(class)?.truncate(class)
    }

    /// `flush($om)`.
    ///
    /// # Errors
    ///
    /// What Doctrine throws.
    pub fn flush(&self, om: &Arc<dyn ObjectManager>) -> Result<(), Thrown> {
        if self.state().flush {
            om.flush()?;
        }
        Ok(())
    }

    /// `refresh($object, $canThrow)`: the object, or the managed object of
    /// the same identity (PHP assigns it to `$object`, which is passed by
    /// reference).
    ///
    /// # Errors
    ///
    /// `ObjectHasUnsavedChanges`, `ObjectNoLongerExist` (when `can_throw`),
    /// `NoPersistenceStrategy`, or what Doctrine throws.
    pub fn refresh(&self, object: &Object, can_throw: bool) -> Result<Object, Thrown> {
        if !self.state().flush {
            return Ok(object.clone());
        }

        managed::initialize_lazy_object(object)?;

        let strategy = self.strategy_for(object.class())?;

        if strategy.is_embeddable(object)? {
            return Ok(object.clone());
        }

        if strategy.has_changes(object)? {
            if !can_throw {
                return Ok(object.clone());
            }

            return Err(object_has_unsaved_changes(object.class()));
        }

        let om = strategy.object_manager_for(object.class())?;

        if strategy.contains(object)? {
            if let Err(e) = om.refresh(object) {
                // prevent entities/documents with readonly properties to create an error
                // LogicException is for ORM / Error is for ODM
                // @see https://github.com/doctrine/orm/issues/9505
                if !matches!(e.class.as_str(), "LogicException" | "Error") {
                    return Err(e);
                }
            }

            return Ok(object.clone());
        }

        let object_from_db = self.reattach(object)?;

        if same_object(&object_from_db, object) {
            // reattach() could not find a managed instance: the object no longer exists
            if !can_throw {
                return Ok(object.clone());
            }

            return Err(object_no_longer_exist(object.class()));
        }

        Ok(object_from_db)
    }

    /// `delete($object)`: the object Doctrine removed (a detached object
    /// is reattached first). The port has no proxies.
    ///
    /// # Errors
    ///
    /// `NoPersistenceStrategy`, or what Doctrine throws.
    pub fn delete(&self, object: &Object) -> Result<Object, Thrown> {
        managed::initialize_lazy_object(object)?;

        // Doctrine cannot remove a detached object
        let object = self.reattach(object)?;

        let om = self
            .strategy_for(object.class())?
            .object_manager_for(object.class())?;
        om.remove(&object)?;
        self.flush(&om)?;

        Ok(object)
    }

    /// `autorefresh($object, $id, $snapshot)`: loads `object`, a lazy ghost
    /// that is being initialized, from the database.
    ///
    /// `snapshot` holds the properties that the object had before it became
    /// a ghost, as an `(array)` cast gives them.
    ///
    /// # Errors
    ///
    /// `NoPersistenceStrategy`, or what Doctrine throws.
    pub fn autorefresh(
        &self,
        object: &Object,
        id: &PhpArray,
        snapshot: Option<&PhpArray>,
    ) -> Result<(), Thrown> {
        let om = self
            .strategy_for(object.class())?
            .object_manager_for(object.class())?;

        if !id.is_empty() {
            let refreshed = om
                .refresh(object)
                .and_then(|()| self.get_identifier_values(object));
            if refreshed.is_ok_and(|values| !values.is_empty()) {
                // no identifier values means the object no longer exists
                return Ok(());
            }

            // let's detach the object, in order to prevent Doctrine cache
            om.detach(object)?;
            if let Some(refreshed_object) = om.find(object.class(), &Value::Array(id.clone()))? {
                if let Some(snapshot) = snapshot {
                    // Doctrine does not hydrate unmapped properties: keep their previous values, as refresh() does.
                    // Only those: a readonly property restored from the snapshot could not be hydrated afterwards
                    let hydrated = refreshed_object.magic_serialize().unwrap_or_default();
                    let mut unmapped = PhpArray::new();
                    for (key, value) in snapshot.iter() {
                        if !hydrated.contains_key(key) {
                            unmapped.insert(key.clone(), value.clone());
                        }
                    }
                    hydrator::hydrate_from_snapshot(object, &unmapped)?;
                }

                hydrator::hydrate_from_other_object(object, &refreshed_object)?;

                return Ok(());
            }
        }

        // the object no longer exists in the database: it was deleted or rolled back
        om.detach(object)?;

        if let Some(snapshot) = snapshot {
            // the object's state was destroyed by reset_as_lazy_ghost(): restore its previous values
            hydrator::hydrate_from_snapshot(object, snapshot)?;
        }
        Ok(())
    }

    /// `registerPreFlushGhostInitializer($class)`.
    ///
    /// # Errors
    ///
    /// What the registry throws.
    pub fn register_pre_flush_ghost_initializer(&self, class: &str) -> Result<(), Thrown> {
        match self.strategy_for(class) {
            Ok(strategy) => strategy.register_pre_flush_ghost_initializer(class),
            // ie: tracked objects in a kernel without their persistence strategy
            Err(e) if is_no_persistence_strategy(&e) => Ok(()),
            Err(e) => Err(e),
        }
    }

    /// `reattach($object)`.
    ///
    /// # Errors
    ///
    /// `NoPersistenceStrategy`, or what Doctrine throws.
    pub fn reattach(&self, object: &Object) -> Result<Object, Thrown> {
        let strategy = self.strategy_for(object.class())?;

        if strategy.contains(object)? {
            return Ok(object.clone());
        }

        let id = strategy.get_identifier_values(object)?;

        if id.is_empty() {
            return Ok(object.clone());
        }

        Ok(strategy
            .object_manager_for(object.class())?
            .find(object.class(), &Value::Array(id))?
            .unwrap_or_else(|| object.clone()))
    }

    /// `isPersisted($object)`.
    ///
    /// # Errors
    ///
    /// `NoPersistenceStrategy`, or what Doctrine throws.
    pub fn is_persisted(&self, object: &Object) -> Result<bool, Thrown> {
        managed::initialize_lazy_object(object)?;

        let persistence_strategy = self.strategy_for(object.class())?;

        // prevents doctrine to use its cache and think the object is persisted
        if persistence_strategy.is_scheduled_for_insert(object)? {
            return Ok(false);
        }

        let om = persistence_strategy.object_manager_for(object.class())?;
        let id = persistence_strategy.get_identifier_values(object)?;

        Ok(!id.is_empty() && om.find(object.class(), &Value::Array(id))?.is_some())
    }

    /// `bidirectionalRelationshipMetadata($parent, $child, $field)`.
    ///
    /// # Errors
    ///
    /// What the mapping throws.
    pub fn bidirectional_relationship_metadata(
        &self,
        parent: &str,
        child: &str,
        field: &str,
    ) -> Result<Option<RelationshipMetadata>, Thrown> {
        match self.strategy_for(parent) {
            Ok(strategy) => strategy.bidirectional_relationship_metadata(parent, child, field),
            // ie: in-memory objects in a kernel without their persistence strategy
            Err(e) if is_no_persistence_strategy(&e) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// `hasPersistenceFor($object)`.
    ///
    /// # Errors
    ///
    /// What the mapping throws.
    pub fn has_persistence_for(&self, object: &Object) -> Result<bool, Thrown> {
        match self.strategy_for(object.class()) {
            Ok(strategy) => Ok(!strategy.is_embeddable(object)?),
            Err(e) if is_no_persistence_strategy(&e) => Ok(false),
            Err(e) => Err(e),
        }
    }

    /// `resetDatabaseManager()`.
    #[must_use]
    pub const fn reset_database_manager(&self) -> &Arc<ResetDatabaseManager> {
        &self.reset_database_manager
    }

    /// `getIdentifierValues($object)`.
    ///
    /// # Errors
    ///
    /// `NoPersistenceStrategy`, or what the mapping throws.
    pub fn get_identifier_values(&self, object: &Object) -> Result<PhpArray, Thrown> {
        self.strategy_for(object.class())?
            .get_identifier_values(object)
    }

    /// `embeddablePropertiesFor($object, $owner)`.
    ///
    /// # Errors
    ///
    /// What the mapping throws.
    pub fn embeddable_properties_for(
        &self,
        object: &Object,
        owner: &str,
    ) -> Result<Option<PhpArray>, Thrown> {
        match self.strategy_for(owner) {
            Ok(strategy) => strategy.embeddable_properties_for(object, owner),
            Err(e) if e.class == NO_PERSISTENCE_STRATEGY => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// The object managers of every strategy.
    ///
    /// # Errors
    ///
    /// What the registries throw.
    pub fn object_managers(&self) -> Result<Vec<Arc<dyn ObjectManager>>, Thrown> {
        let mut managers = Vec::new();
        for strategy in (self.strategies)()? {
            managers.extend(strategy.object_managers()?);
        }
        Ok(managers)
    }

    /// The registries of the strategies.
    ///
    /// # Errors
    ///
    /// What the container throws.
    pub fn registries(&self) -> Result<Vec<Arc<dyn ManagerRegistry>>, Thrown> {
        (self.strategies)()?
            .iter()
            .map(|strategy| strategy.registry())
            .collect()
    }

    /// `callPostPersistCallbacks()`.
    fn call_post_persist_callbacks(&self) -> Result<bool, Thrown> {
        let after_persist_callbacks = {
            let mut state = self.state();
            if !state.flush || state.after_persist_callbacks.is_empty() {
                return Ok(false);
            }
            mem::take(&mut state.after_persist_callbacks)
        };

        let mut should_flush = false;
        for after_persist_callback in after_persist_callbacks {
            if after_persist_callback()? {
                should_flush = true;
            }
        }
        Ok(should_flush)
    }

    /// `strategyFor($class)`.
    fn strategy_for(&self, class: &str) -> Result<Arc<dyn PersistenceStrategy>, Thrown> {
        for strategy in (self.strategies)()? {
            if strategy.supports(class)? {
                return Ok(strategy);
            }
        }
        Err(no_persistence_strategy(class))
    }
}

impl DisableDoctrineEvents for PersistenceManager {
    fn disable_doctrine_events(
        &self,
        entity_class: &str,
        disabled_classes: &[String],
    ) -> Result<Restorer, Thrown> {
        Self::disable_doctrine_events(self, entity_class, disabled_classes)
    }
}

/// `$callback = static fn() => $strategy->transactional($callback)` for
/// each strategy, then `$callback()`.
fn nest_transactions(
    strategies: &[Arc<dyn PersistenceStrategy>],
    callback: &mut dyn FnMut() -> Result<Value, Thrown>,
) -> Result<Value, Thrown> {
    match strategies.split_last() {
        None => callback(),
        Some((last, rest)) => last.transactional(&mut || nest_transactions(rest, callback)),
    }
}

/// `catch (NoPersistenceStrategy)`.
fn is_no_persistence_strategy(e: &Thrown) -> bool {
    e.class == "Zenstruck\\Foundry\\Persistence\\Exception\\NoPersistenceStrategy"
}

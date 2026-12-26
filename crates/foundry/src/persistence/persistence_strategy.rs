//! Port of `PersistenceStrategy`: how the persistence manager reaches the
//! object managers of one kind of persistence (the ORM or the ODM).
//!
//! `disableDoctrineEvents()` and `truncate()` fail unless a strategy gives
//! them.
//!
//! Upstream: zenstruck/foundry src/Persistence/PersistenceStrategy.php

#![expect(
    clippy::disallowed_types,
    reason = "Doctrine's managers are shared objects (Arc), as PHP shares objects"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_doctrine_persistence::{ManagerRegistry, ObjectManager};

use super::doctrine_events_scope::Restorer;
use super::relationship::RelationshipMetadata;
use super::repository_class::RepositoryClass;
use crate::exception::{logic, not_ported};

/// `Zenstruck\Foundry\Persistence\PersistenceStrategy`.
pub trait PersistenceStrategy: Send + Sync {
    /// `$this->registry`.
    ///
    /// # Errors
    ///
    /// When the registry service cannot be built.
    fn registry(&self) -> Result<Arc<dyn ManagerRegistry>, Thrown>;

    /// `supports($class)`.
    ///
    /// # Errors
    ///
    /// What the registry throws.
    fn supports(&self, class: &str) -> Result<bool, Thrown> {
        Ok(self.registry()?.get_manager_for_class(class)?.is_some())
    }

    /// `objectManagerFor($class)`.
    ///
    /// # Errors
    ///
    /// A `LogicException` when no manager manages the class.
    fn object_manager_for(&self, class: &str) -> Result<Arc<dyn ObjectManager>, Thrown> {
        self.registry()?
            .get_manager_for_class(class)?
            .ok_or_else(|| logic(format!("No manager found for \"{class}\".")))
    }

    /// `objectManagers()`.
    ///
    /// # Errors
    ///
    /// What the registry throws.
    fn object_managers(&self) -> Result<Vec<Arc<dyn ObjectManager>>, Thrown> {
        Ok(self
            .registry()?
            .get_managers()?
            .into_iter()
            .map(|(_, manager)| manager)
            .collect())
    }

    /// `bidirectionalRelationshipMetadata($parent, $child, $field)`.
    ///
    /// # Errors
    ///
    /// What the mapping throws.
    fn bidirectional_relationship_metadata(
        &self,
        _parent: &str,
        _child: &str,
        _field: &str,
    ) -> Result<Option<RelationshipMetadata>, Thrown> {
        Ok(None)
    }

    /// `contains($object)`.
    ///
    /// # Errors
    ///
    /// What the object manager throws.
    fn contains(&self, object: &Object) -> Result<bool, Thrown>;

    /// `hasChanges($object)`: whether a managed object has changes that
    /// are not flushed.
    ///
    /// # Errors
    ///
    /// What the object manager throws.
    fn has_changes(&self, _object: &Object) -> Result<bool, Thrown> {
        Ok(false)
    }

    /// `getIdentifierValues($object)`.
    ///
    /// # Errors
    ///
    /// What the mapping throws.
    fn get_identifier_values(&self, object: &Object) -> Result<PhpArray, Thrown>;

    /// `isEmbeddable($object)`.
    ///
    /// # Errors
    ///
    /// What the mapping throws.
    fn is_embeddable(&self, object: &Object) -> Result<bool, Thrown>;

    /// `embeddablePropertiesFor($object, $owner)`: the fields of an
    /// embeddable object, `None` for another object.
    ///
    /// # Errors
    ///
    /// What the mapping throws.
    fn embeddable_properties_for(
        &self,
        object: &Object,
        owner: &str,
    ) -> Result<Option<PhpArray>, Thrown>;

    /// `disableDoctrineEvents($entityClass, $disabledClasses)`: disables
    /// the listeners (all of them for an empty list) and gives what
    /// restores them.
    ///
    /// # Errors
    ///
    /// What the event manager throws; a `LogicException` where it is not
    /// ported.
    fn disable_doctrine_events(
        &self,
        _entity_class: &str,
        _disabled_classes: &[String],
    ) -> Result<Restorer, Thrown> {
        Err(not_ported("disableDoctrineEvents()"))
    }

    /// `transactional($callback)`: runs the callback in a transaction,
    /// when the persistence layer supports it.
    ///
    /// # Errors
    ///
    /// What the callback or the transaction throws.
    fn transactional(
        &self,
        callback: &mut dyn FnMut() -> Result<Value, Thrown>,
    ) -> Result<Value, Thrown>;

    /// `registerPreFlushGhostInitializer($class)`: makes the object manager
    /// of the class load the tracked lazy ghosts before it computes its
    /// changes.
    ///
    /// # Errors
    ///
    /// What the registry throws.
    fn register_pre_flush_ghost_initializer(&self, _class: &str) -> Result<(), Thrown> {
        Ok(())
    }

    /// `truncate($class)`: deletes every object of the class.
    ///
    /// # Errors
    ///
    /// What the object manager throws.
    fn truncate(&self, _class: &str) -> Result<(), Thrown> {
        Err(not_ported("truncate()"))
    }

    /// `managedNamespaces()`: the namespaces of the entities.
    ///
    /// # Errors
    ///
    /// What the registry throws.
    fn managed_namespaces(&self) -> Result<Vec<String>, Thrown> {
        Ok(Vec::new())
    }

    /// `$objectManager->getRepository($class)::class`.
    ///
    /// # Errors
    ///
    /// What the object manager throws.
    fn repository_class(&self, _class: &str) -> Result<RepositoryClass, Thrown> {
        Err(not_ported("getRepository()::class"))
    }

    /// `isScheduledForInsert($object)`.
    ///
    /// # Errors
    ///
    /// What the object manager throws.
    fn is_scheduled_for_insert(&self, object: &Object) -> Result<bool, Thrown>;
}

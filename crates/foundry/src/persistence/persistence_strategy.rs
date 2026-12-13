//! Port of `PersistenceStrategy`: how the persistence manager reaches the
//! object managers of one kind of persistence (the ORM here).
//!
//! The methods of the abstract class that the ported factories do not
//! call are not ported (`truncate()`, `managedNamespaces()`,
//! `embeddablePropertiesFor()`, `disableDoctrineEvents()`,
//! `transactional()`, `hasChanges()`).
//!
//! Upstream: zenstruck/foundry src/Persistence/PersistenceStrategy.php

#![expect(
    clippy::disallowed_types,
    reason = "Doctrine's managers are shared objects (Arc), as PHP shares objects"
)]

use std::sync::Arc;

use php_value::{Object, PhpArray, Thrown};
use php2rust_doctrine_persistence::{ManagerRegistry, ObjectManager};

use super::relationship::RelationshipMetadata;
use crate::exception::logic;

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

    /// `isScheduledForInsert($object)`.
    ///
    /// # Errors
    ///
    /// What the object manager throws.
    fn is_scheduled_for_insert(&self, object: &Object) -> Result<bool, Thrown>;
}

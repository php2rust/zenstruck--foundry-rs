//! Port of `MongoPersistenceStrategy`.
//!
//! The registry is the `doctrine_mongodb` service: a
//! [`ManagerRegistryObject`], read when the strategy is used.
//!
//! `registerPreFlushGhostInitializer()` has nothing to do: the ODM port's
//! documents are native lazy objects, for which upstream returns early.
//!
//! Upstream: zenstruck/foundry src/Mongo/MongoPersistenceStrategy.php

#![expect(
    clippy::disallowed_types,
    reason = "Doctrine's managers are shared objects (Arc), as PHP shares objects"
)]

use std::fmt;
use std::sync::Arc;

use php_value::{Object, PhpArray, Thrown, Value};
use php2rust_doctrine_mongodb_odm::document_manager::{DocumentManager, document_manager_of};
use php2rust_doctrine_persistence::ManagerRegistry;
use php2rust_doctrine_persistence::mapping::ClassMetadata as _;
use symfony_dependency_injection::service_object::initialize_lazy_object;
use symfony_doctrine_bridge::manager_registry_object::ManagerRegistryObject;

use crate::persistence::doctrine_events_scope::{Restorer, remove_listeners, restore_listeners};
use crate::persistence::persistence_strategy::PersistenceStrategy;

/// `Zenstruck\Foundry\Mongo\MongoPersistenceStrategy`.
pub struct MongoPersistenceStrategy {
    registry: Value,
}

impl fmt::Debug for MongoPersistenceStrategy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MongoPersistenceStrategy")
            .finish_non_exhaustive()
    }
}

impl MongoPersistenceStrategy {
    /// `MongoPersistenceStrategy::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\Mongo\\MongoPersistenceStrategy";

    /// `new MongoPersistenceStrategy($registry)`.
    #[must_use]
    pub const fn new(registry: Value) -> Self {
        Self { registry }
    }

    /// `objectManagerFor($class)`, a `DocumentManager`.
    fn document_manager_for(&self, class: &str) -> Result<Arc<DocumentManager>, Thrown> {
        let om = self.object_manager_for(class)?;
        document_manager_of(om).ok_or_else(|| {
            Thrown::new(
                "TypeError",
                format!(
                    "The object manager of \"{class}\" is not a Doctrine\\ODM\\MongoDB\\DocumentManager"
                ),
                0,
            )
        })
    }
}

impl PersistenceStrategy for MongoPersistenceStrategy {
    fn registry(&self) -> Result<Arc<dyn ManagerRegistry>, Thrown> {
        let registry = initialize_lazy_object(&self.registry)
            .map_err(|e| Thrown::new(e.class(), e.message(), e.code()))?;
        ManagerRegistryObject::of(&registry).ok_or_else(|| {
            Thrown::new(
                "TypeError",
                format!(
                    "Zenstruck\\Foundry\\Persistence\\PersistenceStrategy::__construct(): Argument #1 ($registry) must be of type Doctrine\\Persistence\\ManagerRegistry, {} given",
                    registry.debug_type()
                ),
                0,
            )
        })
    }

    fn repository_class(&self, class: &str) -> Result<String, Thrown> {
        let dm = self.document_manager_for(class)?;
        let custom = dm
            .get_class_metadata(class)?
            .read()
            .custom_repository_class_name
            .clone();
        Ok(custom.unwrap_or_else(|| {
            dm.get_configuration()
                .get_default_document_repository_class_name()
                .to_owned()
        }))
    }

    fn contains(&self, object: &Object) -> Result<bool, Thrown> {
        let dm = self.document_manager_for(object.class())?;

        Ok(dm.contains(object) && !dm.get_unit_of_work().is_scheduled_for_insert(object))
    }

    fn has_changes(&self, object: &Object) -> Result<bool, Thrown> {
        let dm = self.document_manager_for(object.class())?;

        if !dm.contains(object) {
            return Ok(false);
        }

        // cannot use UOW::recomputeSingleEntityChangeSet() here as it wrongly computes embedded objects as changed
        let unit_of_work = dm.get_unit_of_work();
        unit_of_work.compute_change_set(&dm.get_class_metadata(object.class())?, object)?;

        Ok(!unit_of_work.get_document_change_set(object).is_empty())
    }

    fn get_identifier_values(&self, object: &Object) -> Result<PhpArray, Thrown> {
        self.document_manager_for(object.class())?
            .get_class_metadata(object.class())?
            .get_identifier_values(object)
    }

    fn embeddable_properties_for(
        &self,
        object: &Object,
        owner: &str,
    ) -> Result<Option<PhpArray>, Thrown> {
        let metadata = match self
            .document_manager_for(owner)?
            .get_class_metadata(object.class())
        {
            Ok(metadata) => metadata,
            // `catch (MappingException|MongoMappingException)`
            Err(e) if e.class.ends_with("MappingException") => return Ok(None),
            Err(e) => return Err(e),
        };

        if !metadata.is_embedded_document() {
            return Ok(None);
        }

        let mut properties = PhpArray::new();

        for field in metadata.get_field_names() {
            let value = metadata.get_field_value(object, &field)?;
            properties.insert(field.as_str(), value);
        }

        Ok(Some(properties))
    }

    fn is_embeddable(&self, object: &Object) -> Result<bool, Thrown> {
        Ok(self
            .document_manager_for(object.class())?
            .get_class_metadata(object.class())?
            .is_embedded_document())
    }

    fn disable_doctrine_events(
        &self,
        entity_class: &str,
        disabled_classes: &[String],
    ) -> Result<Restorer, Thrown> {
        let event_manager = self.document_manager_for(entity_class)?.get_event_manager();
        let removed = remove_listeners(&*event_manager, disabled_classes, &[]);

        Ok(Box::new(move || {
            restore_listeners(&*event_manager, removed);
        }))
    }

    fn transactional(
        &self,
        callback: &mut dyn FnMut() -> Result<Value, Thrown>,
    ) -> Result<Value, Thrown> {
        callback()
    }

    fn truncate(&self, class: &str) -> Result<(), Thrown> {
        self.document_manager_for(class)?
            .get_document_collection(class)?
            .delete_many(&Value::Array(PhpArray::new()), &PhpArray::new())?;
        Ok(())
    }

    fn is_scheduled_for_insert(&self, object: &Object) -> Result<bool, Thrown> {
        let dm = self.document_manager_for(object.class())?;
        let unit_of_work = dm.get_unit_of_work();

        Ok(unit_of_work.is_scheduled_for_insert(object)
            || unit_of_work.is_scheduled_for_upsert(object))
    }
}

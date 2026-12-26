//! Port of `MongoPersistenceStrategy`.
//!
//! The registry is the `doctrine_mongodb` service: a
//! [`ManagerRegistryObject`], read when the strategy is used.
//!
//! Upstream: zenstruck/foundry src/Mongo/MongoPersistenceStrategy.php

#![expect(
    clippy::disallowed_types,
    reason = "Doctrine's managers are shared objects (Arc), as PHP shares objects"
)]

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_doctrine_event_manager::EventListener;
use php2rs_doctrine_mongodb_odm::document_manager::{DocumentManager, document_manager_of};
use php2rs_doctrine_mongodb_odm::event;
use php2rs_doctrine_persistence::ManagerRegistry;
use php2rs_doctrine_persistence::mapping::ClassMetadata as _;
use symfony_dependency_injection::service_object::initialize_lazy_object;
use symfony_doctrine_bridge::manager_registry_object::ManagerRegistryObject;

use crate::persistence::doctrine_events_scope::Restorer;
use crate::persistence::initialize_tracked_ghosts_before_flush_listener::InitializeTrackedGhostsBeforeFlushListener;
use crate::persistence::persistence_strategy::PersistenceStrategy;
use crate::persistence::repository_class::{RepositoryClass, RepositoryKind};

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

    /// The document manager of a class.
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

    fn transactional(
        &self,
        callback: &mut dyn FnMut() -> Result<Value, Thrown>,
    ) -> Result<Value, Thrown> {
        callback()
    }

    fn contains(&self, object: &Object) -> Result<bool, Thrown> {
        let dm = self.document_manager_for(object.class())?;

        Ok(dm.contains(object) && !dm.get_unit_of_work().is_scheduled_for_insert(object))
    }

    fn register_pre_flush_ghost_initializer(&self, class: &str) -> Result<(), Thrown> {
        let dm = self.document_manager_for(class)?;

        if dm.get_configuration().is_native_lazy_object_enabled() {
            // ODM with native lazy objects skips uninitialized objects when computing changesets
            return Ok(());
        }

        InitializeTrackedGhostsBeforeFlushListener::register_to(
            &*dm.get_event_manager(),
            event::PRE_FLUSH,
        );
        Ok(())
    }

    fn has_changes(&self, object: &Object) -> Result<bool, Thrown> {
        let dm = self.document_manager_for(object.class())?;

        if !dm.contains(object) {
            return Ok(false);
        }

        // cannot use UOW::recomputeSingleEntityChangeSet() here as it wrongly computes embedded objects as changed
        dm.get_unit_of_work()
            .compute_change_set(&dm.get_class_metadata(object.class())?, object)?;

        Ok(!dm
            .get_unit_of_work()
            .get_document_change_set(object)
            .is_empty())
    }

    fn truncate(&self, class: &str) -> Result<(), Thrown> {
        self.document_manager_for(class)?
            .get_document_collection(class)?
            .delete_many(&Value::Array(PhpArray::new()), &PhpArray::new())?;
        Ok(())
    }

    fn repository_class(&self, class: &str) -> Result<RepositoryClass, Thrown> {
        Ok(RepositoryClass {
            name: self
                .document_manager_for(class)?
                .get_repository(class)?
                .repository_class()
                .to_owned(),
            kind: RepositoryKind::Document,
        })
    }

    fn embeddable_properties_for(
        &self,
        object: &Object,
        owner: &str,
    ) -> Result<Option<PhpArray>, Thrown> {
        let metadata = match self
            .document_manager_for(owner)
            .and_then(|dm| dm.get_class_metadata(object.class()))
        {
            Ok(metadata) => metadata,
            // `catch (MappingException|MongoMappingException)`
            Err(e) if e.class.ends_with("MappingException") => return Ok(None),
            Err(e) => return Err(e),
        };

        if !metadata.read().is_embedded_document {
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
        let metadata = self
            .document_manager_for(object.class())?
            .get_class_metadata(object.class())?;
        let is_embedded_document = metadata.read().is_embedded_document;
        Ok(is_embedded_document)
    }

    fn is_scheduled_for_insert(&self, object: &Object) -> Result<bool, Thrown> {
        let dm = self.document_manager_for(object.class())?;
        let uow = dm.get_unit_of_work();

        Ok(uow.is_scheduled_for_insert(object) || uow.is_scheduled_for_upsert(object))
    }

    fn get_identifier_values(&self, object: &Object) -> Result<PhpArray, Thrown> {
        self.object_manager_for(object.class())?
            .get_class_metadata(object.class())?
            .get_identifier_values(object)
    }

    fn disable_doctrine_events(
        &self,
        entity_class: &str,
        disabled_classes: &[String],
    ) -> Result<Restorer, Thrown> {
        let event_manager = self.document_manager_for(entity_class)?.get_event_manager();
        let mut removed: Vec<(String, Arc<dyn EventListener>)> = Vec::new();

        for (event_name, listeners) in event_manager.get_all_listeners() {
            for (_, listener) in listeners {
                if disabled_classes.is_empty()
                    || disabled_classes
                        .iter()
                        .any(|class| class == listener.class())
                {
                    event_manager.remove_event_listener(&[&event_name], &listener);
                    removed.push((event_name.clone(), listener));
                }
            }
        }

        Ok(Box::new(move || {
            for (event_name, listener) in removed {
                event_manager.add_event_listener(&[&event_name], listener);
            }
        }))
    }
}

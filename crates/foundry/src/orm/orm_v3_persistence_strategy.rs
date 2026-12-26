//! Port of `OrmV3PersistenceStrategy`, with what it inherits from
//! `AbstractORMPersistenceStrategy`.
//!
//! The registry is the `doctrine` service: a
//! [`ManagerRegistryObject`], read when the strategy is used.
//!
//! `hasChanges()` does not compute a change set on a clone of the unit of
//! work (orm-rs's unit of work cannot be cloned): it compares the fields
//! and to-one associations of the entity with its original data, as
//! `computeChangeSet()` does, without changing the unit of work.
//!
//! `transactional()` works on [`TransactionalConnection`]s: DBAL's
//! connections, and what a test gives in their place
//! ([`transactional_on`]), as PHPUnit mocks `Connection`.
//!
//! Upstream: zenstruck/foundry src/ORM/OrmV3PersistenceStrategy.php src/ORM/AbstractORMPersistenceStrategy.php

#![expect(
    clippy::disallowed_types,
    reason = "Doctrine's managers are shared objects (Arc), as PHP shares objects"
)]

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value};
use php2rs_doctrine_dbal::Connection;
use php2rs_doctrine_event_manager::EventListener;
use php2rs_doctrine_orm::entity_manager_interface::{EntityManagerInterface, entity_manager_of};
use php2rs_doctrine_orm::events;
use php2rs_doctrine_orm::exception::from_dbal;
use php2rs_doctrine_orm::mapping::association_mapping::AssociationMapping;
use php2rs_doctrine_orm::mapping::class_metadata::{ClassMetadataInfo, EntityListener};
use php2rs_doctrine_orm::mapping::ordered_map::OrderedMap;
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_doctrine_persistence::ManagerRegistry;
use php2rs_doctrine_persistence::php_reflection::is_a;
use symfony_dependency_injection::service_object::initialize_lazy_object;
use symfony_doctrine_bridge::manager_registry_object::ManagerRegistryObject;

use crate::exception::logic;
use crate::persistence::doctrine_events_scope::Restorer;
use crate::persistence::initialize_tracked_ghosts_before_flush_listener::InitializeTrackedGhostsBeforeFlushListener;
use crate::persistence::persistence_strategy::PersistenceStrategy;
use crate::persistence::relationship::RelationshipMetadata;
use crate::persistence::repository_class::{RepositoryClass, RepositoryKind};

/// `Zenstruck\Foundry\ORM\OrmV3PersistenceStrategy`.
pub struct OrmV3PersistenceStrategy {
    registry: Value,
}

impl fmt::Debug for OrmV3PersistenceStrategy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OrmV3PersistenceStrategy")
            .finish_non_exhaustive()
    }
}

impl OrmV3PersistenceStrategy {
    /// `OrmV3PersistenceStrategy::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\ORM\\OrmV3PersistenceStrategy";

    /// `new OrmV3PersistenceStrategy($registry)`.
    #[must_use]
    pub const fn new(registry: Value) -> Self {
        Self { registry }
    }

    /// The entity manager of a class.
    fn entity_manager_for(&self, class: &str) -> Result<Arc<dyn EntityManagerInterface>, Thrown> {
        let om = self.object_manager_for(class)?;
        entity_manager_of(om).ok_or_else(|| {
            Thrown::new(
                "TypeError",
                format!("The object manager of \"{class}\" is not a Doctrine\\ORM\\EntityManagerInterface"),
                0,
            )
        })
    }

    /// `getAssociationMapping($entityClass, $targetEntity, $field)`: the
    /// target entity and the inverse field of the mapping, with its kind.
    fn association(
        &self,
        entity_class: &str,
        target_entity: &str,
        field: &str,
    ) -> Result<Option<(String, Option<RelationshipMetadata>)>, Thrown> {
        let em = self.entity_manager_for(entity_class)?;
        let Ok(metadata) = em.get_class_metadata(entity_class) else {
            return Ok(None);
        };
        let Ok(association_mapping) = metadata.read().get_association_mapping(field).cloned()
        else {
            return Ok(None);
        };

        if !is_a(target_entity, &association_mapping.target_entity) {
            return Ok(None);
        }

        let inverse_field = if association_mapping.is_owning_side() {
            association_mapping.inversed_by.clone()
        } else {
            association_mapping.mapped_by.clone()
        };

        let target_entity = association_mapping.target_entity.clone();
        let Some(inverse_field) = inverse_field else {
            return Ok(Some((target_entity, None)));
        };

        let relationship = if association_mapping.is_one_to_many() {
            Some(RelationshipMetadata::OneToMany {
                collection_index_by_path: self
                    .index_by_path(&target_entity, &association_mapping)?,
                inverse_field,
            })
        } else if association_mapping.is_one_to_one() {
            Some(RelationshipMetadata::OneToOne {
                inverse_field,
                is_owning: association_mapping.is_owning_side(),
            })
        } else if association_mapping.is_many_to_one() {
            Some(RelationshipMetadata::ManyToOne {
                collection_index_by_path: self.inverse_collection_index_by_path(
                    &target_entity,
                    entity_class,
                    &inverse_field,
                )?,
                inverse_field,
            })
        } else {
            None
        };

        Ok(Some((target_entity, relationship)))
    }

    /// `inverseCollectionIndexByPath($entityClass, $elementClass, $field)`.
    fn inverse_collection_index_by_path(
        &self,
        entity_class: &str,
        element_class: &str,
        field: &str,
    ) -> Result<Option<Vec<String>>, Thrown> {
        let metadata = self
            .entity_manager_for(entity_class)?
            .get_class_metadata(entity_class)?;
        let association_mapping = metadata.read().get_association_mapping(field)?.clone();

        if !association_mapping.is_one_to_many() {
            return Ok(None);
        }
        self.index_by_path(element_class, &association_mapping)
    }

    /// The index path of an indexed collection of `element_class`
    /// objects, `None` when the collection is not indexed.
    fn index_by_path(
        &self,
        element_class: &str,
        association_mapping: &AssociationMapping,
    ) -> Result<Option<Vec<String>>, Thrown> {
        if !association_mapping.is_indexed() {
            return Ok(None);
        }
        self.index_by_property_path(element_class, association_mapping.index_by()?)
            .map(Some)
    }

    /// `indexByPropertyPath($class, $indexBy)`.
    ///
    /// Doctrine accepts as "indexBy" either a field or the join column of a to-one association:
    /// the latter is resolved to the referenced field of the associated entity.
    fn index_by_property_path(&self, class: &str, index_by: &str) -> Result<Vec<String>, Thrown> {
        let metadata = self.entity_manager_for(class)?.get_class_metadata(class)?;

        let Some((association, target_class, referenced_column)) =
            association_of_join_column(&metadata.read(), index_by)?
        else {
            return Ok(vec![index_by.to_owned()]);
        };

        let target_field = self
            .entity_manager_for(&target_class)?
            .get_class_metadata(&target_class)?
            .read()
            .get_field_for_column(&referenced_column)?;

        Ok(vec![association, target_field])
    }
}

/// The to-one association whose join column is `index_by`, its target
/// class and its referenced column; `None` when `index_by` is a field, or
/// no join column.
fn association_of_join_column(
    metadata: &ClassMetadataInfo,
    index_by: &str,
) -> Result<Option<(String, String, String)>, Thrown> {
    if metadata.has_field(index_by) {
        return Ok(None);
    }

    metadata
        .get_association_names()
        .into_iter()
        .find(|name| {
            metadata
                .get_single_association_join_column_name(name)
                .is_ok_and(|column| column == index_by)
        })
        .map(|association| {
            let target_class = metadata.get_association_target_class(&association)?;
            let referenced_column =
                metadata.get_single_association_referenced_join_column_name(&association)?;
            Ok((association, target_class, referenced_column))
        })
        .transpose()
}

/// `removeGlobalListeners($om, $disabledClasses)`: the listeners removed
/// from each event.
fn remove_global_listeners(
    em: &dyn EntityManagerInterface,
    disabled_classes: &[String],
) -> Vec<(String, Arc<dyn EventListener>)> {
    let mut removed = Vec::new();

    let event_manager = em.get_event_manager();
    for (event_name, listeners) in event_manager.get_all_listeners() {
        // Removing mapping infrastructure listeners (e.g. DoctrineBundle's AttachEntityListenersListener)
        // would permanently corrupt the metadata of any class loaded for the first time during the
        // disabling window: its #[AsEntityListener] listeners would be cached away forever.
        if disabled_classes.is_empty()
            && matches!(
                event_name.as_str(),
                events::LOAD_CLASS_METADATA | events::ON_CLASS_METADATA_NOT_FOUND
            )
        {
            continue;
        }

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

    removed
}

/// `removeEntityListeners($om, $entityClass, $disabledClasses)`: the
/// entity listeners the class had.
fn remove_entity_listeners(
    em: &dyn EntityManagerInterface,
    entity_class: &str,
    disabled_classes: &[String],
) -> Result<OrderedMap<Vec<EntityListener>>, Thrown> {
    let metadata = em.get_class_metadata(entity_class)?;
    let original = metadata.read().entity_listeners.clone();

    if original.is_empty() {
        return Ok(original);
    }

    let mut kept = OrderedMap::new();
    if !disabled_classes.is_empty() {
        for (event_name, listeners) in original.iter() {
            let listeners: Vec<EntityListener> = listeners
                .iter()
                .filter(|listener| !disabled_classes.contains(&listener.class))
                .cloned()
                .collect();
            if !listeners.is_empty() {
                kept.insert(event_name, listeners);
            }
        }
    }
    metadata.write().entity_listeners = kept;

    Ok(original)
}

impl PersistenceStrategy for OrmV3PersistenceStrategy {
    fn managed_namespaces(&self) -> Result<Vec<String>, Thrown> {
        // array_merge(): a later manager's namespace replaces that of the same alias
        let mut namespaces: Vec<(String, String)> = Vec::new();
        for manager in self.object_managers()? {
            let Some(em) = entity_manager_of(manager) else {
                continue;
            };
            for (alias, namespace) in em.get_configuration().get_entity_namespaces() {
                match namespaces.iter_mut().find(|(known, _)| *known == alias) {
                    Some(known) => known.1 = namespace,
                    None => namespaces.push((alias, namespace)),
                }
            }
        }
        Ok(namespaces.into_iter().map(|(_, n)| n).collect())
    }

    fn repository_class(&self, class: &str) -> Result<RepositoryClass, Thrown> {
        Ok(RepositoryClass {
            name: self
                .entity_manager_for(class)?
                .get_repository(class)?
                .get_repository_class()
                .to_owned(),
            kind: RepositoryKind::Entity,
        })
    }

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

    fn bidirectional_relationship_metadata(
        &self,
        parent: &str,
        child: &str,
        field: &str,
    ) -> Result<Option<RelationshipMetadata>, Thrown> {
        let Some((target_entity, relationship)) = self.association(parent, child, field)? else {
            return Ok(None);
        };

        if !is_a(child, &target_entity) {
            // is_a() handles inheritance as well
            return Err(logic(format!(
                "Cannot find correct association named \"{field}\" between classes [parent: \"{parent}\", child: \"{child}\"]"
            )));
        }

        Ok(relationship)
    }

    fn contains(&self, object: &Object) -> Result<bool, Thrown> {
        let em = self.entity_manager_for(object.class())?;
        Ok(em.contains(object)? && !em.get_unit_of_work().is_scheduled_for_insert(object))
    }

    fn register_pre_flush_ghost_initializer(&self, class: &str) -> Result<(), Thrown> {
        let em = self.entity_manager_for(class)?;

        if em.get_configuration().is_native_lazy_objects_enabled() {
            // ORM >= 3.4 with native lazy objects skips uninitialized objects when computing changesets
            return Ok(());
        }

        InitializeTrackedGhostsBeforeFlushListener::register_to(
            &*em.get_event_manager(),
            events::PRE_FLUSH,
        );
        Ok(())
    }

    fn has_changes(&self, object: &Object) -> Result<bool, Thrown> {
        let em = self.entity_manager_for(object.class())?;

        if !em.contains(object)? {
            return Ok(false);
        }

        let original = em.get_unit_of_work().get_original_entity_data(object);
        let metadata = em.get_class_metadata(object.class())?;
        let info = metadata.read();
        let names = info.get_field_names().into_iter().chain(
            info.get_association_names()
                .into_iter()
                .filter(|name| info.is_single_valued_association(name)),
        );
        for name in names {
            if (info.is_identifier(&name) && info.is_id_generator_identity())
                || info.version_field.as_deref() == Some(name.as_str())
            {
                continue;
            }
            // skip field, its a partially omitted one!
            let Some(original_value) = original.get(&Key::from(name.as_str())) else {
                continue;
            };
            if !original_value.identical(&info.get_field_value(object, &name)?) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn get_identifier_values(&self, object: &Object) -> Result<PhpArray, Thrown> {
        let om = self.object_manager_for(object.class())?;
        let identifiers = om
            .get_class_metadata(object.class())?
            .get_identifier_values(object)?;

        // "Derived entities" could return an entity as part of the identifier array
        let mut values = PhpArray::new();
        for (key, value) in identifiers.iter() {
            let value = match value {
                Value::Object(entity) if om.contains(entity) => {
                    let id_values = om
                        .get_class_metadata(entity.class())?
                        .get_identifier_values(entity)?;
                    // for now we don't support composite identifiers for derived entities
                    if id_values.len() == 1 {
                        id_values.values().next().cloned().unwrap_or_default()
                    } else {
                        Value::Array(id_values)
                    }
                }
                value => value.clone(),
            };
            values.insert(key.clone(), value);
        }
        Ok(values)
    }

    fn embeddable_properties_for(
        &self,
        object: &Object,
        owner: &str,
    ) -> Result<Option<PhpArray>, Thrown> {
        let metadata = match self
            .entity_manager_for(owner)
            .and_then(|em| em.get_class_metadata(object.class()))
        {
            Ok(metadata) => metadata,
            // `catch (MappingException|ORMMappingException)`
            Err(e) if e.class.ends_with("MappingException") => return Ok(None),
            Err(e) => return Err(e),
        };
        let metadata = metadata.read();

        if !metadata.is_embedded_class {
            return Ok(None);
        }

        let mut properties = PhpArray::new();

        for field in metadata.get_field_names() {
            let value = metadata.get_field_value(object, &field)?;
            properties.insert(field.as_str(), value);
        }
        drop(metadata);

        Ok(Some(properties))
    }

    fn is_embeddable(&self, object: &Object) -> Result<bool, Thrown> {
        let em = self.entity_manager_for(object.class())?;
        let metadata = em.get_class_metadata(object.class())?;
        let is_embedded_class = metadata.read().is_embedded_class;
        Ok(is_embedded_class)
    }

    /// `disableDoctrineEvents($entityClass, $disabledClasses)`.
    fn disable_doctrine_events(
        &self,
        entity_class: &str,
        disabled_classes: &[String],
    ) -> Result<Restorer, Thrown> {
        let em = self.entity_manager_for(entity_class)?;

        // Entity listeners first: getClassMetadata() triggers loadClassMetadata which registers
        // #[AsEntityListener] listeners. Global listeners must still be active at that point.
        let entity_listeners_backup =
            remove_entity_listeners(&*em, entity_class, disabled_classes)?;
        let global_listeners_backup = remove_global_listeners(&*em, disabled_classes);

        let entity_class = entity_class.to_owned();
        Ok(Box::new(move || {
            let event_manager = em.get_event_manager();
            for (event_name, listener) in global_listeners_backup {
                event_manager.add_event_listener(&[&event_name], listener);
            }
            if !entity_listeners_backup.is_empty()
                && let Ok(metadata) = em.get_class_metadata(&entity_class)
            {
                metadata.write().entity_listeners = entity_listeners_backup;
            }
        }))
    }

    /// `truncate($class)` (`AbstractORMPersistenceStrategy`).
    fn truncate(&self, class: &str) -> Result<(), Thrown> {
        run_now(
            self.entity_manager_for(class)?
                .create_query(&format!("DELETE {class} e"))
                .execute(None, None),
        )?;
        Ok(())
    }

    fn is_scheduled_for_insert(&self, object: &Object) -> Result<bool, Thrown> {
        Ok(self
            .entity_manager_for(object.class())?
            .get_unit_of_work()
            .is_scheduled_for_insert(object))
    }

    fn transactional(
        &self,
        callback: &mut dyn FnMut() -> Result<Value, Thrown>,
    ) -> Result<Value, Thrown> {
        let mut connections: Vec<Arc<dyn TransactionalConnection>> = Vec::new();
        for om in self.object_managers()? {
            let Some(em) = entity_manager_of(om) else {
                continue;
            };
            connections.push(Arc::clone(em.get_connection()) as Arc<dyn TransactionalConnection>);
        }
        transactional_on(&connections, callback)
    }
}

/// What `AbstractORMPersistenceStrategy::transactional()` calls on a
/// connection.
pub trait TransactionalConnection: Send + Sync {
    /// `beginTransaction()`.
    ///
    /// # Errors
    ///
    /// What the database throws.
    fn begin_transaction(&self) -> Result<(), Thrown>;

    /// `commit()`.
    ///
    /// # Errors
    ///
    /// What the database throws.
    fn commit(&self) -> Result<(), Thrown>;

    /// `rollBack()`.
    ///
    /// # Errors
    ///
    /// What the database throws.
    fn roll_back(&self) -> Result<(), Thrown>;
}

impl TransactionalConnection for Connection {
    fn begin_transaction(&self) -> Result<(), Thrown> {
        run_now(async {
            Self::begin_transaction(self)
                .await
                .map_err(|e| from_dbal(&e))
        })
    }

    fn commit(&self) -> Result<(), Thrown> {
        run_now(async { Self::commit(self).await.map_err(|e| from_dbal(&e)) })
    }

    fn roll_back(&self) -> Result<(), Thrown> {
        run_now(async { Self::roll_back(self).await.map_err(|e| from_dbal(&e)) })
    }
}

/// `AbstractORMPersistenceStrategy::transactional($callback)` on the
/// connections of the object managers.
///
/// One transaction per connection
/// (`spl_object_id()`), committed after the callback; those still open
/// when something fails are rolled back.
///
/// # Errors
///
/// What the callback or a connection throws; an error of a rollback
/// replaces the original one, which becomes its previous exception (PHP's
/// `finally`).
pub fn transactional_on(
    connections: &[Arc<dyn TransactionalConnection>],
    callback: &mut dyn FnMut() -> Result<Value, Thrown>,
) -> Result<Value, Thrown> {
    let mut unique: Vec<&Arc<dyn TransactionalConnection>> = Vec::new();
    for connection in connections {
        if !unique.iter().any(|known| Arc::ptr_eq(known, connection)) {
            unique.push(connection);
        }
    }

    // the transactions begun here and not committed yet: a connection may already be in an outer
    // transaction (eg: DAMA), so isTransactionActive() cannot tell which ones are still ours
    let mut open: Vec<&Arc<dyn TransactionalConnection>> = Vec::new();

    let result = (|| {
        for connection in &unique {
            connection.begin_transaction()?;
            open.push(*connection);
        }

        let result = callback()?;

        for connection in &unique {
            connection.commit()?;
            open.retain(|known| !Arc::ptr_eq(*known, *connection));
        }

        Ok(result)
    })();

    // in "finally", so that an error while rolling back doesn't hide the original one
    let mut result = result;
    for connection in open {
        if let Err(mut e) = connection.roll_back() {
            if let Err(original) = result {
                chain_previous(&mut e, original);
            }
            result = Err(e);
        }
    }
    result
}

/// PHP's chaining of the exception thrown in `finally` to the one in
/// flight: the last of its previous exceptions gets it.
fn chain_previous(e: &mut Thrown, original: Thrown) {
    match &mut e.previous {
        Some(previous) => chain_previous(previous, original),
        None => e.previous = Some(Box::new(original)),
    }
}

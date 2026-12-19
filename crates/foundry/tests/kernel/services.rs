//! The Rust constructors of the fixture services the test kernel makes:
//! PHP's container runs `new $class(...)`, a Rust container calls these.
//!
//! Upstream: zenstruck/foundry tests/Fixture/Stories/ServiceStory.php tests/Fixture/Factories/ArrayFactory.php tests/Fixture/Factories/Object1Factory.php tests/Fixture/DoctrineEvents/DoctrineEventsSubscriber.php tests/Fixture/InMemory/InMemoryAddressRepository.php tests/Fixture/InMemory/InMemoryContactRepository.php tests/Fixture/DoctrineCascadeRelationship/ChangeCascadePersistOnLoadClassMetadataListener.php tests/Fixture/DoctrineCascadeRelationship/DoctrineCascadeRelationshipMetadata.php

#![expect(
    clippy::disallowed_types,
    reason = "listeners are shared by the container and the event manager (Arc)"
)]

use std::any::Any;
use std::result::Result as StdResult;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use doctrine_bundle::services::ServiceObject as BundleServiceObject;
use doctrine_bundle::services::dbal::{MIDDLEWARE_INTERFACES, MiddlewareService};
use doctrine_bundle::services::orm::ListenerObject;
use foundry::factory::{
    ARRAY_FACTORY, FACTORY, FactoryDefinition, OBJECT_FACTORY, PERSISTENT_OBJECT_FACTORY,
};
use foundry::services::{ORM_RESETTER, ResetterService, ServiceObject, container_error};
use foundry::story::{STORY, Story};
use php_value::{Object, PhpArray, Thrown, Value};
use php2rust_doctrine_event_manager::{EventArgs, EventListener, ListenerError, undefined_method};
use php2rust_doctrine_orm::entity_manager_interface::EntityManagerInterface;
use php2rust_doctrine_orm::event::{
    LifecycleEventArgs, LoadClassMetadataEventArgs, PreUpdateEventArgs,
};
use php2rust_doctrine_orm::id::register_custom_generator;
use php2rust_doctrine_orm::object::EntityObject;
use php2rust_doctrine_orm::tools::attach_entity_listeners_listener::AttachEntityListenersListener;
use symfony_dependency_injection::class_metadata::{ClassMetadata, ClassRegistry};
use symfony_dependency_injection::exception::Result;
use symfony_doctrine_bridge::id_generator::{UlidGenerator, ulid_generator};
use symfony_event_dispatcher::dependency_injection::CallableObject;
use symfony_http_kernel::services::argument;
use symfony_uid::value::{Uid, UidValue};

use super::CASCADE_LISTENER;
use crate::fixture::events::{FOUNDRY_EVENT_LISTENER, FoundryEventListener};
use crate::fixture::factories::{ArrayFactory, Object1Factory};
use crate::fixture::reset_database::{
    DOCTRINE_MIDDLEWARE, DoctrineMiddleware, ORM_RESETTER_DECORATOR, OrmResetterDecorator,
};
use crate::fixture::stories::{
    FIXTURE_STORIES, GLOBAL_INVOKABLE_SERVICE, GlobalInvokableService, SERVICE_STORY, ServiceStory,
};
use crate::fixture::{doctrine_events, entity, prop, text};

/// A poisoned lock as the panic left it (PHP has no poisoning).
#[expect(clippy::disallowed_methods, reason = "PHP has no lock poisoning")]
fn ignore_poison<T>(poisoned: PoisonError<MutexGuard<'_, T>>) -> MutexGuard<'_, T> {
    poisoned.into_inner()
}

/// `DoctrineCascadeRelationshipMetadata`: whether a relationship cascades
/// the persist operation (and removes orphans).
#[expect(clippy::struct_excessive_bools, reason = "upstream's properties")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoctrineCascadeRelationshipMetadata {
    /// `$class`.
    pub class: String,
    /// `$field`.
    pub field: String,
    /// `$cascade`.
    pub cascade: bool,
    /// `$orphanRemoval`.
    pub orphan_removal: bool,
}

/// `ChangeCascadePersistOnLoadClassMetadataListener`: changes the
/// "cascade persist" value of the relationships of its metadata when
/// Doctrine loads their class's mapping.
#[derive(Debug, Default)]
pub struct ChangeCascadePersistOnLoadClassMetadataListener {
    metadata: Mutex<Vec<DoctrineCascadeRelationshipMetadata>>,
}

impl ChangeCascadePersistOnLoadClassMetadataListener {
    /// `loadClassMetadata($eventArgs)`.
    fn load_class_metadata(&self, event_args: &LoadClassMetadataEventArgs) {
        let class_metadata = event_args.get_class_metadata();
        let name = class_metadata.read().name.clone();

        for metadatum in self.metadata.lock().unwrap_or_else(ignore_poison).iter() {
            if name == metadatum.class {
                let mut class_metadata = class_metadata.write();
                if let Some(mapping) = class_metadata
                    .association_mappings
                    .get_mut(&metadatum.field)
                {
                    mapping.cascade = if metadatum.cascade {
                        vec!["persist".to_owned()]
                    } else {
                        Vec::new()
                    };

                    if metadatum.orphan_removal {
                        mapping.orphan_removal = true;
                    }
                }
            }
        }
    }
}

/// The argument of `withMetadata()`, passed to the listener through
/// [`EventListener::call`] (as [`AddEntityListener`]).
struct WithMetadata(Vec<DoctrineCascadeRelationshipMetadata>);

impl EventArgs for WithMetadata {}

/// `$changeCascadePersistListener->withMetadata($metadata)`.
pub fn with_metadata(
    listener: &Value,
    metadata: Vec<DoctrineCascadeRelationshipMetadata>,
) -> Result<(), ListenerError> {
    ListenerObject::of(listener)
        .ok_or_else(|| undefined_method(CASCADE_LISTENER, "withMetadata"))?
        .call("withMetadata", &WithMetadata(metadata))
}

impl EventListener for ChangeCascadePersistOnLoadClassMetadataListener {
    fn call(&self, event_name: &str, event_args: &dyn EventArgs) -> Result<(), ListenerError> {
        match event_name {
            "withMetadata" => {
                if let Some(WithMetadata(metadata)) =
                    (event_args as &dyn Any).downcast_ref::<WithMetadata>()
                {
                    self.metadata
                        .lock()
                        .unwrap_or_else(ignore_poison)
                        .clone_from(metadata);
                }
                Ok(())
            }
            "loadClassMetadata" => {
                if let Some(event_args) =
                    (event_args as &dyn Any).downcast_ref::<LoadClassMetadataEventArgs>()
                {
                    self.load_class_metadata(event_args);
                }
                Ok(())
            }
            _ => Err(undefined_method(CASCADE_LISTENER, event_name)),
        }
    }

    fn class(&self) -> &str {
        CASCADE_LISTENER
    }
}

/// `...\\Fixture\\DoctrineEvents\\DoctrineEventsSubscriber`.
pub const DOCTRINE_EVENTS_SUBSCRIBER: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\DoctrineEventsSubscriber";

/// The entities `DoctrineEventsSubscriber::prePersist()` renames.
const ENTITIES_FOR_DOCTRINE_EVENTS: [&str; 3] = [
    "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\EntityForDoctrineEvents",
    "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\ParentEntityForDoctrineEvents",
    "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\ChildEntityForDoctrineEvents",
];

/// `$object->name`.
fn name(object: &Object) -> String {
    text(&prop(object, "name"))
}

/// `#[AsDoctrineListener(event: Events::prePersist)]` and
/// `#[AsDoctrineListener(event: Events::preUpdate)]`
/// `DoctrineEventsSubscriber`: appends to the name of the entities
/// for Doctrine events.
struct DoctrineEventsSubscriber;

impl EventListener for DoctrineEventsSubscriber {
    fn call(&self, event_name: &str, event_args: &dyn EventArgs) -> Result<(), ListenerError> {
        let event_args = event_args as &dyn Any;
        match event_name {
            "prePersist" => {
                if let Some(event_args) = event_args.downcast_ref::<LifecycleEventArgs>() {
                    let object = event_args.get_object();
                    if ENTITIES_FOR_DOCTRINE_EVENTS
                        .iter()
                        .any(|class| object.instance_of(class))
                    {
                        let name = format!("{} (from Doctrine event)", name(object));
                        entity(object).set("name", Value::from(name));
                    }
                }
                Ok(())
            }
            "preUpdate" => {
                if let Some(event_args) = event_args.downcast_ref::<PreUpdateEventArgs>() {
                    let object = event_args.get_object();
                    if object.instance_of(ENTITIES_FOR_DOCTRINE_EVENTS[0]) {
                        let name = format!("{} (from Doctrine preUpdate event)", name(object));
                        event_args
                            .set_new_value("name", Value::from(name))
                            .map_err(|e| Box::new(e) as ListenerError)?;
                    }
                }
                Ok(())
            }
            _ => Err(undefined_method(DOCTRINE_EVENTS_SUBSCRIBER, event_name)),
        }
    }

    fn class(&self) -> &str {
        DOCTRINE_EVENTS_SUBSCRIBER
    }
}

/// `Doctrine\\ORM\\Tools\\AttachEntityListenersListener`.
const ATTACH_ENTITY_LISTENERS: &str = "Doctrine\\ORM\\Tools\\AttachEntityListenersListener";

/// The arguments of `addEntityListener()`, passed to the listener
/// through [`EventListener::call`] (the only method a listener object's
/// method table reaches).
struct AddEntityListener {
    entity_class: String,
    listener_class: String,
    event_name: Option<String>,
    listener_callback: Option<String>,
}

impl EventArgs for AddEntityListener {}

/// `AttachEntityListenersListener` with its `addEntityListener()` method
/// (DoctrineBundle-rs's service does not have it).
struct AttachEntityListeners(Arc<AttachEntityListenersListener>);

impl EventListener for AttachEntityListeners {
    fn call(&self, event_name: &str, event_args: &dyn EventArgs) -> Result<(), ListenerError> {
        let event_args = event_args as &dyn Any;
        match event_name {
            "loadClassMetadata" => {
                if let Some(event_args) = event_args.downcast_ref::<LoadClassMetadataEventArgs>() {
                    let hook = self.0.hook();
                    hook(event_args.get_class_metadata())
                        .map_err(|e| Box::new(e) as ListenerError)?;
                }
                Ok(())
            }
            "addEntityListener" => {
                if let Some(add) = event_args.downcast_ref::<AddEntityListener>() {
                    self.0.add_entity_listener(
                        &add.entity_class,
                        &add.listener_class,
                        add.event_name.as_deref(),
                        add.listener_callback.as_deref(),
                    );
                }
                Ok(())
            }
            _ => Err(undefined_method(ATTACH_ENTITY_LISTENERS, event_name)),
        }
    }

    fn class(&self) -> &str {
        ATTACH_ENTITY_LISTENERS
    }
}

/// `$listener->addEntityListener($entityClass, $listenerClass, $eventName, $listenerCallback)`.
fn add_entity_listener(
    listener: &dyn EventListener,
    arguments: &[Value],
) -> StdResult<Value, Thrown> {
    let text = |i: usize| match arguments.get(i) {
        Some(Value::Null) | None => None,
        Some(value) => Some(text(value)),
    };
    let add = AddEntityListener {
        entity_class: text(0).unwrap_or_default(),
        listener_class: text(1).unwrap_or_default(),
        event_name: text(2),
        listener_callback: text(3),
    };
    listener
        .call("addEntityListener", &add)
        .map_err(|e| Thrown::new("Error", e.to_string(), 0))?;
    Ok(Value::Null)
}

/// `UlidGenerator::generateId()` (no `ulid.factory`: `FrameworkBundle`
/// sets none for the kernel's `uid` configuration).
fn generate_ulid(
    em: &dyn EntityManagerInterface,
    _entity: Option<&Object>,
) -> StdResult<Value, Thrown> {
    UlidGenerator::new(None)
        .generate_id(em, &Value::Null)
        .map(|ulid| UidValue::value(Uid::Ulid(ulid)))
}

/// The id generators of the fixture entities' mapping.
pub fn register_id_generators() {
    register_custom_generator(ulid_generator::CLASS, generate_ulid);
}

/// Sets the constructor of `class`.
fn add(
    registry: &mut ClassRegistry,
    class: &str,
    constructor: impl Fn(&PhpArray) -> Result<Value> + Send + Sync + 'static,
) {
    let metadata = registry
        .class(class)
        .map_or_else(|| ClassMetadata::class(class), |c| (*c).clone())
        .with_constructor(constructor);
    registry.add_class(metadata);
}

/// `public static function _class(): string { return $target; }` of the
/// in-memory repository `class`.
fn in_memory_repository(registry: &mut ClassRegistry, class: &str, target: &str) {
    let Some(metadata) = registry.class(class) else {
        return;
    };
    let mut metadata = (*metadata).clone();
    for method in &mut metadata.methods {
        if method.name == "_class" {
            method.returns = Some(Value::from(target));
        }
    }
    registry.add_class(metadata);
}

/// The `?UrlGeneratorInterface $router` argument of a factory service.
fn router(arguments: &PhpArray) -> Option<Value> {
    match argument(arguments, 0, "router") {
        Value::Null => None,
        router => Some(router),
    }
}

/// A factory service: the factory class `class` (which extends `parents`)
/// over its definition.
fn factory_service(
    class: &str,
    parents: &'static [&'static str],
    definition: Arc<dyn FactoryDefinition>,
) -> Value {
    ServiceObject::value(class, parents, definition)
}

/// The constructors of `ResetDatabaseTestKernel`'s services.
fn register_reset_database_classes(registry: &mut ClassRegistry) {
    add(registry, GLOBAL_INVOKABLE_SERVICE, |_| {
        Ok(Value::new_object(GlobalInvokableService))
    });
    add(registry, DOCTRINE_MIDDLEWARE, |_| {
        Ok(BundleServiceObject::value(
            DOCTRINE_MIDDLEWARE,
            MIDDLEWARE_INTERFACES,
            Arc::new(MiddlewareService::Other(Arc::new(DoctrineMiddleware))),
        ))
    });
    add(registry, ORM_RESETTER_DECORATOR, |arguments| {
        let decorated = ServiceObject::<ResetterService>::of(&argument(arguments, 0, "decorated"))
            .ok_or_else(|| container_error(&Thrown::new("TypeError", "$decorated", 0)))?;
        Ok(ServiceObject::value(
            ORM_RESETTER_DECORATOR,
            &[ORM_RESETTER],
            Arc::new(OrmResetterDecorator::service((*decorated).clone())),
        ))
    });
}

/// Adds the constructors of the fixture services to `registry`.
pub fn register_classes(registry: &mut ClassRegistry) {
    let array_factory = ArrayFactory::default();
    let class = array_factory.factory_class().to_owned();
    add(registry, &class.clone(), move |arguments| {
        Ok(factory_service(
            &class,
            &[FACTORY, ARRAY_FACTORY],
            Arc::new(ArrayFactory {
                router: router(arguments),
            }),
        ))
    });
    for factory in doctrine_events::services() {
        let class = factory.factory_class().to_owned();
        add(registry, &class.clone(), move |_arguments| {
            Ok(factory_service(
                &class,
                &[FACTORY, OBJECT_FACTORY, PERSISTENT_OBJECT_FACTORY],
                Arc::clone(&factory),
            ))
        });
    }
    add(registry, SERVICE_STORY, |arguments| {
        let story: Arc<dyn Story> = Arc::new(ServiceStory {
            router: argument(arguments, 0, "router"),
        });
        Ok(ServiceObject::value(SERVICE_STORY, &[STORY], story))
    });
    let object1_factory = Object1Factory::default();
    let class = object1_factory.factory_class().to_owned();
    add(registry, &class.clone(), move |arguments| {
        Ok(factory_service(
            &class,
            &[FACTORY, OBJECT_FACTORY],
            Arc::new(Object1Factory {
                router: router(arguments),
            }),
        ))
    });
    add(registry, DOCTRINE_EVENTS_SUBSCRIBER, |_| {
        let listener: Arc<dyn EventListener> = Arc::new(DoctrineEventsSubscriber);
        Ok(ListenerObject::value(
            DOCTRINE_EVENTS_SUBSCRIBER,
            &[],
            listener,
        ))
    });
    for class in FIXTURE_STORIES {
        add(registry, class.name, move |_| {
            let story: Arc<dyn Story> = (class.new)().map_err(|e| container_error(&e))?.into();
            Ok(ServiceObject::value(class.name, &[STORY], story))
        });
    }
    add(registry, FOUNDRY_EVENT_LISTENER, |_| {
        Ok(CallableObject::new(Arc::new(FoundryEventListener)).into_value())
    });
    for class in doctrine_events::ENTITY_LISTENERS {
        add(registry, class, move |_| {
            Ok(EntityObject::object(class).map_or(Value::Null, Value::Object))
        });
    }
    add(registry, ATTACH_ENTITY_LISTENERS, |_| {
        let listener: Arc<dyn EventListener> = Arc::new(AttachEntityListeners(Arc::new(
            AttachEntityListenersListener::new(),
        )));
        Ok(ListenerObject::with_methods(
            ATTACH_ENTITY_LISTENERS,
            &[],
            listener,
            &[("addEntityListener", add_entity_listener)],
        ))
    });
    in_memory_repository(
        registry,
        "Zenstruck\\Foundry\\Tests\\Fixture\\InMemory\\InMemoryAddressRepository",
        "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\Address",
    );
    in_memory_repository(
        registry,
        "Zenstruck\\Foundry\\Tests\\Fixture\\InMemory\\InMemoryContactRepository",
        "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\Contact",
    );
    register_reset_database_classes(registry);
    add(registry, CASCADE_LISTENER, |_| {
        let listener: Arc<dyn EventListener> =
            Arc::new(ChangeCascadePersistOnLoadClassMetadataListener::default());
        Ok(ListenerObject::value(CASCADE_LISTENER, &[], listener))
    });
}

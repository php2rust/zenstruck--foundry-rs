//! `tests/Fixture/DoctrineEvents/`: the factories, which are services of
//! the test kernel, each a [`FactoryDefinition`] of `name` (a word) and
//! the relationship its entity needs; the entity listeners; and the
//! constructors and methods of their entities.
//!
//! Upstream: zenstruck/foundry tests/Fixture/DoctrineEvents/EntityForDoctrineEventsFactory.php tests/Fixture/DoctrineEvents/EntityWithOrmEntityListenerFactory.php tests/Fixture/DoctrineEvents/EntityWithAsEntityListenerFactory.php tests/Fixture/DoctrineEvents/EntityWithoutAsEntityListenerFactory.php tests/Fixture/DoctrineEvents/ChildEntityWithoutAsEntityListenerFactory.php tests/Fixture/DoctrineEvents/ParentEntityForDoctrineEventsFactory.php tests/Fixture/DoctrineEvents/ChildEntityForDoctrineEventsFactory.php tests/Fixture/DoctrineEvents/ListenedEntityFactory.php tests/Fixture/DoctrineEvents/EntityWithListenedRelationFactory.php tests/Fixture/DoctrineEvents/EntityWithDeepListenedRelationFactory.php tests/Fixture/DoctrineEvents/ParentOfListenedEntitiesFactory.php tests/Fixture/DoctrineEvents/OrmEntityListener.php tests/Fixture/DoctrineEvents/AsEntityListenerListener.php tests/Fixture/DoctrineEvents/ListenedEntityListener.php tests/Fixture/DoctrineEvents/EntityWithListenedRelationListener.php tests/Fixture/Entity/EntityForDoctrineEvents.php tests/Fixture/Entity/ParentEntityForDoctrineEvents.php tests/Fixture/Entity/ChildEntityForDoctrineEvents.php tests/Fixture/Entity/EntityWithOrmEntityListener.php tests/Fixture/Entity/EntityWithAsEntityListener.php tests/Fixture/Entity/ChildEntityWithCascadeToEntityListener.php tests/Fixture/Entity/ListenedEntity.php tests/Fixture/Entity/ParentOfListenedEntities.php tests/Fixture/Entity/EntityWithListenedRelation.php tests/Fixture/Entity/EntityWithDeepListenedRelation.php

#![expect(
    clippy::disallowed_types,
    reason = "factory services are shared by the container (Arc)"
)]

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_doctrine_orm::object::register_listener_method;
use php2rs_zenstruck_foundry::factory::{Attributes, Factory, FactoryDefinition, FactoryKind};
use php2rs_zenstruck_foundry::object::instantiator::Parameter;

use super::classes::{array_collection, constructor, set};
use super::edge_cases::{Wiring, collection_accessors, promote, promoting_constructor};
use super::{new, prop, s, text};

/// `Zenstruck\Foundry\Tests\Fixture\Entity\$class`.
macro_rules! entity_class {
    ($class:literal) => {
        concat!("Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\", $class)
    };
}

/// `EntityWithAsEntityListener::class`.
pub const ENTITY_WITH_AS_ENTITY_LISTENER: &str = entity_class!("EntityWithAsEntityListener");

/// `AsEntityListenerListener::class`.
pub const AS_ENTITY_LISTENER_LISTENER: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\AsEntityListenerListener";

/// `OrmEntityListener::class`.
pub const ORM_ENTITY_LISTENER: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\OrmEntityListener";
/// `ListenedEntityListener::class`.
pub const LISTENED_ENTITY_LISTENER: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\ListenedEntityListener";
/// `EntityWithListenedRelationListener::class`.
pub const ENTITY_WITH_LISTENED_RELATION_LISTENER: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\EntityWithListenedRelationListener";

/// The entity listeners, services of the test kernel without constructor.
pub const ENTITY_LISTENERS: [&str; 4] = [
    ORM_ENTITY_LISTENER,
    AS_ENTITY_LISTENER_LISTENER,
    LISTENED_ENTITY_LISTENER,
    ENTITY_WITH_LISTENED_RELATION_LISTENER,
];

/// `AsEntityListenerListener::$postPersistExecuted`.
pub static AS_ENTITY_LISTENER_POST_PERSIST_EXECUTED: AtomicBool = AtomicBool::new(false);
/// `ListenedEntityListener::$postPersistCount`.
pub static LISTENED_ENTITY_POST_PERSIST_COUNT: AtomicUsize = AtomicUsize::new(0);
/// `EntityWithListenedRelationListener::$postPersistCount`.
pub static LISTENED_RELATION_POST_PERSIST_COUNT: AtomicUsize = AtomicUsize::new(0);

/// Declares the constructors and methods of the entities and of their
/// listeners.
pub fn register() {
    register_entities();
    register_listeners();
}

fn register_entities() {
    for class in [
        entity_class!("EntityForDoctrineEvents"),
        entity_class!("EntityWithOrmEntityListener"),
        ENTITY_WITH_AS_ENTITY_LISTENER,
    ] {
        promoting_constructor(class, &["name"]);
    }

    for (class, relation) in [
        (entity_class!("ChildEntityForDoctrineEvents"), "parent"),
        (
            entity_class!("ChildEntityWithCascadeToEntityListener"),
            "parent",
        ),
        (entity_class!("ListenedEntity"), "parent"),
        (entity_class!("EntityWithListenedRelation"), "listened"),
        (entity_class!("EntityWithDeepListenedRelation"), "middle"),
    ] {
        // `__construct(public string $name, public ?Other $relation = null)`
        constructor(
            class,
            vec![
                Parameter::required("name"),
                Parameter::optional(relation, Value::Null),
            ],
            move |this, arguments| {
                promote(this, &["name", relation], arguments);
                Ok(())
            },
        );
    }

    for class in [
        entity_class!("ParentEntityForDoctrineEvents"),
        entity_class!("ParentOfListenedEntities"),
    ] {
        constructor(
            class,
            vec![Parameter::required("name")],
            |this, arguments| {
                promote(this, &["name"], arguments);
                set(this, "children", array_collection());
                Ok(())
            },
        );
        collection_accessors(
            class,
            "children",
            ["getChildren", "addChild", "removeChild"],
            Wiring::Adder("parent"),
        );
    }
}

/// `prePersist($entity)`: `$entity->name .= $suffix;`.
fn pre_persist(class: &str, suffix: &'static str) {
    register_listener_method(
        class,
        "prePersist",
        Arc::new(move |_, entity: &Object, _| {
            let name = format!("{}{suffix}", text(&prop(entity, "name")));
            set(entity, "name", s(&name));
            Ok(())
        }),
    );
}

/// `postPersist($entity)`: `++self::$postPersistCount;`.
fn post_persist(class: &str, count: &'static AtomicUsize) {
    register_listener_method(
        class,
        "postPersist",
        Arc::new(move |_, _, _| {
            count.fetch_add(1, Ordering::Relaxed);
            Ok(())
        }),
    );
}

fn register_listeners() {
    pre_persist(ORM_ENTITY_LISTENER, " (from ORM entity listener)");

    pre_persist(AS_ENTITY_LISTENER_LISTENER, " (from AsEntityListener)");
    for method in ["postPersist", "postPersist2"] {
        register_listener_method(
            AS_ENTITY_LISTENER_LISTENER,
            method,
            Arc::new(|_, _, _| {
                AS_ENTITY_LISTENER_POST_PERSIST_EXECUTED.store(true, Ordering::Relaxed);
                Ok(())
            }),
        );
    }

    pre_persist(LISTENED_ENTITY_LISTENER, " (from listener)");
    post_persist(
        LISTENED_ENTITY_LISTENER,
        &LISTENED_ENTITY_POST_PERSIST_COUNT,
    );

    post_persist(
        ENTITY_WITH_LISTENED_RELATION_LISTENER,
        &LISTENED_RELATION_POST_PERSIST_COUNT,
    );
}

/// A `PersistentObjectFactory` of the fixtures: its class, its entity's,
/// `defaults()` (`name`, and a relationship to the factory `$relation`
/// makes) and `initialize()` (`withoutDoctrineEvents(...)` when set).
macro_rules! doctrine_events_factory {
    (
        $(#[$doc:meta])*
        $name:ident, $entity:literal
        $(, $field:literal => $relation:ty)?
        $(; without $listener:expr)?
    ) => {
        $(#[$doc])*
        #[derive(Debug, Default)]
        pub struct $name;

        impl FactoryDefinition for $name {
            fn factory_class(&self) -> &'static str {
                concat!(
                    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\",
                    stringify!($name)
                )
            }

            fn kind(&self) -> FactoryKind {
                FactoryKind::PersistentObject
            }

            fn class(&self) -> &'static str {
                entity_class!($entity)
            }

            fn defaults(&self) -> Result<Attributes, Thrown> {
                let mut defaults = PhpArray::new();
                defaults.insert("name", Value::from(Factory::faker()?.word()));
                $(defaults.insert($field, new::<$relation>().value());)?
                Ok(Attributes::Array(defaults))
            }

            $(
                fn initialize(&self, factory: Factory) -> Result<Factory, Thrown> {
                    Ok(factory.without_doctrine_events(&[$listener]))
                }
            )?
        }
    };
}

doctrine_events_factory!(
    /// `EntityForDoctrineEventsFactory`.
    EntityForDoctrineEventsFactory,
    "EntityForDoctrineEvents"
);
doctrine_events_factory!(
    /// `EntityWithOrmEntityListenerFactory`.
    EntityWithOrmEntityListenerFactory,
    "EntityWithOrmEntityListener"
);
doctrine_events_factory!(
    /// `EntityWithAsEntityListenerFactory`.
    EntityWithAsEntityListenerFactory,
    "EntityWithAsEntityListener"
);
doctrine_events_factory!(
    /// `EntityWithoutAsEntityListenerFactory`.
    EntityWithoutAsEntityListenerFactory, "EntityWithAsEntityListener";
    without AS_ENTITY_LISTENER_LISTENER
);
doctrine_events_factory!(
    /// `ChildEntityWithoutAsEntityListenerFactory`.
    ChildEntityWithoutAsEntityListenerFactory, "ChildEntityWithCascadeToEntityListener",
    "parent" => EntityWithoutAsEntityListenerFactory;
    without AS_ENTITY_LISTENER_LISTENER
);
doctrine_events_factory!(
    /// `ParentEntityForDoctrineEventsFactory`.
    ParentEntityForDoctrineEventsFactory,
    "ParentEntityForDoctrineEvents"
);
doctrine_events_factory!(
    /// `ChildEntityForDoctrineEventsFactory`.
    ChildEntityForDoctrineEventsFactory, "ChildEntityForDoctrineEvents",
    "parent" => ParentEntityForDoctrineEventsFactory
);
doctrine_events_factory!(
    /// `ListenedEntityFactory`.
    ListenedEntityFactory,
    "ListenedEntity"
);
doctrine_events_factory!(
    /// `EntityWithListenedRelationFactory`.
    EntityWithListenedRelationFactory, "EntityWithListenedRelation",
    "listened" => ListenedEntityFactory
);
doctrine_events_factory!(
    /// `EntityWithDeepListenedRelationFactory`.
    EntityWithDeepListenedRelationFactory, "EntityWithDeepListenedRelation",
    "middle" => EntityWithListenedRelationFactory
);
doctrine_events_factory!(
    /// `ParentOfListenedEntitiesFactory`.
    ParentOfListenedEntitiesFactory,
    "ParentOfListenedEntities"
);

/// The factories that are services of the test kernel, each with its
/// constructor (`new $class()`).
#[must_use]
pub fn services() -> Vec<Arc<dyn FactoryDefinition>> {
    vec![
        Arc::new(EntityForDoctrineEventsFactory),
        Arc::new(EntityWithOrmEntityListenerFactory),
        Arc::new(EntityWithAsEntityListenerFactory),
        Arc::new(EntityWithoutAsEntityListenerFactory),
        Arc::new(ChildEntityWithoutAsEntityListenerFactory),
        Arc::new(ParentEntityForDoctrineEventsFactory),
        Arc::new(ChildEntityForDoctrineEventsFactory),
        Arc::new(ListenedEntityFactory),
        Arc::new(EntityWithListenedRelationFactory),
        Arc::new(EntityWithDeepListenedRelationFactory),
        Arc::new(ParentOfListenedEntitiesFactory),
    ]
}

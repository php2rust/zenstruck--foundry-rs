//! The factories of `tests/Fixture/DoctrineEvents/`: services of the test
//! kernel, each a [`FactoryDefinition`] of `name` (a word) and the
//! relationship its entity needs.
//!
//! Upstream: zenstruck/foundry tests/Fixture/DoctrineEvents/EntityForDoctrineEventsFactory.php tests/Fixture/DoctrineEvents/EntityWithOrmEntityListenerFactory.php tests/Fixture/DoctrineEvents/EntityWithAsEntityListenerFactory.php tests/Fixture/DoctrineEvents/EntityWithoutAsEntityListenerFactory.php tests/Fixture/DoctrineEvents/ChildEntityWithoutAsEntityListenerFactory.php tests/Fixture/DoctrineEvents/ParentEntityForDoctrineEventsFactory.php tests/Fixture/DoctrineEvents/ChildEntityForDoctrineEventsFactory.php tests/Fixture/DoctrineEvents/ListenedEntityFactory.php tests/Fixture/DoctrineEvents/EntityWithListenedRelationFactory.php tests/Fixture/DoctrineEvents/EntityWithDeepListenedRelationFactory.php tests/Fixture/DoctrineEvents/ParentOfListenedEntitiesFactory.php

#![expect(
    clippy::disallowed_types,
    reason = "factory services are shared by the container (Arc)"
)]

use std::sync::Arc;

use foundry::factory::{Attributes, Factory, FactoryDefinition, FactoryKind};
use php_value::{PhpArray, Thrown, Value};

use super::new;

/// `AsEntityListenerListener::class`.
pub const AS_ENTITY_LISTENER_LISTENER: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\AsEntityListenerListener";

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
                concat!("Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\", $entity)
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

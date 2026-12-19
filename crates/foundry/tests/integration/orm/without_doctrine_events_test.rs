//! Upstream: zenstruck/foundry tests/Integration/ORM/WithoutDoctrineEventsTest.php

#![expect(
    clippy::disallowed_types,
    reason = "hooks are shared by a factory's clones (Arc)"
)]

use std::sync::Arc;
use std::sync::atomic::Ordering;

use foundry::factory::{Attributes, Factory};
use foundry::persistence::functions::flush_after;
use foundry::phpunit::Attribute;
use php_value::{Object, PhpArray, php_array};
use php2rust_doctrine_orm::collection_object as collection;
use php2rust_doctrine_orm::run_now::run_now;

use super::edge_case::{create, entity_manager, many};
use crate::fixture::doctrine_events::{
    AS_ENTITY_LISTENER_LISTENER, AS_ENTITY_LISTENER_POST_PERSIST_EXECUTED,
    ChildEntityForDoctrineEventsFactory, ChildEntityWithoutAsEntityListenerFactory,
    ENTITY_WITH_AS_ENTITY_LISTENER, ENTITY_WITH_LISTENED_RELATION_LISTENER,
    EntityForDoctrineEventsFactory, EntityWithAsEntityListenerFactory,
    EntityWithDeepListenedRelationFactory, EntityWithListenedRelationFactory,
    EntityWithOrmEntityListenerFactory, EntityWithoutAsEntityListenerFactory,
    LISTENED_ENTITY_LISTENER, LISTENED_ENTITY_POST_PERSIST_COUNT,
    LISTENED_RELATION_POST_PERSIST_COUNT, ListenedEntityFactory, ORM_ENTITY_LISTENER,
    ParentEntityForDoctrineEventsFactory, ParentOfListenedEntitiesFactory,
};
use crate::fixture::{assert_throws, call, create_one, new, object, objects, prop, text};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, TestClass, Traits};
use crate::kernel::services::DOCTRINE_EVENTS_SUBSCRIBER;

/// `WithoutDoctrineEventsTest` (`use Factories, RequiresORM, ResetDatabase;`).
fn test() -> KernelTest {
    KernelTest::new(
        "Zenstruck\\Foundry\\Tests\\Integration\\ORM\\WithoutDoctrineEventsTest",
        Traits::FactoriesAndResetDatabase,
    )
}

/// `$object->name`.
fn name(object: &Object) -> String {
    text(&prop(object, "name"))
}

/// `$factory->create(['name' => $name])`.
fn create_named(factory: &Factory, name: &str) -> Object {
    create(factory, php_array!["name" => name])
}

/// The children of a parent (`getChildren()`).
fn children(parent: &Object) -> Vec<Object> {
    objects(&ok(run_now(collection::get_values(&call(
        parent,
        "getChildren",
        &[],
    )))))
}

/// `ListenedEntityListener::$postPersistCount`.
fn listened_entity_count() -> usize {
    LISTENED_ENTITY_POST_PERSIST_COUNT.load(Ordering::Relaxed)
}

/// `EntityWithListenedRelationListener::$postPersistCount`.
fn listened_relation_count() -> usize {
    LISTENED_RELATION_POST_PERSIST_COUNT.load(Ordering::Relaxed)
}

/// `...::$postPersistCount = 0;` of both listeners.
fn reset_counts() {
    LISTENED_ENTITY_POST_PERSIST_COUNT.store(0, Ordering::Relaxed);
    LISTENED_RELATION_POST_PERSIST_COUNT.store(0, Ordering::Relaxed);
}

/// `ListenedEntityFactory::new()->withoutDoctrineEvents(ListenedEntityListener::class)`.
fn listened_entity_factory_without_listener() -> Factory {
    new::<ListenedEntityFactory>().without_doctrine_events(&[LISTENED_ENTITY_LISTENER])
}

#[test]
fn doctrine_events_are_called_by_default() {
    let _test = test();

    let entity = create_named(&new::<EntityForDoctrineEventsFactory>(), "test");

    assert_eq!("test (from Doctrine event)", name(&entity));
}

#[test]
fn it_can_disable_all_doctrine_events() {
    let _test = test();

    let entity = create_named(
        &new::<EntityForDoctrineEventsFactory>().without_doctrine_events(&[]),
        "test",
    );

    assert_eq!("test", name(&entity));
}

#[test]
fn it_can_disable_specific_doctrine_event_listener() {
    let _test = test();

    let entity = create_named(
        &new::<EntityForDoctrineEventsFactory>()
            .without_doctrine_events(&[DOCTRINE_EVENTS_SUBSCRIBER]),
        "test",
    );

    assert_eq!("test", name(&entity));
}

#[test]
fn doctrine_events_are_restored_after_creation() {
    let _test = test();

    create_named(
        &new::<EntityForDoctrineEventsFactory>().without_doctrine_events(&[]),
        "first",
    );

    // Events must be restored for subsequent factories
    let entity = create_named(&new::<EntityForDoctrineEventsFactory>(), "second");

    assert_eq!("second (from Doctrine event)", name(&entity));
}

#[test]
fn it_throws_when_used_inside_flush_after() {
    let _test = test();

    assert_throws(
        flush_after(|| {
            new::<EntityForDoctrineEventsFactory>()
                .without_doctrine_events(&[])
                .create(Attributes::Array(php_array!["name" => "test"]))
        }),
        "LogicException",
        "withoutDoctrineEvents() cannot be used inside flush_after().",
    );
}

#[test]
fn orm_entity_listener_is_called_by_default() {
    let _test = test();

    let entity = create_named(&new::<EntityWithOrmEntityListenerFactory>(), "test");

    assert_eq!("test (from ORM entity listener)", name(&entity));
}

#[test]
fn it_can_disable_all_orm_entity_listeners() {
    let _test = test();

    let entity = create_named(
        &new::<EntityWithOrmEntityListenerFactory>().without_doctrine_events(&[]),
        "test",
    );

    assert_eq!("test", name(&entity));
}

#[test]
fn it_can_disable_specific_orm_entity_listener() {
    let _test = test();

    let entity = create_named(
        &new::<EntityWithOrmEntityListenerFactory>()
            .without_doctrine_events(&[ORM_ENTITY_LISTENER]),
        "test",
    );

    assert_eq!("test", name(&entity));
}

#[test]
fn orm_entity_listener_is_restored_after_creation() {
    let _test = test();

    create_named(
        &new::<EntityWithOrmEntityListenerFactory>().without_doctrine_events(&[]),
        "first",
    );

    let entity = create_named(&new::<EntityWithOrmEntityListenerFactory>(), "second");

    assert_eq!("second (from ORM entity listener)", name(&entity));
}

#[test]
fn as_entity_listener_is_called_by_default() {
    let _test = test();

    let entity = create_named(&new::<EntityWithAsEntityListenerFactory>(), "test");

    assert_eq!("test (from AsEntityListener)", name(&entity));
}

#[test]
fn it_can_disable_all_as_entity_listeners() {
    let _test = test();

    let entity = create_named(
        &new::<EntityWithAsEntityListenerFactory>().without_doctrine_events(&[]),
        "test",
    );

    assert_eq!("test", name(&entity));
}

#[test]
fn it_can_disable_specific_as_entity_listener() {
    let _test = test();

    let entity = create_named(
        &new::<EntityWithAsEntityListenerFactory>()
            .without_doctrine_events(&[AS_ENTITY_LISTENER_LISTENER]),
        "test",
    );

    assert_eq!("test", name(&entity));
}

#[test]
fn as_entity_listener_is_restored_after_creation() {
    let _test = test();

    create_named(
        &new::<EntityWithAsEntityListenerFactory>().without_doctrine_events(&[]),
        "first",
    );

    let entity = create_named(&new::<EntityWithAsEntityListenerFactory>(), "second");

    assert_eq!("second (from AsEntityListener)", name(&entity));
}

#[test]
fn without_doctrine_events_disables_orm_entity_listener_on_cascade_persisted_related_entity() {
    let _test = test();
    AS_ENTITY_LISTENER_POST_PERSIST_EXECUTED.store(false, Ordering::Relaxed);

    let child = create_named(&new::<ChildEntityWithoutAsEntityListenerFactory>(), "child");

    let parent = object(&prop(&child, "parent"));
    assert!(!name(&parent).contains("(from AsEntityListener)"));
    assert!(!AS_ENTITY_LISTENER_POST_PERSIST_EXECUTED.load(Ordering::Relaxed));
}

#[test]
fn same_factory_instance_can_create_twice_with_events_disabled() {
    let _test = test();
    AS_ENTITY_LISTENER_POST_PERSIST_EXECUTED.store(false, Ordering::Relaxed);
    let factory = new::<EntityWithoutAsEntityListenerFactory>();

    let first = create_named(&factory, "first");
    let second = create_named(&factory, "second");

    assert_eq!("first", name(&first));
    assert_eq!("second", name(&second));
    assert!(!AS_ENTITY_LISTENER_POST_PERSIST_EXECUTED.load(Ordering::Relaxed));

    let third = create_named(&new::<EntityWithAsEntityListenerFactory>(), "third");

    assert_eq!("third (from AsEntityListener)", name(&third));
    assert!(AS_ENTITY_LISTENER_POST_PERSIST_EXECUTED.load(Ordering::Relaxed));
}

#[test]
fn it_keeps_as_entity_listeners_of_classes_whose_metadata_loads_during_the_window() {
    let _test = test();
    let em = entity_manager();

    // ensure the metadata of EntityWithAsEntityListener is built for the very first time inside the window
    if let Some(cache) = em.get_configuration().get_metadata_cache() {
        cache.clear("");
    }

    create_named(
        &new::<EntityForDoctrineEventsFactory>()
            .without_doctrine_events(&[])
            // triggers the loadClassMetadata event for this class inside the window
            .after_instantiate(
                Arc::new(move |_, _, _| {
                    em.get_class_metadata(ENTITY_WITH_AS_ENTITY_LISTENER)
                        .map(drop)
                }),
                0,
            ),
        "test",
    );

    // outside the window, the #[AsEntityListener] must still be registered
    let entity = create_named(&new::<EntityWithAsEntityListenerFactory>(), "second");

    assert_eq!("second (from AsEntityListener)", name(&entity));
}

#[test]
fn events_are_called_by_default_on_child_and_parent() {
    let _test = test();

    let child = create_named(&new::<ChildEntityForDoctrineEventsFactory>(), "child");

    assert_eq!("child (from Doctrine event)", name(&child));
    let parent = object(&prop(&child, "parent"));
    assert!(name(&parent).ends_with("(from Doctrine event)"));
}

#[test]
fn without_doctrine_events_propagates_from_child_to_parent() {
    let _test = test();

    let child = create_named(
        &new::<ChildEntityForDoctrineEventsFactory>().without_doctrine_events(&[]),
        "child",
    );

    assert_eq!("child", name(&child));
    let parent = object(&prop(&child, "parent"));
    assert!(!name(&parent).contains("(from Doctrine event)"));
}

/// `['name' => 'parent', 'children' => ChildEntityForDoctrineEventsFactory::new()->many(2)]`.
fn parent_with_children() -> PhpArray {
    php_array![
        "name" => "parent",
        "children" => many(&new::<ChildEntityForDoctrineEventsFactory>(), 2),
    ]
}

#[test]
fn events_are_called_by_default_on_parent_and_children() {
    let _test = test();

    let parent = create(
        &new::<ParentEntityForDoctrineEventsFactory>(),
        parent_with_children(),
    );

    assert_eq!("parent (from Doctrine event)", name(&parent));
    let children = children(&parent);
    assert_eq!(2, children.len());
    for child in &children {
        assert!(name(child).ends_with("(from Doctrine event)"));
    }
}

#[test]
fn without_doctrine_events_propagates_from_parent_to_children() {
    let _test = test();

    let parent = create(
        &new::<ParentEntityForDoctrineEventsFactory>().without_doctrine_events(&[]),
        parent_with_children(),
    );

    assert_eq!("parent", name(&parent));
    for child in &children(&parent) {
        assert!(!name(child).contains("(from Doctrine event)"));
    }
}

/// The listened entity of `$entity->listened`: the listener did not
/// change its name.
#[track_caller]
fn assert_listened_not_called(entity: &Object) {
    let listened = object(&prop(entity, "listened"));
    assert!(!name(&listened).contains("(from listener)"));
}

/// `['name' => 'root', 'listened' => ...]`, the listened entity's
/// factory disabling its listener.
fn root_with_listened() -> PhpArray {
    php_array![
        "name" => "root",
        "listened" => listened_entity_factory_without_listener().value(),
    ]
}

/// `ListenedEntityFactory::createOne()` calls the listener once.
#[track_caller]
fn assert_listener_restored() {
    create_one::<ListenedEntityFactory>(Attributes::default());

    assert_eq!(1, listened_entity_count());
}

#[test]
fn without_doctrine_events_disables_post_persist_listener_on_nested_entity() {
    let _test = test();
    reset_counts();

    let entity = create(
        &new::<EntityWithListenedRelationFactory>()
            .without_doctrine_events(&[LISTENED_ENTITY_LISTENER]),
        root_with_listened(),
    );

    assert_listened_not_called(&entity);
    assert_eq!(0, listened_entity_count());

    assert_listener_restored();
}

#[test]
fn without_doctrine_events_on_nested_factory_only_covers_the_root_flush() {
    let _test = test();
    reset_counts();

    let entity = create(
        &new::<EntityWithListenedRelationFactory>(),
        root_with_listened(),
    );

    assert_listened_not_called(&entity);
    assert_eq!(0, listened_entity_count());
    // listeners not targeted by the nested factory must still fire
    assert_eq!(1, listened_relation_count());

    assert_listener_restored();
}

#[test]
fn without_doctrine_events_merges_parent_and_nested_disabled_listeners() {
    let _test = test();
    reset_counts();

    let entity = create(
        &new::<EntityWithListenedRelationFactory>()
            .without_doctrine_events(&[ENTITY_WITH_LISTENED_RELATION_LISTENER]),
        root_with_listened(),
    );

    assert_listened_not_called(&entity);
    assert_eq!(0, listened_entity_count());
    assert_eq!(0, listened_relation_count());

    create_one::<EntityWithListenedRelationFactory>(Attributes::default());

    assert_eq!(1, listened_entity_count());
    assert_eq!(1, listened_relation_count());
}

#[test]
fn without_doctrine_events_propagates_through_multiple_nesting_levels() {
    let _test = test();
    reset_counts();

    let root = create_named(
        &new::<EntityWithDeepListenedRelationFactory>()
            .without_doctrine_events(&[LISTENED_ENTITY_LISTENER]),
        "root",
    );

    assert_listened_not_called(&object(&prop(&root, "middle")));
    assert_eq!(0, listened_entity_count());

    assert_listener_restored();
}

#[test]
fn without_doctrine_events_covers_the_collective_flush_of_many() {
    let _test = test();
    reset_counts();

    ok(ok(listened_entity_factory_without_listener().many(2)).create(Attributes::default()));

    assert_eq!(0, listened_entity_count());

    assert_listener_restored();
}

#[test]
fn without_doctrine_events_on_nested_collection_factory_covers_the_root_flush() {
    let _test = test();
    reset_counts();

    let parent = create(
        &new::<ParentOfListenedEntitiesFactory>(),
        php_array![
            "name" => "parent",
            "children" => many(&listened_entity_factory_without_listener(), 2),
        ],
    );

    let children = children(&parent);
    assert_eq!(2, children.len());
    for child in &children {
        assert!(!name(child).contains("(from listener)"));
    }

    assert_eq!(0, listened_entity_count());

    assert_listener_restored();
}

#[test]
fn deferred_factory_from_data_provider_does_not_leak_disabled_listeners() {
    let (_test, data) = KernelTest::with_data(
        // the class `use Factories, ResetDatabase;`: with the extension the
        // traits do nothing, and phpunit.xml.dist enables the auto-reset
        &TestClass::with_extension(
            "Zenstruck\\Foundry\\Tests\\Integration\\ORM\\WithoutDoctrineEventsTest",
            vec![Attribute::ResetDatabase],
        ),
        "deferred_factory_from_data_provider_does_not_leak_disabled_listeners",
        &[],
        0,
        || {
            let factory = listened_entity_factory_without_listener();
            vec![vec![ok(factory.create(Attributes::default()))]]
        },
    );
    let entity = object(&data[0]);
    assert!(!name(&entity).contains("(from listener)"));

    reset_counts();

    create_one::<ListenedEntityFactory>(PhpArray::new());

    assert_eq!(1, listened_entity_count());
}

//! Upstream: zenstruck/foundry tests/Integration/Mongo/WithoutDoctrineEventsTest.php

use std::sync::atomic::Ordering;

use php2rs_compatibility_tools::value::{Object, php_array};
use php2rs_zenstruck_foundry::factory::{Attributes, Factory};
use php2rs_zenstruck_foundry::persistence::functions::flush_after;

use crate::fixture::documents::{
    DocumentForDoctrineEventsFactory, DocumentWithListenedRelationFactory,
    MONGO_DOCTRINE_EVENTS_LISTENER, POST_PERSIST_COUNT,
};
use crate::fixture::{assert_throws, create_one, new, object, prop, text};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// `WithoutDoctrineEventsTest` (`use Factories, RequiresMongo, ResetDatabase;`).
fn test() -> KernelTest {
    KernelTest::new(
        "Zenstruck\\Foundry\\Tests\\Integration\\Mongo\\WithoutDoctrineEventsTest",
        Traits::FactoriesAndResetDatabase,
    )
}

/// `DocumentForDoctrineEventsFactory::new()->withoutDoctrineEvents(...$listeners)`.
fn without_events(listeners: &[&str]) -> Factory {
    new::<DocumentForDoctrineEventsFactory>().without_doctrine_events(listeners)
}

/// `$factory->create(['name' => $name])`.
fn create(factory: &Factory, name: &str) -> Object {
    ok(factory.create_object(Attributes::Array(php_array!["name" => name])))
}

/// `$document->name`.
fn name(document: &Object) -> String {
    text(&prop(document, "name"))
}

/// `MongoDoctrineEventsListener::$postPersistCount`.
fn post_persist_count() -> usize {
    POST_PERSIST_COUNT.load(Ordering::Relaxed)
}

#[test]
fn mongo_events_are_called_by_default() {
    let _test = test();

    let document = create_one::<DocumentForDoctrineEventsFactory>(php_array!["name" => "test"]);

    assert_eq!("test (from Mongo event)", name(&document));
}

#[test]
fn it_can_disable_all_mongo_events() {
    let _test = test();

    assert_eq!("test", name(&create(&without_events(&[]), "test")));
}

#[test]
fn it_can_disable_specific_mongo_event_listener() {
    let _test = test();

    let document = create(&without_events(&[MONGO_DOCTRINE_EVENTS_LISTENER]), "test");

    assert_eq!("test", name(&document));
}

#[test]
fn mongo_events_are_restored_after_creation() {
    let _test = test();

    create(&without_events(&[]), "first");

    let document = create_one::<DocumentForDoctrineEventsFactory>(php_array!["name" => "second"]);

    assert_eq!("second (from Mongo event)", name(&document));
}

#[test]
fn without_doctrine_events_on_nested_factory_only_covers_the_root_flush() {
    let _test = test();
    POST_PERSIST_COUNT.store(0, Ordering::Relaxed);

    let document = create_one::<DocumentWithListenedRelationFactory>(php_array![
        "name" => "root",
        "listened" => without_events(&[MONGO_DOCTRINE_EVENTS_LISTENER]).value(),
    ]);

    let listened = object(&prop(&document, "listened"));
    assert!(!name(&listened).contains("(from Mongo event)"));
    assert_eq!(0, post_persist_count());

    create_one::<DocumentForDoctrineEventsFactory>(php_array!["name" => "after"]);

    assert_eq!(1, post_persist_count());
}

#[test]
fn it_throws_when_used_inside_flush_after() {
    let _test = test();

    assert_throws(
        flush_after(|| without_events(&[]).create(Attributes::Array(php_array!["name" => "test"]))),
        "LogicException",
        "withoutDoctrineEvents() cannot be used inside flush_after().",
    );
}

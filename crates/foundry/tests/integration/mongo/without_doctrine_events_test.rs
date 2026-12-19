//! Upstream: zenstruck/foundry tests/Integration/Mongo/WithoutDoctrineEventsTest.php

use std::sync::atomic::Ordering;

use foundry::factory::{Attributes, Factory};
use foundry::persistence::functions::flush_after;
use php_value::{Object, PhpArray, php_array};

use crate::fixture::documents::{
    DocumentForDoctrineEventsFactory, DocumentWithListenedRelationFactory,
    MONGO_DOCTRINE_EVENTS_LISTENER, POST_PERSIST_COUNT,
};
use crate::fixture::{assert_throws, create_one, new, object, prop, text};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, TestClass, Traits};
use crate::requires_mongo;

/// `WithoutDoctrineEventsTest` (`use Factories, RequiresMongo,
/// ResetDatabase;`).
fn test() -> KernelTest {
    KernelTest::start(&TestClass::with_mongo(
        "Zenstruck\\Foundry\\Tests\\Integration\\Mongo\\WithoutDoctrineEventsTest",
        Traits::FactoriesAndResetDatabase,
    ))
}

/// `['name' => $name]`.
fn named(name: &str) -> PhpArray {
    php_array!["name" => name]
}

/// `$factory->create(['name' => $name])`.
fn create_named(factory: &Factory, name: &str) -> Object {
    ok(factory.create_object(Attributes::Array(named(name))))
}

/// `$document->name`.
fn name(document: &Object) -> String {
    text(&prop(document, "name"))
}

#[test]
fn mongo_events_are_called_by_default() {
    requires_mongo!();
    let _test = test();

    let document = create_one::<DocumentForDoctrineEventsFactory>(named("test"));

    assert_eq!("test (from Mongo event)", name(&document));
}

#[test]
fn it_can_disable_all_mongo_events() {
    requires_mongo!();
    let _test = test();

    let factory = new::<DocumentForDoctrineEventsFactory>().without_doctrine_events(&[]);

    assert_eq!("test", name(&create_named(&factory, "test")));
}

#[test]
fn it_can_disable_specific_mongo_event_listener() {
    requires_mongo!();
    let _test = test();

    let factory = new::<DocumentForDoctrineEventsFactory>()
        .without_doctrine_events(&[MONGO_DOCTRINE_EVENTS_LISTENER]);

    assert_eq!("test", name(&create_named(&factory, "test")));
}

#[test]
fn mongo_events_are_restored_after_creation() {
    requires_mongo!();
    let _test = test();

    create_named(
        &new::<DocumentForDoctrineEventsFactory>().without_doctrine_events(&[]),
        "first",
    );

    let document = create_one::<DocumentForDoctrineEventsFactory>(named("second"));

    assert_eq!("second (from Mongo event)", name(&document));
}

#[test]
fn without_doctrine_events_on_nested_factory_only_covers_the_root_flush() {
    requires_mongo!();
    let _test = test();
    POST_PERSIST_COUNT.store(0, Ordering::SeqCst);

    let listened = new::<DocumentForDoctrineEventsFactory>()
        .without_doctrine_events(&[MONGO_DOCTRINE_EVENTS_LISTENER]);
    let document = create_one::<DocumentWithListenedRelationFactory>(php_array![
        "name" => "root",
        "listened" => listened.value(),
    ]);

    // `assertNotNull($document->listened)`
    let listened = object(&prop(&document, "listened"));
    assert!(!name(&listened).contains("(from Mongo event)"));
    assert_eq!(0, POST_PERSIST_COUNT.load(Ordering::SeqCst));

    create_one::<DocumentForDoctrineEventsFactory>(named("after"));

    assert_eq!(1, POST_PERSIST_COUNT.load(Ordering::SeqCst));
}

#[test]
fn it_throws_when_used_inside_flush_after() {
    requires_mongo!();
    let _test = test();

    assert_throws(
        flush_after(|| {
            new::<DocumentForDoctrineEventsFactory>()
                .without_doctrine_events(&[])
                .create_object(Attributes::Array(named("test")))
        }),
        "LogicException",
        "withoutDoctrineEvents() cannot be used inside flush_after().",
    );
}

//! Upstream: zenstruck/foundry tests/Integration/ObjectFactoryTest.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by its factories (Arc)"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, Value, php_array};
use php2rs_zenstruck_foundry::factory::{Attributes, Factory};

use crate::fixture::factories::{Object1Factory, Object2Factory};
use crate::fixture::{call, object, object as object_of, prop, text};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// `ObjectFactoryTest` (`use Factories;`).
fn test() -> KernelTest {
    KernelTest::new(
        "Zenstruck\\Foundry\\Tests\\Integration\\ObjectFactoryTest",
        Traits::Factories,
    )
}

/// `$object->getProp{n}()`.
fn get(object: &Object, n: u8) -> Value {
    call(object, &format!("getProp{n}"), &[])
}

#[test]
fn can_create_service_factory() {
    let _test = test();

    let object = object(&ok(Factory::create_one(
        Arc::new(Object1Factory::default()),
        Attributes::default(),
    )));

    assert_eq!("router-constructor", text(&get(&object, 1)));
    assert_eq!("default-constructor", text(&get(&object, 2)));
    assert!(get(&object, 3).is_null());
}

#[test]
fn can_create_non_service_factories() {
    let _test = test();

    let object = object(&ok(Factory::create_one(
        Arc::new(Object2Factory),
        Attributes::default(),
    )));

    assert_eq!(
        "router-constructor",
        text(&get(&object_of(&prop(&object, "object")), 1))
    );
}

#[test]
fn can_create_different_objects_based_on_same_factory() {
    let _test = test();

    let factory = ok(Factory::new(
        Arc::new(Object1Factory::default()),
        Attributes::Array(php_array!["prop1" => "first object"]),
    ));
    let object1 = ok(factory.create_object(Attributes::default()));
    assert_eq!("first object-constructor", text(&get(&object1, 1)));

    let object2 =
        ok(factory.create_object(Attributes::Array(php_array!["prop1" => "second object"])));
    assert_eq!("second object-constructor", text(&get(&object2, 1)));

    let object3 = ok(factory
        .with(Attributes::Array(php_array!["prop1" => "third object"]))
        .create_object(Attributes::default()));
    assert_eq!("third object-constructor", text(&get(&object3, 1)));
}

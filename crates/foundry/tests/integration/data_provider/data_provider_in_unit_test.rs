//! Upstream: zenstruck/foundry tests/Integration/DataProvider/DataProviderInUnitTest.php

use php2rs_compatibility_tools::value::{Object, PhpArray, Value, php_array};
use php2rs_doctrine_orm::object::construct;
use php2rs_zenstruck_foundry::functions::faker;
use php2rs_zenstruck_foundry::phpunit::{
    DataProviderTestCase, data_provider, trigger_data_provider_persistence,
};

use crate::fixture::classes::{GENERIC_ENTITY, OBJECT1, OBJECT2};
use crate::fixture::factories::{GenericEntityFactory, Object1Factory, Object2Factory};
use crate::fixture::{Booted, call, create_one, factories, register, s, text};
use crate::integration::persistence::generic_factory_test_case::ok;

/// What the data provider of the test `method` gives.
fn provide<T>(method: &str, provider: impl FnOnce() -> T) -> T {
    register();
    ok(data_provider(
        &format!(
            "Zenstruck\\Foundry\\Tests\\Integration\\DataProvider\\DataProviderInUnitTest::{method}"
        ),
        &DataProviderTestCase::Unit,
        false,
        || Ok(provider()),
    ))
}

/// The test with the argument `$providedData`.
fn test(provided_data: &Object) -> Booted {
    let booted = factories();
    ok(trigger_data_provider_persistence(&Value::Object(
        provided_data.clone(),
    )));
    booted
}

/// `new $class(...$arguments)`.
fn object(class: &str, arguments: &[Value]) -> Object {
    ok(construct(class, arguments))
}

/// `self::assertEquals($expected, $actual)` of two objects.
#[track_caller]
fn assert_equals(expected: &Object, actual: &Object) {
    assert_eq!(expected.class(), actual.class());
    let (expected, actual) = (
        expected.magic_serialize().expect("properties"),
        actual.magic_serialize().expect("properties"),
    );
    assert_eq!(expected.len(), actual.len());
    for (key, value) in expected.iter() {
        match (value, actual.get(key)) {
            (Value::Object(expected), Some(Value::Object(actual))) => {
                assert_equals(expected, actual);
            }
            (expected, actual) => assert_eq!(Some(expected), actual, "{key:?}"),
        }
    }
}

#[test]
fn assert_it_can_create_object_with_object_factory_in_data_provider() {
    let method = "assert_it_can_create_object_with_object_factory_in_data_provider";

    // object factory
    let object1 = || Value::Object(object(OBJECT1, &[s("prop1")]));
    let provided_data = provide(method, || {
        create_one::<Object2Factory>(php_array!["object" => object1()])
    });
    {
        let _foundry = test(&provided_data);
        assert_equals(&object(OBJECT2, &[object1()]), &provided_data);
    }

    // service factory can be used if dependency is optional
    let provided_data = provide(method, || create_one::<Object1Factory>(PhpArray::new()));
    let _foundry = test(&provided_data);
    assert_equals(&object(OBJECT1, &[s("value1")]), &provided_data);
}

#[test]
fn assert_it_can_create_object_with_persistent_factory_in_data_provider() {
    let provided_data = provide(
        "assert_it_can_create_object_with_persistent_factory_in_data_provider",
        || create_one::<GenericEntityFactory>(PhpArray::new()),
    );

    let _foundry = test(&provided_data);
    assert_equals(&object(GENERIC_ENTITY, &[s("default1")]), &provided_data);
}

#[test]
fn assert_it_can_use_getter_on_object_created_in_data_provider() {
    let provided_data = provide(
        "assert_it_can_use_getter_on_object_created_in_data_provider",
        || {
            [
                create_one::<Object1Factory>(PhpArray::new()),
                create_one::<GenericEntityFactory>(PhpArray::new()),
            ]
            .map(|object| text(&call(&object, "getProp1", &[])))
        },
    );

    assert_eq!(["value1-constructor", "default1"], provided_data);
}

#[test]
fn assert_it_can_create_use_faker_in_data_provider() {
    let provided_data = provide("assert_it_can_create_use_faker_in_data_provider", || {
        let sentence = || ok(faker()).sentence(6, true);
        let (object_prop1, entity_prop1) = (sentence(), sentence());
        [
            (
                create_one::<Object1Factory>(php_array!["prop1" => object_prop1.as_str()]),
                format!("{object_prop1}-constructor"),
            ),
            (
                create_one::<GenericEntityFactory>(php_array!["prop1" => entity_prop1.as_str()]),
                entity_prop1,
            ),
        ]
    });

    for (provided_data, expected) in provided_data {
        let _foundry = test(&provided_data);
        assert_eq!(expected, text(&call(&provided_data, "getProp1", &[])));
    }
}

//! Upstream: zenstruck/foundry tests/Integration/DataProvider/DataProviderInUnitTest.php

use foundry::functions::faker;
use foundry::persistence::proxy_generator;
use php_value::compare::loose_equals;
use php_value::{PhpArray, Value, php_array};
use php2rust_doctrine_orm::object::construct;
use rstest::rstest;

use crate::fixture::classes::{GENERIC_ENTITY, OBJECT1, OBJECT2};
use crate::fixture::factories::{GenericEntityFactory, Object1Factory, Object2Factory};
use crate::fixture::{call, create_one, object, s};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::UnitTest;

/// The test `method` of `DataProviderInUnitTest`, with a data set of
/// `provider`.
fn test(
    method: &str,
    data_set: usize,
    provider: impl FnOnce() -> Vec<Vec<Value>>,
) -> (UnitTest, Vec<Value>) {
    UnitTest::with_data(
        "Zenstruck\\Foundry\\Tests\\Integration\\DataProvider\\DataProviderInUnitTest",
        method,
        data_set,
        provider,
    )
}

/// `new $class($argument)`.
fn new_object(class: &str, argument: Value) -> Value {
    Value::Object(ok(construct(class, &[argument])))
}

/// `self::assertEquals($expectedData, ProxyGenerator::unwrap($providedData))`.
#[track_caller]
fn assert_equals_unwrapped(data: &[Value]) {
    ok(proxy_generator::unwrap(&data[0]));
    assert!(loose_equals(&data[1], &data[0]));
}

#[rstest]
#[case::object_factory(0)]
#[case::service_factory_can_be_used_if_dependency_is_optional(1)]
fn assert_it_can_create_object_with_object_factory_in_data_provider(#[case] data_set: usize) {
    let (_test, data) = test(
        "assert_it_can_create_object_with_object_factory_in_data_provider",
        data_set,
        || {
            let object1 = || new_object(OBJECT1, s("prop1"));
            let created2 = create_one::<Object2Factory>(php_array!["object" => object1()]);
            let created1 = create_one::<Object1Factory>(PhpArray::new());
            vec![
                vec![Value::Object(created2), new_object(OBJECT2, object1())],
                vec![Value::Object(created1), new_object(OBJECT1, s("value1"))],
            ]
        },
    );

    assert!(loose_equals(&data[1], &data[0]));
}

#[test]
fn assert_it_can_create_object_with_persistent_factory_in_data_provider() {
    let (_test, data) = test(
        "assert_it_can_create_object_with_persistent_factory_in_data_provider",
        0,
        || {
            vec![vec![
                Value::Object(create_one::<GenericEntityFactory>(PhpArray::new())),
                new_object(GENERIC_ENTITY, s("default1")),
            ]]
        },
    );

    assert_equals_unwrapped(&data);
}

#[rstest]
#[case::object_factory(0)]
#[case::persistent_factory(1)]
fn assert_it_can_use_getter_on_object_created_in_data_provider(#[case] data_set: usize) {
    let (_test, data) = test(
        "assert_it_can_use_getter_on_object_created_in_data_provider",
        data_set,
        || {
            let object1 = create_one::<Object1Factory>(PhpArray::new());
            let entity = create_one::<GenericEntityFactory>(PhpArray::new());
            vec![
                vec![call(&object1, "getProp1", &[]), s("value1-constructor")],
                vec![call(&entity, "getProp1", &[]), s("default1")],
            ]
        },
    );

    assert_equals_unwrapped(&data);
}

#[rstest]
#[case::object_factory(0)]
#[case::persistent_factory(1)]
fn assert_it_can_create_use_faker_in_data_provider(#[case] data_set: usize) {
    let (_test, data) = test(
        "assert_it_can_create_use_faker_in_data_provider",
        data_set,
        || {
            let sentence = || ok(faker()).sentence(6, true);
            let prop1 = sentence();
            let object1 = create_one::<Object1Factory>(php_array!["prop1" => prop1.clone()]);
            let entity_prop1 = sentence();
            let entity =
                create_one::<GenericEntityFactory>(php_array!["prop1" => entity_prop1.clone()]);
            vec![
                vec![
                    Value::Object(object1),
                    Value::from(format!("{prop1}-constructor")),
                ],
                vec![Value::Object(entity), Value::from(entity_prop1)],
            ]
        },
    );

    assert_eq!(data[1], call(&object(&data[0]), "getProp1", &[]));
}

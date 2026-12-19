//! Upstream: zenstruck/foundry tests/Integration/DataProvider/DataProviderForServiceFactoryInKernelTestCaseTest.php

use foundry::configuration::Configuration;
use foundry::functions::faker;
use php_value::{Value, php_array};

use crate::fixture::classes::OBJECT1;
use crate::fixture::factories::Object1Factory;
use crate::fixture::{call, create_one, object};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, TestClass};

/// `createObjectFromServiceFactoryInDataProvider()`.
fn create_object_from_service_factory_in_data_provider() -> Vec<Vec<Value>> {
    let prop1 = ok(faker()).sentence(6, true);
    let object = create_one::<Object1Factory>(php_array!["prop1" => prop1.clone()]);
    vec![vec![
        Value::Object(object),
        Value::from(format!("{prop1}-constructor")),
    ]]
}

#[test]
fn it_can_create_one_object_in_data_provider() {
    let (_test, data) = KernelTest::with_data(
        &TestClass::with_extension(
            "Zenstruck\\Foundry\\Tests\\Integration\\DataProvider\\DataProviderForServiceFactoryInKernelTestCaseTest",
            Vec::new(),
        ),
        "it_can_create_one_object_in_data_provider",
        &[],
        0,
        create_object_from_service_factory_in_data_provider,
    );
    let provided_data = object(&data[0]);

    assert!(!ok(Configuration::instance()).in_a_data_provider());

    assert_eq!(OBJECT1, provided_data.class());
    assert_eq!(data[1], call(&provided_data, "getProp1", &[]));
}

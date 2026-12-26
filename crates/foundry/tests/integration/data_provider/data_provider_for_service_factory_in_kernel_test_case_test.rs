//! Upstream: zenstruck/foundry tests/Integration/DataProvider/DataProviderForServiceFactoryInKernelTestCaseTest.php

use php2rs_compatibility_tools::value::{Value, php_array};
use php2rs_zenstruck_foundry::configuration::Configuration;
use php2rs_zenstruck_foundry::functions::faker;

use crate::fixture::classes::OBJECT1;
use crate::fixture::factories::Object1Factory;
use crate::fixture::{call, create_one, text};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, TestClass, Traits};

#[test]
fn it_can_create_one_object_in_data_provider() {
    let class = TestClass::new(
        "Zenstruck\\Foundry\\Tests\\Integration\\DataProvider\\DataProviderForServiceFactoryInKernelTestCaseTest",
        Traits::Extension,
    );
    let (provided_data, expected) =
        class.data_provider("it_can_create_one_object_in_data_provider", || {
            assert!(ok(Configuration::instance()).in_a_data_provider());
            let prop1 = ok(faker()).sentence(6, true);
            (
                create_one::<Object1Factory>(php_array!["prop1" => prop1.as_str()]),
                format!("{prop1}-constructor"),
            )
        });
    assert!(!Configuration::is_booted());

    let _test = KernelTest::with_provided_data(&class, &Value::Object(provided_data.clone()));

    assert!(!ok(Configuration::instance()).in_a_data_provider());

    assert!(provided_data.instance_of(OBJECT1));
    assert_eq!(expected, text(&call(&provided_data, "getProp1", &[])));
}

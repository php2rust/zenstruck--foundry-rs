//! Upstream: zenstruck/foundry tests/Integration/DataProvider/DataProviderWithInMemoryTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_zenstruck_foundry::factory::{Attributes, Factory};

use crate::fixture::classes::CONTACT;
use crate::fixture::factories::ContactFactory;
use crate::fixture::in_memory::IN_MEMORY_CONTACT_REPOSITORY;
use crate::fixture::{create_one, new, object};
use crate::integration::in_memory::{assert_same_objects, database_count, in_memory_repository};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, TestClass, Traits};

/// `DataProviderWithInMemoryTest` (`#[ResetDatabase]`); both tests have
/// `#[AsInMemoryTest]`.
fn class() -> TestClass {
    TestClass {
        in_memory: true,
        ..TestClass::new(
            "Zenstruck\\Foundry\\Tests\\Integration\\DataProvider\\DataProviderWithInMemoryTest",
            Traits::ExtensionAndResetDatabase,
        )
    }
}

#[test]
fn it_can_create_in_memory_factory_in_data_provider() {
    let class = class();
    let factory: Factory = class.data_provider(
        "it_can_create_in_memory_factory_in_data_provider",
        new::<ContactFactory>,
    );

    let test = KernelTest::with_provided_data(&class, &factory.value());
    let contact_repository = in_memory_repository(&test, IN_MEMORY_CONTACT_REPOSITORY);

    let contact = object(&ok(factory.create(Attributes::default())));

    assert_same_objects(&[contact], &contact_repository.all());

    assert_eq!(0, database_count(CONTACT));
}

#[test]
fn it_can_create_in_memory_objects_in_data_provider() {
    let class = class();
    let contact = class.data_provider("it_can_create_in_memory_objects_in_data_provider", || {
        create_one::<ContactFactory>(PhpArray::new())
    });

    let test = KernelTest::with_provided_data(&class, &Value::Object(contact.clone()));
    let contact_repository = in_memory_repository(&test, IN_MEMORY_CONTACT_REPOSITORY);

    assert!(contact.instance_of(CONTACT));

    assert_same_objects(&[contact], &contact_repository.all());

    assert_eq!(0, database_count(CONTACT));
}

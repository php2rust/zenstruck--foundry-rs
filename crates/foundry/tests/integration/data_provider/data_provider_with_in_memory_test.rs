//! Upstream: zenstruck/foundry tests/Integration/DataProvider/DataProviderWithInMemoryTest.php

use foundry::factory::Attributes;
use foundry::phpunit::Attribute;
use php_value::{Object, PhpArray, Value};

use crate::fixture::classes::CONTACT;
use crate::fixture::factories::ContactFactory;
use crate::fixture::in_memory::IN_MEMORY_CONTACT_REPOSITORY;
use crate::fixture::{create_one, new, object};
use crate::integration::in_memory::{
    assert_same_objects, count_in_database, in_memory_repository,
};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, ProvidedData, TestClass};

/// The test `method` (`#[AsInMemoryTest]`) of `#[ResetDatabase]
/// DataProviderWithInMemoryTest`, with the data set of `provider`.
fn test<T: ProvidedData>(method: &str, provider: impl FnOnce() -> Vec<T>) -> (KernelTest, T) {
    KernelTest::with_data(
        &TestClass::with_extension(
            "Zenstruck\\Foundry\\Tests\\Integration\\DataProvider\\DataProviderWithInMemoryTest",
            vec![Attribute::ResetDatabase],
        ),
        method,
        &[Attribute::AsInMemoryTest],
        0,
        provider,
    )
}

/// `self::assertSame([$contact], $this->contactRepository->_all())`, and no
/// contact in the database.
#[track_caller]
fn assert_only_in_memory(test: &KernelTest, contact: Object) {
    let contact_repository = in_memory_repository(test, IN_MEMORY_CONTACT_REPOSITORY);
    assert_same_objects(&[contact], &contact_repository.all());

    assert_eq!(0, count_in_database(test, CONTACT));
}

#[test]
fn it_can_create_in_memory_factory_in_data_provider() {
    let (test, factory) = test("it_can_create_in_memory_factory_in_data_provider", || {
        vec![new::<ContactFactory>()]
    });

    let contact = ok(factory.create_object(Attributes::default()));

    assert_only_in_memory(&test, contact);
}

#[test]
fn it_can_create_in_memory_objects_in_data_provider() {
    let (test, data) = test("it_can_create_in_memory_objects_in_data_provider", || {
        let contact = create_one::<ContactFactory>(PhpArray::new());
        vec![vec![Value::Object(contact)]]
    });
    let contact = object(&data[0]);
    assert_eq!(CONTACT, contact.class());

    assert_only_in_memory(&test, contact);
}

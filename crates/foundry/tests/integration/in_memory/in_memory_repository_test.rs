//! Not upstream's: the repositories and the errors of `src/InMemory/`.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_zenstruck_foundry::configuration::Configuration;
use php2rs_zenstruck_foundry::in_memory::{
    CANNOT_ENABLE_IN_MEMORY, GenericInMemoryRepository, InMemoryDoctrineObjectRepositoryAdapter,
    InMemoryRepository as _, enable_in_memory,
};

use super::assert_same_objects;
use crate::fixture::classes::{ADDRESS, CONTACT};
use crate::fixture::factories::Object1Factory;
use crate::fixture::{assert_throws, create_one, factories};
use crate::integration::persistence::generic_factory_test_case::ok;

#[test]
fn a_repository_keeps_an_object_once() {
    let _foundry = factories();
    let object = create_one::<Object1Factory>(PhpArray::new());
    let repository = GenericInMemoryRepository::new(object.class());

    ok(repository.save(&object));
    ok(repository.save(&object));

    assert_eq!(object.class(), repository.class());
    assert_same_objects(&[object], &repository.all());
}

#[test]
fn a_repository_does_not_accept_an_object_of_another_class() {
    let _foundry = factories();
    let object = create_one::<Object1Factory>(PhpArray::new());

    assert_throws(
        GenericInMemoryRepository::new(CONTACT).save(&object),
        "InvalidArgumentException",
        &format!(
            "Given object of class \"{}\" is not an instance of expected \"{CONTACT}\"",
            object.class()
        ),
    );
}

#[test]
fn in_memory_needs_a_kernel_test_case() {
    let _foundry = factories();

    assert_throws(
        enable_in_memory("FooTest::bar", false),
        CANNOT_ENABLE_IN_MEMORY,
        "FooTest::bar: Cannot use the #[AsInMemoryTest] attribute without extending KernelTestCase.",
    );
    assert_throws(
        ok(Configuration::instance()).enable_in_memory(),
        CANNOT_ENABLE_IN_MEMORY,
        "Cannot enable \"in memory\": maybe not in a KernelTestCase?",
    );
    assert_throws(
        InMemoryDoctrineObjectRepositoryAdapter::new(ADDRESS),
        "LogicException",
        "In-memory repositories are not enabled.",
    );
}

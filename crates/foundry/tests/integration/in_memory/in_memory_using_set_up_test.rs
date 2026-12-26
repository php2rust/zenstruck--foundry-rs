//! Upstream: zenstruck/foundry tests/Integration/InMemory/InMemoryUsingSetUpTest.php

use php2rs_compatibility_tools::value::PhpArray;

use super::{assert_repository_count, assert_same_objects, in_memory_repository, in_memory_test};
use crate::fixture::create_one;
use crate::fixture::factories::ContactFactory;
use crate::fixture::in_memory::IN_MEMORY_CONTACT_REPOSITORY;

#[test]
fn can_access_objects_created_in_set_up_method() {
    let test =
        in_memory_test("Zenstruck\\Foundry\\Tests\\Integration\\InMemory\\InMemoryUsingSetUpTest");

    // setUp()
    let contact_repository = in_memory_repository(&test, IN_MEMORY_CONTACT_REPOSITORY);
    let contact = create_one::<ContactFactory>(PhpArray::new());
    assert_repository_count::<ContactFactory>(1);

    assert_repository_count::<ContactFactory>(1);
    assert_same_objects(&[contact], &contact_repository.all());
}

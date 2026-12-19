//! Upstream: zenstruck/foundry tests/Integration/InMemory/InMemoryUsingSetUpTest.php

use std::slice;

use foundry::phpunit::Attribute;
use php_value::PhpArray;

use super::{assert_repository_count, assert_same_objects, in_memory_repository};
use crate::fixture::create_one;
use crate::fixture::factories::ContactFactory;
use crate::fixture::in_memory::IN_MEMORY_CONTACT_REPOSITORY;
use crate::kernel::foundry_test::{KernelTest, TestClass};

#[test]
fn can_access_objects_created_in_set_up_method() {
    let test = KernelTest::set_up(
        &TestClass::with_extension(
            "Zenstruck\\Foundry\\Tests\\Integration\\InMemory\\InMemoryUsingSetUpTest",
            vec![Attribute::AsInMemoryTest, Attribute::ResetDatabase],
        ),
        "can_access_objects_created_in_set_up_method",
        &[],
    );

    // `setUp()`
    let contact_repository = in_memory_repository(&test, IN_MEMORY_CONTACT_REPOSITORY);
    let contact = create_one::<ContactFactory>(PhpArray::new());
    assert_repository_count::<ContactFactory>(1);
    test.prepared();

    assert_repository_count::<ContactFactory>(1);

    assert_same_objects(slice::from_ref(&contact), &contact_repository.all()[..1]);
    drop(test);
}

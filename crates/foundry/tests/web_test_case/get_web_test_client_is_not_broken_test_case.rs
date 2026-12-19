//! Upstream: zenstruck/foundry tests/WebTestCase/GetWebTestClientIsNotBrokenTestCase.php

use php_value::PhpArray;

use super::assert_starts_with_a_non_booted_kernel;
use crate::fixture::factories::GenericEntityFactory;
use crate::fixture::{create_one, prop, text};
use crate::kernel::browser::get_successfully;
use crate::kernel::foundry_test::KernelTest;

/// `boots_kernel_and_get_client()`.
pub(super) fn boots_kernel_and_get_client(test: fn() -> KernelTest) {
    let test = test();
    let client = test.create_client();

    let object = create_one::<GenericEntityFactory>(PhpArray::new());
    let id = text(&prop(&object, "id"));
    get_successfully(&client, &format!("/orm/update/{id}"));
    drop(test);
}

/// `assert_test_starts_with_a_non_booted_kernel()`.
pub(super) fn assert_test_starts_with_a_non_booted_kernel(test: fn() -> KernelTest) {
    boots_kernel_and_get_client(test);

    assert_starts_with_a_non_booted_kernel(&test());
}

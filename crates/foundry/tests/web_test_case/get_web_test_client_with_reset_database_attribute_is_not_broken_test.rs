//! Upstream: zenstruck/foundry tests/WebTestCase/GetWebTestClientWithResetDatabaseAttributeIsNotBrokenTest.php

use foundry::phpunit::Attribute;

use super::get_web_test_client_is_not_broken_test_case as case;
use crate::kernel::foundry_test::{KernelTest, TestClass};

/// `#[ResetDatabase]
/// GetWebTestClientWithResetDatabaseAttributeIsNotBrokenTest`.
fn test() -> KernelTest {
    KernelTest::start(&TestClass::with_extension(
        "Zenstruck\\Foundry\\Tests\\WebTestCase\\GetWebTestClientWithResetDatabaseAttributeIsNotBrokenTest",
        vec![Attribute::ResetDatabase],
    ))
}

#[test]
fn boots_kernel_and_get_client() {
    case::boots_kernel_and_get_client(test);
}

#[test]
fn assert_test_starts_with_a_non_booted_kernel() {
    case::assert_test_starts_with_a_non_booted_kernel(test);
}

//! Upstream: zenstruck/foundry tests/WebTestCase/GetWebTestClientWithResetDatabaseAttributeIsNotBrokenTest.php

use super::get_web_test_client_is_not_broken_test_case as case;
use crate::kernel::foundry_test::Traits;

/// `static::class`.
const CLASS: &str = "Zenstruck\\Foundry\\Tests\\WebTestCase\\GetWebTestClientWithResetDatabaseAttributeIsNotBrokenTest";

#[test]
fn boots_kernel_and_get_client() {
    case::boots_kernel_and_get_client(CLASS, Traits::ExtensionAndResetDatabase);
}

#[test]
fn assert_test_starts_with_a_non_booted_kernel() {
    case::starts_with_a_non_booted_kernel(CLASS, Traits::ExtensionAndResetDatabase);
}

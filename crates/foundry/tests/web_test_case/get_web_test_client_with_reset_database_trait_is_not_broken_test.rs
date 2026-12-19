//! Upstream: zenstruck/foundry tests/WebTestCase/GetWebTestClientWithResetDatabaseTraitIsNotBrokenTest.php

use super::get_web_test_client_is_not_broken_test_case as case;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// `GetWebTestClientWithResetDatabaseTraitIsNotBrokenTest` (`use Factories,
/// RequiresORM, ResetDatabase;`).
fn test() -> KernelTest {
    KernelTest::new(
        "Zenstruck\\Foundry\\Tests\\WebTestCase\\GetWebTestClientWithResetDatabaseTraitIsNotBrokenTest",
        Traits::FactoriesAndResetDatabase,
    )
}

#[test]
fn boots_kernel_and_get_client() {
    case::boots_kernel_and_get_client(test);
}

#[test]
fn assert_test_starts_with_a_non_booted_kernel() {
    case::assert_test_starts_with_a_non_booted_kernel(test);
}

//! Upstream: zenstruck/foundry tests/WebTestCase/NoResetGetWebTestClientIsNotBrokenTest.php

use super::assert_starts_with_a_non_booted_kernel;
use crate::kernel::browser::get_successfully;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// `NoResetGetWebTestClientIsNotBrokenTest` (`use Factories;`).
fn test() -> KernelTest {
    KernelTest::new(
        "Zenstruck\\Foundry\\Tests\\WebTestCase\\NoResetGetWebTestClientIsNotBrokenTest",
        Traits::Factories,
    )
}

#[test]
fn boots_kernel_and_get_client() {
    let test = test();
    let client = test.create_client();

    get_successfully(&client, "/hello-world");
    drop(test);
}

#[test]
fn assert_test_starts_with_a_non_booted_kernel() {
    boots_kernel_and_get_client();

    assert_starts_with_a_non_booted_kernel(&test());
}

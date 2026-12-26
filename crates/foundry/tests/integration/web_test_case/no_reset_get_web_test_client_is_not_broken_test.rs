//! Upstream: zenstruck/foundry tests/WebTestCase/NoResetGetWebTestClientIsNotBrokenTest.php

use super::get_web_test_client_is_not_broken_test_case::assert_client_can_be_created;
use crate::integration::persistence::auto_refresh_test_case::request;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// `static::class` (`use Factories;`).
const CLASS: &str =
    "Zenstruck\\Foundry\\Tests\\WebTestCase\\NoResetGetWebTestClientIsNotBrokenTest";

#[test]
fn boots_kernel_and_get_client() {
    let test = KernelTest::new(CLASS, Traits::Factories);
    let client = test.create_client();

    request(&client, "GET", "/hello-world");
    drop(test);
}

#[test]
fn assert_test_starts_with_a_non_booted_kernel() {
    boots_kernel_and_get_client();

    assert_client_can_be_created(CLASS, Traits::Factories);
}

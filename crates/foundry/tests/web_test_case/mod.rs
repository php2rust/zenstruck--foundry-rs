//! `tests/WebTestCase/`: `WebTestCase::createClient()` works in the
//! classes that use Foundry's traits.
//!
//! Upstream: none

mod get_web_test_client_is_not_broken_test_case;
mod get_web_test_client_with_reset_database_attribute_is_not_broken_test;
mod get_web_test_client_with_reset_database_trait_is_not_broken_test;
mod no_reset_get_web_test_client_is_not_broken_test;

use crate::kernel::foundry_test::KernelTest;

/// The body of `assert_test_starts_with_a_non_booted_kernel()`.
fn assert_starts_with_a_non_booted_kernel(test: &KernelTest) {
    // `self::$booted`
    assert!(test.case.kernel().is_none());

    // ensure we can get a client without the error:
    // Booting the kernel before calling "WebTestCase::createClient()" is not supported
    test.create_client();
}

//! `GetWebTestClientIsNotBrokenTestCase`: a client after Foundry booted
//! the kernel in an earlier test.
//!
//! Upstream: zenstruck/foundry tests/WebTestCase/GetWebTestClientIsNotBrokenTestCase.php

use php2rs_compatibility_tools::value::{PhpArray, Value};

use crate::fixture::factories::GenericEntityFactory;
use crate::fixture::{create_one, prop};
use crate::integration::persistence::auto_refresh_test_case::request;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// `boots_kernel_and_get_client()`.
pub fn boots_kernel_and_get_client(class: &'static str, traits: Traits) {
    let test = KernelTest::new(class, traits);
    let client = test.create_client();

    let object = create_one::<GenericEntityFactory>(PhpArray::new());
    let Value::Int(id) = prop(&object, "id") else {
        panic!("no id");
    };
    request(&client, "GET", &format!("/orm/update/{id}"));
    drop(test);
}

/// `assert_test_starts_with_a_non_booted_kernel()`, which depends on the
/// test above.
pub fn starts_with_a_non_booted_kernel(class: &'static str, traits: Traits) {
    boots_kernel_and_get_client(class, traits);

    assert_client_can_be_created(class, traits);
}

/// The body of `assert_test_starts_with_a_non_booted_kernel()`.
pub fn assert_client_can_be_created(class: &'static str, traits: Traits) {
    let test = KernelTest::new(class, traits);
    assert!(!test.case.booted());

    // ensure we can get a client without the error:
    // Booting the kernel before calling "WebTestCase::createClient()" is not supported
    test.create_client();
}

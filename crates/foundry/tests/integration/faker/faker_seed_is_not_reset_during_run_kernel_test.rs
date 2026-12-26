//! Upstream: zenstruck/foundry tests/Integration/Faker/FakerSeedIsNotResetDuringRunKernelTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_zenstruck_foundry::faker_adapter::FakerAdapter;

use crate::fixture::factories::WithUniqueColumnFactory;
use crate::fixture::{call, create_one, text};
use crate::integration::persistence::auto_refresh_test_case::request;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// `WithUniqueColumnFactory::createOne()->getUniqueCol()`.
fn unique_col() -> String {
    let object = create_one::<WithUniqueColumnFactory>(PhpArray::new());
    text(&call(&object, "getUniqueCol", &[]))
}

#[test]
fn faker_seed_is_not_reset_with_kernel_shutdown() {
    let test = KernelTest::new(
        "Zenstruck\\Foundry\\Tests\\Integration\\Faker\\FakerSeedIsNotResetDuringRunKernelTest",
        Traits::FactoriesAndResetDatabase,
    );
    let e1 = unique_col();
    assert_eq!(Some(1234), FakerAdapter::faker_seed());

    test.ensure_kernel_shutdown();

    let e2 = unique_col();

    assert_eq!(Some(1234), FakerAdapter::faker_seed());
    assert_ne!(e1, e2);
    drop(test);
}

#[test]
fn faker_seed_is_not_reset_within_browser_calls() {
    let test = KernelTest::new(
        "Zenstruck\\Foundry\\Tests\\Integration\\Faker\\FakerSeedIsNotResetDuringRunKernelTest",
        Traits::FactoriesAndResetDatabase,
    );
    let client = test.create_client();

    let e1 = unique_col();
    assert_eq!(Some(1234), FakerAdapter::faker_seed());

    for _ in 0..2 {
        request(&client, "GET", "/hello-world");

        let e2 = unique_col();
        assert_eq!(Some(1234), FakerAdapter::faker_seed());
        assert_ne!(e1, e2);
    }
    drop(test);
}

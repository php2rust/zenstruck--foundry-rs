//! Upstream: zenstruck/foundry tests/WebTestCase/GetWebTestClientWithResetDatabaseTraitIsNotBrokenTest.php tests/WebTestCase/GetWebTestClientIsNotBrokenTestCase.php

use php_value::PhpArray;

use super::assert_starts_with_a_non_booted_kernel;
use crate::fixture::factories::GenericEntityFactory;
use crate::fixture::{create_one, prop, text};
use crate::kernel::browser::get_successfully;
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
    let test = test();
    let client = test.create_client();

    let object = create_one::<GenericEntityFactory>(PhpArray::new());
    let id = text(&prop(&object, "id"));
    get_successfully(&client, &format!("/orm/update/{id}"));
}

#[test]
fn assert_test_starts_with_a_non_booted_kernel() {
    boots_kernel_and_get_client();

    assert_starts_with_a_non_booted_kernel(&test());
}

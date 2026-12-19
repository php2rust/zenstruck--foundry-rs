//! Upstream: zenstruck/foundry tests/Integration/ForceFactoriesTraitUsage/UsingExtension/KernelTestCaseWithoutFactoriesTraitTest.php

use php_value::PhpArray;
use symfony_deprecation_contracts::collect;

use crate::fixture::create_one;
use crate::fixture::factories::Object1Factory;
use crate::integration::force_factories_trait_usage::kernel_test_case_without_factories_trait::CONFIGURATION;
use crate::kernel::foundry_test::{KernelTest, TestClass};

/// `KernelTestCaseWithoutFactoriesTraitTest`.
fn test() -> KernelTest {
    KernelTest::start(&TestClass::with_extension(
        "Zenstruck\\Foundry\\Tests\\Integration\\ForceFactoriesTraitUsage\\UsingExtension\\KernelTestCaseWithoutFactoriesTraitTest",
        Vec::new(),
    ))
}

/// `Object1Factory::createOne()`, which triggers no deprecation.
#[track_caller]
fn create_without_deprecation() {
    let (_, deprecations) = collect(|| create_one::<Object1Factory>(PhpArray::new()));
    assert!(deprecations.is_empty(), "{deprecations:?}");
}

#[test]
fn should_not_throw() {
    let _test = test();

    create_without_deprecation();
}

#[test]
fn should_not_throw_even_when_kernel_is_booted() {
    let test = test();
    test.get(CONFIGURATION);

    create_without_deprecation();
    drop(test);
}

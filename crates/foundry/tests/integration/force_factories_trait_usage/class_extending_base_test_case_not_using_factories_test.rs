//! Upstream: zenstruck/foundry tests/Integration/ForceFactoriesTraitUsage/ClassExtendingBaseTestCaseNotUsingFactoriesTest.php

use super::kernel_test_case_without_factories_trait::{
    not_using_foundry, not_using_foundry_when_container_is_used,
};
use crate::kernel::foundry_test::Traits;

/// `ClassExtendingBaseTestCaseNotUsingFactoriesTest` (`use KernelTestCaseWithoutFactoriesTrait;`).
const CLASS: &str = "Zenstruck\\Foundry\\Tests\\Integration\\ForceFactoriesTraitUsage\\ClassExtendingBaseTestCaseNotUsingFactoriesTest";

#[test]
fn not_using_foundry_should_not_throw() {
    not_using_foundry(CLASS, Traits::None);
}

#[test]
fn not_using_foundry_should_not_throw_even_when_container_is_used() {
    not_using_foundry_when_container_is_used(CLASS, Traits::None);
}

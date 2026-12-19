//! Upstream: zenstruck/foundry tests/Integration/ForceFactoriesTraitUsage/KernelTestCaseWithOnlyResetDatabaseTraitTestWithoutFactoriesTest.php

use super::kernel_test_case_without_factories_trait::{
    not_using_foundry, not_using_foundry_when_container_is_used, using_foundry_without_trait,
    using_foundry_without_trait_when_kernel_is_booted,
};
use crate::kernel::foundry_test::Traits;

/// `KernelTestCaseWithOnlyResetDatabaseTraitTestWithoutFactoriesTest` (`use KernelTestCaseWithoutFactoriesTrait, ResetDatabase;`).
const CLASS: &str = "Zenstruck\\Foundry\\Tests\\Integration\\ForceFactoriesTraitUsage\\KernelTestCaseWithOnlyResetDatabaseTraitTestWithoutFactoriesTest";

#[test]
fn not_using_foundry_should_not_throw() {
    not_using_foundry(CLASS, Traits::ResetDatabase);
}

#[test]
fn not_using_foundry_should_not_throw_even_when_container_is_used() {
    not_using_foundry_when_container_is_used(CLASS, Traits::ResetDatabase);
}

#[test]
fn using_foundry_without_trait_should_throw() {
    using_foundry_without_trait(CLASS, Traits::ResetDatabase);
}

#[test]
fn using_foundry_without_trait_should_throw_even_when_kernel_is_booted() {
    using_foundry_without_trait_when_kernel_is_booted(CLASS, Traits::ResetDatabase);
}

//! `tests/Integration/ResetDatabase/`, on `ResetDatabaseTestKernel`: the
//! classes that use Foundry's traits (the others need `FoundryExtension`).
//!
//! Upstream: none

mod early_booted_kernel_with_traits_test;
mod global_story_used_without_persistence_with_traits_test;
mod global_story_with_traits_test;
mod orm_edge_case_with_traits_test;
mod reset_database_with_traits_test;

use foundry::persistence::functions::repository;
use php_value::PhpArray;

use super::persistence::generic_factory_test_case::ok;
use crate::fixture::stories::GLOBAL_ENTITY;
use crate::kernel::RESET_DATABASE_KERNEL_CLASS;
use crate::kernel::foundry_test::{TestClass, Traits};

/// The class `class` (`use Factories, ResetDatabase;`), whose
/// `getKernelClass()` is `ResetDatabaseTestKernel::class`.
fn test_class(class: &'static str) -> TestClass {
    TestClass {
        kernel_class: RESET_DATABASE_KERNEL_CLASS,
        ..TestClass::new(class, Traits::FactoriesAndResetDatabase)
    }
}

/// `repository(GlobalEntity::class)->assert()->count($count)`.
#[track_caller]
fn assert_global_entities(count: i64) {
    ok(repository(GLOBAL_ENTITY)
        .assert()
        .count(count, &PhpArray::new()));
}

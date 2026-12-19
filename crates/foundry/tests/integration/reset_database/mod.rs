//! `tests/Integration/ResetDatabase/`, on `ResetDatabaseTestKernel`: the
//! classes that use Foundry's traits (`*WithTraitsTest`), and those that use
//! its PHPUnit extension and attributes.
//!
//! Upstream: none

mod early_booted_kernel_test;
mod early_booted_kernel_test_case;
mod early_booted_kernel_with_traits_test;
mod global_story_test;
mod global_story_test_case;
mod global_story_used_without_persistence_test;
mod global_story_used_without_persistence_test_case;
mod global_story_used_without_persistence_with_traits_test;
mod global_story_with_traits_test;
mod orm_edge_case_test;
mod orm_edge_case_test_case;
mod orm_edge_case_with_traits_test;
mod reset_database_test;
mod reset_database_test_case;
mod reset_database_with_traits_test;

use foundry::persistence::functions::repository;
use foundry::phpunit::Attribute;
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

/// The class `class` (`#[ResetDatabase]`), with Foundry's extension, whose
/// `getKernelClass()` is `ResetDatabaseTestKernel::class`.
fn extension_class(class: &'static str) -> TestClass {
    TestClass {
        kernel_class: RESET_DATABASE_KERNEL_CLASS,
        ..TestClass::with_extension(class, vec![Attribute::ResetDatabase])
    }
}

/// `repository(GlobalEntity::class)->assert()->count($count)`.
#[track_caller]
fn assert_global_entities(count: i64) {
    ok(repository(GLOBAL_ENTITY)
        .assert()
        .count(count, &PhpArray::new()));
}

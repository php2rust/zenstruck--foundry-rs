//! `tests/Integration/ResetDatabase/`, on `ResetDatabaseTestKernel`: the
//! classes that use Foundry's traits and those that use its PHPUnit
//! extension.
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

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_zenstruck_foundry::persistence::functions::repository;

use super::persistence::generic_factory_test_case::ok;
use crate::fixture::stories::GLOBAL_ENTITY;
use crate::kernel::RESET_DATABASE_KERNEL_CLASS;
use crate::kernel::foundry_test::{TestClass, Traits};

/// A test class of `tests/Integration/ResetDatabase/`.
#[derive(Debug, Clone, Copy)]
pub struct Class {
    /// `static::class`.
    name: &'static str,
    /// How it uses Foundry.
    traits: Traits,
    /// The Rust module of its tests.
    module: &'static str,
}

/// The class `class`, whose `getKernelClass()` is
/// `ResetDatabaseTestKernel::class`.
fn test_class(class: Class) -> TestClass {
    TestClass {
        kernel_class: RESET_DATABASE_KERNEL_CLASS,
        ..TestClass::new(class.name, class.traits)
    }
}

/// `repository(GlobalEntity::class)->assert()->count($count)`.
#[track_caller]
fn assert_global_entities(count: i64) {
    ok(ok(repository(GLOBAL_ENTITY))
        .assert()
        .count(count, &PhpArray::new()));
}

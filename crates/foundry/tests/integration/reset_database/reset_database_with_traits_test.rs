//! Upstream: zenstruck/foundry tests/Integration/ResetDatabase/ResetDatabaseWithTraitsTest.php

use super::reset_database_test_case as case;
use super::test_class;
use crate::kernel::foundry_test::TestClass;
use crate::kernel::own_process::in_own_process;
use crate::requires_mongo;

/// `ResetDatabaseWithTraitsTest` (`use Factories, ResetDatabase;`).
fn class() -> TestClass {
    test_class("Zenstruck\\Foundry\\Tests\\Integration\\ResetDatabase\\ResetDatabaseWithTraitsTest")
}

#[test]
fn it_generates_valid_schema() {
    case::it_generates_valid_schema(&class());
}

#[test]
fn it_resets_with_the_expected_mode() {
    case::it_resets_with_the_expected_mode(&class());
}

#[test]
fn it_can_store_object() {
    case::it_can_store_object(&class());
}

#[test]
fn it_still_starts_from_fresh_db() {
    case::it_still_starts_from_fresh_db(&class());
}

#[test]
fn can_extend_orm_reset_mechanism_first() {
    in_own_process(
        module_path!(),
        "can_extend_orm_reset_mechanism_first",
        None,
        || case::can_extend_orm_reset_mechanism_first(&class()),
    );
}

#[test]
fn can_extend_orm_reset_mechanism_second() {
    in_own_process(
        module_path!(),
        "can_extend_orm_reset_mechanism_second",
        None,
        || case::can_extend_orm_reset_mechanism_second(&class()),
    );
}

#[test]
fn can_extend_mongo_reset_mechanism_first() {
    requires_mongo!();
    case::can_extend_mongo_reset_mechanism_first(class());
}

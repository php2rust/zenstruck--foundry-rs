//! Upstream: zenstruck/foundry tests/Integration/ResetDatabase/ResetDatabaseWithTraitsTest.php

use super::{Class, reset_database_test_case as case};
use crate::kernel::foundry_test::Traits;

/// `ResetDatabaseWithTraitsTest`.
const CLASS: Class = Class {
    name: "Zenstruck\\Foundry\\Tests\\Integration\\ResetDatabase\\ResetDatabaseWithTraitsTest",
    traits: Traits::FactoriesAndResetDatabase,
    module: module_path!(),
};

#[test]
fn it_generates_valid_schema() {
    case::it_generates_valid_schema(CLASS);
}

#[test]
fn it_resets_with_the_expected_mode() {
    case::it_resets_with_the_expected_mode(CLASS);
}

#[test]
fn it_can_store_object() {
    case::it_can_store_object(CLASS);
}

#[test]
fn it_still_starts_from_fresh_db() {
    case::it_still_starts_from_fresh_db(CLASS);
}

#[test]
fn can_extend_orm_reset_mechanism_first() {
    case::can_extend_orm_reset_mechanism_first(CLASS);
}

#[test]
fn can_extend_orm_reset_mechanism_second() {
    case::can_extend_orm_reset_mechanism_second(CLASS);
}

#[test]
fn can_extend_mongo_reset_mechanism_first() {
    case::can_extend_mongo_reset_mechanism_first(CLASS);
}

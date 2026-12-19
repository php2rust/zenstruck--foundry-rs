//! Upstream: zenstruck/foundry tests/Integration/ResetDatabase/OrmEdgeCaseTest.php

use super::orm_edge_case_test_case as case;
use super::extension_class;
use crate::kernel::foundry_test::TestClass;

/// `OrmEdgeCaseTest` (`#[ResetDatabase]`).
fn class() -> TestClass {
    extension_class("Zenstruck\\Foundry\\Tests\\Integration\\ResetDatabase\\OrmEdgeCaseTest")
}

#[test]
fn it_can_use_flush_after_and_entity_from_global_state() {
    case::it_can_use_flush_after_and_entity_from_global_state(&class());
}

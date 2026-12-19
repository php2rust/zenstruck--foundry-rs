//! Upstream: zenstruck/foundry tests/Integration/ResetDatabase/OrmEdgeCaseWithTraitsTest.php

use super::orm_edge_case_test_case as case;
use super::test_class;
use crate::kernel::foundry_test::TestClass;

/// `OrmEdgeCaseWithTraitsTest` (`use Factories, ResetDatabase;`).
fn class() -> TestClass {
    test_class("Zenstruck\\Foundry\\Tests\\Integration\\ResetDatabase\\OrmEdgeCaseWithTraitsTest")
}

#[test]
fn it_can_use_flush_after_and_entity_from_global_state() {
    case::it_can_use_flush_after_and_entity_from_global_state(&class());
}

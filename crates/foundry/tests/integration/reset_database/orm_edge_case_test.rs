//! Upstream: zenstruck/foundry tests/Integration/ResetDatabase/OrmEdgeCaseTest.php

use super::{Class, orm_edge_case_test_case as case};
use crate::kernel::foundry_test::Traits;

/// `OrmEdgeCaseTest`.
const CLASS: Class = Class {
    name: "Zenstruck\\Foundry\\Tests\\Integration\\ResetDatabase\\OrmEdgeCaseTest",
    traits: Traits::ExtensionAndResetDatabase,
    module: module_path!(),
};

#[test]
fn it_can_use_flush_after_and_entity_from_global_state() {
    case::it_can_use_flush_after_and_entity_from_global_state(CLASS);
}

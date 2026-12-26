//! Upstream: zenstruck/foundry tests/Integration/ResetDatabase/GlobalStoryUsedWithoutPersistenceTest.php

use super::{Class, global_story_used_without_persistence_test_case as case};
use crate::kernel::foundry_test::Traits;

/// `GlobalStoryUsedWithoutPersistenceTest`.
const CLASS: Class = Class {
    name: "Zenstruck\\Foundry\\Tests\\Integration\\ResetDatabase\\GlobalStoryUsedWithoutPersistenceTest",
    traits: Traits::ExtensionAndResetDatabase,
    module: module_path!(),
};

#[test]
fn global_story_is_rebuilt_locally_when_persistence_is_not_available() {
    case::global_story_is_rebuilt_locally_when_persistence_is_not_available(CLASS);
}

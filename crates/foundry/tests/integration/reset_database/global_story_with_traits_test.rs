//! Upstream: zenstruck/foundry tests/Integration/ResetDatabase/GlobalStoryWithTraitsTest.php

use super::{Class, global_story_test_case as case};
use crate::kernel::foundry_test::Traits;

/// `GlobalStoryWithTraitsTest`.
const CLASS: Class = Class {
    name: "Zenstruck\\Foundry\\Tests\\Integration\\ResetDatabase\\GlobalStoryWithTraitsTest",
    traits: Traits::FactoriesAndResetDatabase,
    module: module_path!(),
};

#[test]
fn global_stories_are_loaded() {
    case::global_stories_are_loaded(CLASS);
}

#[test]
fn story_states_are_managed_by_the_current_object_manager() {
    case::story_states_are_managed_by_the_current_object_manager(CLASS);
}

#[test]
fn global_stories_cannot_be_loaded_again() {
    case::global_stories_cannot_be_loaded_again(CLASS);
}

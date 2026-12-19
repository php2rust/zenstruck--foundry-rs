//! Upstream: zenstruck/foundry tests/Integration/ResetDatabase/GlobalStoryWithTraitsTest.php

use super::global_story_test_case as case;
use super::test_class;
use crate::kernel::foundry_test::TestClass;

/// `GlobalStoryWithTraitsTest` (`use Factories, ResetDatabase;`).
fn class() -> TestClass {
    test_class("Zenstruck\\Foundry\\Tests\\Integration\\ResetDatabase\\GlobalStoryWithTraitsTest")
}

#[test]
fn global_stories_are_loaded() {
    case::global_stories_are_loaded(&class());
}

#[test]
fn story_states_are_managed_by_the_current_object_manager() {
    case::story_states_are_managed_by_the_current_object_manager(&class());
}

#[test]
fn global_stories_cannot_be_loaded_again() {
    case::global_stories_cannot_be_loaded_again(&class());
}

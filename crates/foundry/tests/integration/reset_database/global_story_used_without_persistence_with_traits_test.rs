//! Upstream: zenstruck/foundry tests/Integration/ResetDatabase/GlobalStoryUsedWithoutPersistenceWithTraitsTest.php

use super::global_story_used_without_persistence_test_case as case;
use crate::fixture::factories;

#[test]
fn global_story_is_rebuilt_locally_when_persistence_is_not_available() {
    case::global_story_is_rebuilt_locally_when_persistence_is_not_available(
        factories,
    );
}

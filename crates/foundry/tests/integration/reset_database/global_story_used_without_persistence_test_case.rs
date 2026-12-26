//! Upstream: zenstruck/foundry tests/Integration/ResetDatabase/GlobalStoryUsedWithoutPersistenceTestCase.php

use std::rc::Rc;

use super::{Class, test_class};
use crate::fixture::stories::GLOBAL_STORY;
use crate::fixture::{factories, object, prop};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::KernelTest;

/// `global_story_is_rebuilt_locally_when_persistence_is_not_available()`.
pub fn global_story_is_rebuilt_locally_when_persistence_is_not_available(class: Class) {
    // when the whole "reset-database" suite runs, the global stories have already
    // been loaded by a previous kernel test in this process.
    let global_instance = {
        let _test = KernelTest::start(&test_class(class));
        ok(GLOBAL_STORY.load())
    };

    let _foundry = factories();
    let story = ok(GLOBAL_STORY.load());

    assert!(!Rc::ptr_eq(&global_instance, &story));
    assert!(Rc::ptr_eq(&story, &ok(GLOBAL_STORY.load())));

    for state in ["globalEntity", "globalDocument"] {
        assert!(
            prop(&object(&ok(GLOBAL_STORY.get(state))), "id").is_null(),
            "The story state should have been rebuilt locally, without persistence."
        );
    }
}

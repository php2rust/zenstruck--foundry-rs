//! Upstream: zenstruck/foundry tests/Integration/ResetDatabase/GlobalStoryTestCase.php

use php_value::Value;

use super::assert_global_entities;
use crate::fixture::object;
use crate::fixture::stories::{GLOBAL_ENTITY, GLOBAL_STORY};
use crate::integration::orm::edge_case::entity_manager;
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, TestClass};

/// `global_stories_are_loaded()`.
pub(super) fn global_stories_are_loaded(class: &TestClass) {
    let _test = KernelTest::start(class);

    assert_global_entities(2);
}

/// `story_states_are_managed_by_the_current_object_manager()`.
pub(super) fn story_states_are_managed_by_the_current_object_manager(class: &TestClass) {
    let _test = KernelTest::start(class);
    let em = entity_manager();
    let contains = |value: &Value| em.as_object_manager().contains(&object(value));

    assert!(contains(&ok(GLOBAL_STORY.get("globalEntity"))));
    let random_entity = ok(GLOBAL_STORY.get_random("globalEntities"));
    assert!(object(&random_entity).instance_of(GLOBAL_ENTITY));
    assert!(contains(&random_entity));

    let Value::Array(array_state) = ok(GLOBAL_STORY.get("globalEntitiesArray")) else {
        panic!("an array");
    };
    let first = array_state.get(&0.into()).expect("an item");
    assert!(object(first).instance_of(GLOBAL_ENTITY));
    assert!(contains(first));
}

/// `global_stories_cannot_be_loaded_again()`.
pub(super) fn global_stories_cannot_be_loaded_again(class: &TestClass) {
    let _test = KernelTest::start(class);
    ok(GLOBAL_STORY.load());

    assert_global_entities(2);
}

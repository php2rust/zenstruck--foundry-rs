//! Upstream: zenstruck/foundry tests/Integration/ResetDatabase/GlobalStoryTestCase.php

use php2rs_compatibility_tools::value::Value;

use super::{Class, assert_global_entities, test_class};
use crate::fixture::object;
use crate::fixture::stories::{GLOBAL_ENTITY, GLOBAL_STORY};
use crate::integration::orm::edge_case::entity_manager;
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::KernelTest;

/// `GlobalStoryWithTraitsTest` (`use Factories, ResetDatabase;`).
fn test(class: Class) -> KernelTest {
    KernelTest::start(&test_class(class))
}

/// `global_stories_are_loaded()`.
pub fn global_stories_are_loaded(class: Class) {
    let _test = test(class);

    assert_global_entities(2);
}

/// `story_states_are_managed_by_the_current_object_manager()`.
pub fn story_states_are_managed_by_the_current_object_manager(class: Class) {
    let _test = test(class);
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
pub fn global_stories_cannot_be_loaded_again(class: Class) {
    let _test = test(class);
    ok(GLOBAL_STORY.load());

    assert_global_entities(2);
}

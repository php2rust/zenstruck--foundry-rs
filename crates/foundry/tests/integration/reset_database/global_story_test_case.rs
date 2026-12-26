//! Upstream: zenstruck/foundry tests/Integration/ResetDatabase/GlobalStoryTestCase.php

use php2rs_compatibility_tools::value::Value;
use php2rs_doctrine_persistence::ObjectManager;

use super::{Class, assert_global_objects, test_class};
use crate::fixture::documents::{GLOBAL_DOCUMENT, document_manager};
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

    assert_global_objects(2);
}

/// `story_states_are_managed_by_the_current_object_manager()`.
pub fn story_states_are_managed_by_the_current_object_manager(class: Class) {
    let _test = test(class);
    let (em, dm) = (entity_manager(), document_manager());

    assert_story_states(em.as_object_manager(), GLOBAL_ENTITY, "Entity", "Entities");
    assert_story_states(&*dm, GLOBAL_DOCUMENT, "Document", "Documents");
}

/// The states of the objects of `class` are managed by `om`.
#[track_caller]
fn assert_story_states(om: &dyn ObjectManager, class: &str, singular: &str, plural: &str) {
    let contains = |value: &Value| om.contains(&object(value));

    assert!(contains(
        &ok(GLOBAL_STORY.get(&format!("global{singular}")))
    ));
    let random = ok(GLOBAL_STORY.get_random(&format!("global{plural}")));
    assert!(object(&random).instance_of(class));
    assert!(contains(&random));

    let Value::Array(array_state) = ok(GLOBAL_STORY.get(&format!("global{plural}Array"))) else {
        panic!("an array");
    };
    let first = array_state.get(&0.into()).expect("an item");
    assert!(object(first).instance_of(class));
    assert!(contains(first));
}

/// `global_stories_cannot_be_loaded_again()`.
pub fn global_stories_cannot_be_loaded_again(class: Class) {
    let _test = test(class);
    ok(GLOBAL_STORY.load());

    assert_global_objects(2);
}

//! Upstream: zenstruck/foundry tests/Integration/Attribute/WithStory/WithStoryOnMethodTest.php

use foundry::phpunit::Attribute;

use super::{assert_count, foo_prop1};
use crate::fixture::s;
use crate::fixture::stories::{ENTITY_POOL_STORY, ENTITY_STORY, SERVICE_STORY_CLASS};
use crate::kernel::foundry_test::{KernelTest, TestClass};

/// The test `method`, with `attributes`, of `#[ResetDatabase]
/// WithStoryOnMethodTest`.
fn test(method: &str, attributes: &[Attribute]) -> KernelTest {
    KernelTest::method(
        &TestClass::with_extension(
            "Zenstruck\\Foundry\\Tests\\Integration\\Attribute\\WithStory\\WithStoryOnMethodTest",
            vec![Attribute::ResetDatabase],
        ),
        method,
        attributes,
    )
}

#[test]
fn can_use_story_in_attribute() {
    let _test = test(
        "can_use_story_in_attribute",
        &[Attribute::WithStory(ENTITY_STORY)],
    );
    assert_count(2);

    // ensure state is accessible
    assert_eq!(s("foo"), foo_prop1(ENTITY_STORY));
}

#[test]
fn can_use_multiple_story_in_attribute() {
    let _test = test(
        "can_use_multiple_story_in_attribute",
        &[
            Attribute::WithStory(ENTITY_STORY),
            Attribute::WithStory(ENTITY_POOL_STORY),
        ],
    );
    assert_count(5);
}

#[test]
fn can_use_service_story() {
    let _test = test(
        "can_use_service_story",
        &[Attribute::WithStory(SERVICE_STORY_CLASS)],
    );
    assert_eq!(s("localhost"), foo_prop1(SERVICE_STORY_CLASS));
}

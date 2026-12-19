//! Upstream: zenstruck/foundry tests/Integration/Attribute/WithStory/WithStoryOnClassTest.php

use foundry::phpunit::Attribute;

use super::{assert_count, foo_prop1};
use crate::fixture::s;
use crate::fixture::stories::{ENTITY_POOL_STORY, ENTITY_STORY};
use crate::kernel::foundry_test::{KernelTest, TestClass};

/// The test `method`, with `attributes`, of `#[WithStory(EntityStory::class)]
/// #[ResetDatabase] WithStoryOnClassTest`.
fn test(method: &str, attributes: &[Attribute]) -> KernelTest {
    KernelTest::method(
        &TestClass::with_extension(
            "Zenstruck\\Foundry\\Tests\\Integration\\Attribute\\WithStory\\WithStoryOnClassTest",
            vec![
                Attribute::WithStory(ENTITY_STORY),
                Attribute::ResetDatabase,
            ],
        ),
        method,
        attributes,
    )
}

#[test]
fn can_use_story_in_attribute() {
    let _test = test("can_use_story_in_attribute", &[]);
    assert_count(2);

    // ensure state is accessible
    assert_eq!(s("foo"), foo_prop1(ENTITY_STORY));
}

#[test]
fn can_use_story_in_attribute_multiple_times() {
    let _test = test(
        "can_use_story_in_attribute_multiple_times",
        &[Attribute::WithStory(ENTITY_STORY)],
    );
    assert_count(2);
}

#[test]
fn can_use_another_story_at_level_class() {
    let _test = test(
        "can_use_another_story_at_level_class",
        &[Attribute::WithStory(ENTITY_POOL_STORY)],
    );
    assert_count(5);
}

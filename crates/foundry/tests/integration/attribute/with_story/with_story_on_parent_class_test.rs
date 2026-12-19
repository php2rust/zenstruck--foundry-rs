//! Upstream: zenstruck/foundry tests/Integration/Attribute/WithStory/WithStoryOnParentClassTest.php tests/Integration/Attribute/WithStory/ParentClassWithStoryAttributeTestCase.php

use foundry::phpunit::Attribute;

use super::assert_count;
use crate::fixture::stories::{ENTITY_POOL_STORY, ENTITY_STORY};
use crate::kernel::foundry_test::{KernelTest, TestClass};

#[test]
fn can_use_story_in_attribute_from_parent_class() {
    let _test = KernelTest::start(&TestClass::with_extension(
        "Zenstruck\\Foundry\\Tests\\Integration\\Attribute\\WithStory\\WithStoryOnParentClassTest",
        vec![
            Attribute::WithStory(ENTITY_POOL_STORY),
            // `ParentClassWithStoryAttributeTestCase`
            Attribute::WithStory(ENTITY_STORY),
            Attribute::ResetDatabase,
        ],
    ));
    assert_count(5);
}

//! The tests of the attribute `#[WithStory]` with Foundry's PHPUnit
//! extension.
//!
//! Upstream: zenstruck/foundry tests/Integration/Attribute/WithStory/WithStoryOnClassTest.php tests/Integration/Attribute/WithStory/WithStoryOnMethodTest.php tests/Integration/Attribute/WithStory/WithStoryOnParentClassTest.php tests/Integration/Attribute/WithStory/ParentClassWithStoryAttributeTestCase.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_zenstruck_foundry::factory::Factory;
use php2rs_zenstruck_foundry::phpunit::build_stories;
use php2rs_zenstruck_foundry::story::StoryClass;

use crate::fixture::factories::GenericEntityFactory;
use crate::fixture::stories::{ENTITY_POOL_STORY, ENTITY_STORY, SERVICE_STORY_CLASS};
use crate::fixture::{assert_throws, call, new, object, s};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, TestClass, Traits};

/// A test of a class with `#[ResetDatabase]`, and the attributes
/// `#[WithStory]` of the class, its parents and the method.
fn test(class: &'static str, stories: &[StoryClass]) -> KernelTest {
    KernelTest::start(&TestClass {
        stories: stories.to_vec(),
        ..TestClass::new(class, Traits::ExtensionAndResetDatabase)
    })
}

/// `GenericEntityFactory::assert()->count($count)`.
#[track_caller]
fn assert_count(count: i64) {
    let factory = new::<GenericEntityFactory>();
    ok(ok(Factory::assert(factory.definition())).count(count, &PhpArray::new()));
}

/// `$story::foo()->getProp1()`.
#[track_caller]
fn assert_foo(expected: &str, story: StoryClass) {
    let foo_object = object(&ok(story.get("foo")));
    assert_eq!(s(expected), call(&foo_object, "getProp1", &[]));
}

mod with_story_on_class_test {
    use super::{ENTITY_POOL_STORY, ENTITY_STORY, assert_count, assert_foo, test};

    /// `#[WithStory(EntityStory::class)]`.
    const CLASS: &str =
        "Zenstruck\\Foundry\\Tests\\Integration\\Attribute\\WithStory\\WithStoryOnClassTest";

    #[test]
    fn can_use_story_in_attribute() {
        let _test = test(CLASS, &[ENTITY_STORY]);
        assert_count(2);

        // ensure state is accessible
        assert_foo("foo", ENTITY_STORY);
    }

    #[test]
    fn can_use_story_in_attribute_multiple_times() {
        let _test = test(CLASS, &[ENTITY_STORY, ENTITY_STORY]);
        assert_count(2);
    }

    #[test]
    fn can_use_another_story_at_level_class() {
        let _test = test(CLASS, &[ENTITY_STORY, ENTITY_POOL_STORY]);
        assert_count(5);
    }
}

mod with_story_on_method_test {
    use super::{
        ENTITY_POOL_STORY, ENTITY_STORY, SERVICE_STORY_CLASS, assert_count, assert_foo, test,
    };

    const CLASS: &str =
        "Zenstruck\\Foundry\\Tests\\Integration\\Attribute\\WithStory\\WithStoryOnMethodTest";

    #[test]
    fn can_use_story_in_attribute() {
        let _test = test(CLASS, &[ENTITY_STORY]);
        assert_count(2);

        // ensure state is accessible
        assert_foo("foo", ENTITY_STORY);
    }

    #[test]
    fn can_use_multiple_story_in_attribute() {
        let _test = test(CLASS, &[ENTITY_STORY, ENTITY_POOL_STORY]);
        assert_count(5);
    }

    #[test]
    fn can_use_service_story() {
        let _test = test(CLASS, &[SERVICE_STORY_CLASS]);
        assert_foo("localhost", SERVICE_STORY_CLASS);
    }
}

mod with_story_on_parent_class_test {
    use super::{ENTITY_POOL_STORY, ENTITY_STORY, assert_count, test};

    /// `#[WithStory(EntityPoolStory::class)]`; its parent has
    /// `#[WithStory(EntityStory::class)]`.
    const CLASS: &str =
        "Zenstruck\\Foundry\\Tests\\Integration\\Attribute\\WithStory\\WithStoryOnParentClassTest";

    #[test]
    fn can_use_story_in_attribute_from_parent_class() {
        let _test = test(CLASS, &[ENTITY_POOL_STORY, ENTITY_STORY]);
        assert_count(5);
    }
}

/// Not upstream's: the check of `BuildStoryOnTestPrepared`.
#[test]
fn a_unit_test_cannot_use_the_attribute() {
    assert_throws(
        build_stories("Foo", false, &[ENTITY_STORY]),
        "InvalidArgumentException",
        "The test class \"Foo\" must extend \"Symfony\\Bundle\\FrameworkBundle\\Test\\KernelTestCase\" to use the \"Zenstruck\\Foundry\\Attribute\\WithStory\" attribute.",
    );
    ok(build_stories("Foo", false, &[]));
}

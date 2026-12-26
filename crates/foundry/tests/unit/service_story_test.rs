//! Upstream: zenstruck/foundry tests/Unit/ServiceStoryTest.php tests/Fixture/Stories/ServiceStory.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_zenstruck_foundry::story::{Story, StoryClass};

use crate::fixture::{assert_throws, factories};

/// `final class ServiceStory extends Story`: its constructor needs the
/// router (`new ServiceStory()` throws PHP's `ArgumentCountError`).
const SERVICE_STORY: StoryClass = StoryClass {
    name: "Zenstruck\\Foundry\\Tests\\Fixture\\Stories\\ServiceStory",
    new: || -> Result<Box<dyn Story>, Thrown> {
        Err(Thrown::new(
            "ArgumentCountError",
            "Too few arguments to function Zenstruck\\Foundry\\Tests\\Fixture\\Stories\\ServiceStory::__construct(), 0 passed and exactly 1 expected",
            0,
        ))
    },
};

#[test]
fn story_with_dependencies_cannot_be_used_without_the_bundle() {
    let _foundry = factories();

    assert_throws(
        SERVICE_STORY.load(),
        "RuntimeException",
        "Stories with dependencies (Story services) cannot be used without the foundry bundle.",
    );
}

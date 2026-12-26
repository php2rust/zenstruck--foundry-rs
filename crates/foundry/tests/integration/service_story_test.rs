//! Upstream: zenstruck/foundry tests/Integration/ServiceStoryTest.php tests/Fixture/Stories/UnregisteredServiceStory.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_zenstruck_foundry::story::{Story, StoryClass};

use crate::fixture::assert_throws;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// `UnregisteredServiceStory::class`.
const UNREGISTERED_SERVICE_STORY: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Stories\\UnregisteredServiceStory";

/// `final class UnregisteredServiceStory extends Story`: a story with
/// dependencies which is not registered as a service in the test kernel
/// (`new UnregisteredServiceStory()` throws PHP's `ArgumentCountError`).
const UNREGISTERED_SERVICE: StoryClass = StoryClass {
    name: UNREGISTERED_SERVICE_STORY,
    new: || -> Result<Box<dyn Story>, Thrown> {
        Err(Thrown::new(
            "ArgumentCountError",
            "Too few arguments to function Zenstruck\\Foundry\\Tests\\Fixture\\Stories\\UnregisteredServiceStory::__construct(), 0 passed and exactly 1 expected",
            0,
        ))
    },
};

#[test]
fn story_with_dependencies_which_is_not_a_service_throws_a_helpful_exception() {
    let _test = KernelTest::new(
        "Zenstruck\\Foundry\\Tests\\Integration\\ServiceStoryTest",
        Traits::Factories,
    );

    assert_throws(
        UNREGISTERED_SERVICE.load(),
        "RuntimeException",
        &format!(
            "Story \"{UNREGISTERED_SERVICE_STORY}\" has dependencies, so it must be a service tagged with \"foundry.story\"."
        ),
    );
}

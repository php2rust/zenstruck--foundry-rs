//! Port of `FixtureStoryResolver` and `FixtureStoryNotFound`: the
//! `#[AsFixture]` stories, by name and by group.
//!
//! Upstream: zenstruck/foundry src/Story/FixtureStoryResolver.php src/Story/FixtureStoryNotFound.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};

/// `Zenstruck\Foundry\Story\FixtureStoryResolver`.
#[derive(Debug, Clone, Default)]
pub struct FixtureStoryResolver {
    /// `array<string, class-string<Story>>`.
    fixture_stories: PhpArray,
    /// `array<string, array<string, class-string<Story>>>`.
    grouped_stories: PhpArray,
}

impl FixtureStoryResolver {
    /// `FixtureStoryResolver::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\Story\\FixtureStoryResolver";

    /// `new FixtureStoryResolver($fixtureStories, $groupedStories)`.
    #[must_use]
    pub const fn new(fixture_stories: PhpArray, grouped_stories: PhpArray) -> Self {
        Self {
            fixture_stories,
            grouped_stories,
        }
    }

    /// `resolve($fixtureOrGroupName)`: the story classes, by fixture
    /// name.
    ///
    /// # Errors
    ///
    /// `FixtureStoryNotFound`.
    pub fn resolve(&self, fixture_or_group_name: &str) -> Result<PhpArray, Thrown> {
        let name = Key::from(fixture_or_group_name);
        if let Some(story) = self.fixture_stories.get(&name) {
            let mut stories = PhpArray::new();
            stories.insert(name, story.clone());
            return Ok(stories);
        }

        match self.grouped_stories.get(&name) {
            Some(Value::Array(stories)) => Ok(stories.clone()),
            _ => Err(fixture_story_not_found(
                fixture_or_group_name,
                &self.available_fixture_names(),
                &self.available_group_names(),
            )),
        }
    }

    /// `hasAnyFixtures()`.
    #[must_use]
    pub fn has_any_fixtures(&self) -> bool {
        !self.fixture_stories.is_empty()
    }

    /// `hasFixture($name)`.
    #[must_use]
    pub fn has_fixture(&self, name: &str) -> bool {
        self.fixture_stories.contains_key(&Key::from(name))
    }

    /// `hasOnlyOneFixture()`.
    #[must_use]
    pub fn has_only_one_fixture(&self) -> bool {
        self.fixture_stories.len() == 1
    }

    /// `availableFixtureNames()`.
    #[must_use]
    pub fn available_fixture_names(&self) -> Vec<String> {
        keys(&self.fixture_stories)
    }

    /// `availableGroupNames()`.
    #[must_use]
    pub fn available_group_names(&self) -> Vec<String> {
        keys(&self.grouped_stories)
    }
}

/// `array_keys($array)`, as strings.
fn keys(array: &PhpArray) -> Vec<String> {
    array
        .iter()
        .map(|(key, _)| String::from_utf8_lossy(&key.bytes()).into_owned())
        .collect()
}

/// `FixtureStoryNotFound::forNameOrGroup($fixtureName,
/// $availableFixtures, $availableGroups)`.
fn fixture_story_not_found(
    fixture_name: &str,
    available_fixtures: &[String],
    available_groups: &[String],
) -> Thrown {
    let mut message = format!("Fixture story with name or group \"{fixture_name}\" not found.");

    if available_fixtures.is_empty() && available_groups.is_empty() {
        message.push_str(
            " No fixture stories are registered. Add #[AsFixture] attribute to your Story classes.",
        );
    }
    for (kind, names) in [
        ("fixtures", available_fixtures),
        ("groups", available_groups),
    ] {
        if !names.is_empty() {
            message = format!("{message} Available {kind}: {}.", names.join(", "));
        }
    }

    Thrown::new(
        "Zenstruck\\Foundry\\Story\\FixtureStoryNotFound",
        message,
        0,
    )
}

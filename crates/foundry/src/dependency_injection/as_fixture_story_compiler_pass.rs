//! Port of Zenstruck\Foundry\DependencyInjection\AsFixtureStoryCompilerPass:
//! the `#[AsFixture]` stories, by name and by group, for the fixture
//! story resolver.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry src/DependencyInjection/AsFixtureStoryCompilerPass.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};
use symfony_dependency_injection::compiler::CompilerPassInterface;
use symfony_dependency_injection::{ContainerBuilder, Error, Result};

/// `final class AsFixtureStoryCompilerPass implements CompilerPassInterface`.
#[derive(Debug, Clone, Copy, Default)]
pub struct AsFixtureStoryCompilerPass;

impl AsFixtureStoryCompilerPass {
    /// `AsFixtureStoryCompilerPass::class`.
    pub const CLASS: &'static str =
        "Zenstruck\\Foundry\\DependencyInjection\\AsFixtureStoryCompilerPass";
}

fn tag_value<'a>(tag: &'a Value, name: &str) -> Option<&'a Value> {
    tag.as_array().and_then(|t| t.get(&Key::from(name)))
}

impl CompilerPassInterface for AsFixtureStoryCompilerPass {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn process(&mut self, container: &mut ContainerBuilder) -> Result<()> {
        if !container.has(".zenstruck_foundry.story.fixture_resolver") {
            return Ok(());
        }

        let mut fixture_stories = PhpArray::new();
        let mut grouped_fixture_stories = PhpArray::new();
        let tagged = container.find_tagged_service_ids("foundry.story.fixture", false)?;
        for (id, tags) in tagged.iter() {
            if tags.len() != 1 {
                return Err(Error::logic(
                    "Tag \"foundry.story.fixture\" must be used only once per service.",
                ));
            }
            let tag = tags.values().next().unwrap_or(&Value::Null);

            let name_value = tag_value(tag, "name").cloned().unwrap_or(Value::Null);
            let name = Key::from_value(&name_value).unwrap_or_else(|| Key::from(""));
            let name_string = String::from_utf8_lossy(&name.bytes()).into_owned();

            if let Some(other) = fixture_stories.get(&name) {
                let other = other
                    .to_php_string()
                    .map(|s| s.to_string_lossy().into_owned());
                return Err(Error::logic(format!(
                    "Cannot use #[AsFixture] name \"{name_string}\" for service \"{id}\". This name is already used by service \"{}\".",
                    other.unwrap_or_default()
                )));
            }

            let story_class = container
                .find_definition(id)?
                .class()
                .map_or(Value::Null, Value::from);

            fixture_stories.insert(name.clone(), story_class.clone());

            let groups = tag_value(tag, "groups").cloned().unwrap_or(Value::Null);
            if !groups.is_truthy() {
                continue;
            }

            for group in groups.as_array().into_iter().flat_map(PhpArray::values) {
                let Some(group) = Key::from_value(group) else {
                    continue;
                };
                if !matches!(grouped_fixture_stories.get(&group), Some(Value::Array(_))) {
                    grouped_fixture_stories.insert(group.clone(), Value::Array(PhpArray::new()));
                }
                if let Some(Value::Array(stories)) = grouped_fixture_stories.get_mut(&group) {
                    stories.insert(name.clone(), story_class.clone());
                }
            }
        }

        let collision_names: Vec<String> = fixture_stories
            .keys()
            .filter(|name| grouped_fixture_stories.contains_key(name))
            .map(|name| String::from_utf8_lossy(&name.bytes()).into_owned())
            .collect();
        if !collision_names.is_empty() {
            let collision_names = collision_names.join("\", \"");
            return Err(Error::logic(format!(
                "Cannot use #[AsFixture] group(s) \"{collision_names}\", they collide with fixture names."
            )));
        }

        let resolver = container.find_definition(".zenstruck_foundry.story.fixture_resolver")?;
        resolver.set_argument("$fixtureStories", Value::Array(fixture_stories));
        resolver.set_argument("$groupedStories", Value::Array(grouped_fixture_stories));
        Ok(())
    }
}

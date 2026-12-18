//! Port of `Story` and `StoryRegistry`: loading a story once per test.
//!
//! A story class is a [`StoryClass`]: its name, and its constructor
//! without arguments (`new $class()`), which fails with PHP's
//! `ArgumentCountError` for a story that has dependencies (a story
//! service). Stories that are container services are not ported: the
//! registry has none, so a story with dependencies cannot be loaded.
//!
//! Not ported: the states and pools of a story (`addState()`,
//! `getPool()`, ...) and global stories.
//!
//! Upstream: zenstruck/foundry src/Story.php src/StoryRegistry.php

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fmt;

use php_value::Thrown;

use crate::configuration::Configuration;

/// A story class.
#[derive(Clone, Copy)]
pub struct StoryClass {
    /// `static::class`.
    pub name: &'static str,
    /// `new $class()`.
    pub new: fn() -> Result<Box<dyn Story>, Thrown>,
}

impl fmt::Debug for StoryClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StoryClass")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

/// `Zenstruck\Foundry\Story`.
pub trait Story {
    /// `build()`.
    ///
    /// # Errors
    ///
    /// What the story throws.
    fn build(&mut self) -> Result<(), Thrown>;
}

impl StoryClass {
    /// `Story::load()`: the class's story, built once per test.
    ///
    /// # Errors
    ///
    /// `FoundryNotBooted`, a `RuntimeException` for a story with
    /// dependencies, or what building the story throws.
    pub fn load(self) -> Result<(), Thrown> {
        Configuration::instance()?.stories.load(self)
    }
}

thread_local! {
    /// `StoryRegistry::$instances`: the classes of the built stories.
    static INSTANCES: RefCell<BTreeSet<&'static str>> = const { RefCell::new(BTreeSet::new()) };
}

/// `Zenstruck\Foundry\StoryRegistry`.
#[derive(Debug, Clone, Default)]
pub struct StoryRegistry {
    bundle_enabled: bool,
}

impl StoryRegistry {
    /// `new StoryRegistry([], [], $bundleEnabled)`.
    #[must_use]
    pub const fn new(bundle_enabled: bool) -> Self {
        Self { bundle_enabled }
    }

    /// `load($class)`.
    ///
    /// # Errors
    ///
    /// A `RuntimeException` for a story with dependencies, or what
    /// building the story throws.
    pub fn load(&self, class: StoryClass) -> Result<(), Thrown> {
        if INSTANCES.with_borrow(|instances| instances.contains(class.name)) {
            return Ok(());
        }

        let mut story = self.get_or_create_story(class)?;
        story.build()?;
        INSTANCES.with_borrow_mut(|instances| instances.insert(class.name));
        Ok(())
    }

    /// `StoryRegistry::reset()`.
    pub fn reset() {
        INSTANCES.with_borrow_mut(BTreeSet::clear);
    }

    /// `getOrCreateStory($class)`.
    fn get_or_create_story(&self, class: StoryClass) -> Result<Box<dyn Story>, Thrown> {
        match (class.new)() {
            Err(e) if e.class == "ArgumentCountError" => {
                let message = if self.bundle_enabled {
                    format!(
                        "Story \"{}\" has dependencies, so it must be a service tagged with \"foundry.story\". Register it as a service with autoconfiguration enabled, or add the tag yourself.",
                        class.name
                    )
                } else {
                    "Stories with dependencies (Story services) cannot be used without the foundry bundle.".to_owned()
                };
                let mut thrown = Thrown::new("RuntimeException", message, 0);
                thrown.previous = Some(Box::new(e));
                Err(thrown)
            }
            other => other,
        }
    }
}

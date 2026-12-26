//! Port of `Story` and `StoryRegistry`: loading a story once per test,
//! its states and its pools.
//!
//! A story class is a [`StoryClass`]: its name, and its constructor
//! without arguments (`new $class()`), which fails with PHP's
//! `ArgumentCountError` for a story that has dependencies (a story
//! service). Its `build()` is [`Story::build`], which gets the loaded
//! story ([`StoryObject`], `$this`) to add states and pools to. The
//! static methods of a story class (`load()`, `get()`, `getPool()`,
//! `getRandom()`, ...) are [`StoryClass`]'s; `__callStatic()` and
//! `__call()` are `get()` and [`StoryObject::get_state`].
//!
//! Story services (tagged `foundry.story`) are the [`Story`]s the
//! container made: the registry takes them instead of `new $class()`.
//!
//! Code that names a story class by a string (`$class::load()`: the
//! fixture stories, the global state) finds it among the declared ones:
//! [`StoryClass::declare()`] is the autoloading of the class.
//!
//! Not ported: the `StateAddedToStory` event.
//!
//! Upstream: zenstruck/foundry src/Story.php src/StoryRegistry.php

#![expect(
    clippy::disallowed_types,
    reason = "a loaded story is shared by the registry and its users (Rc, per thread as PHP's static registry is per process); story services by the container (Arc)"
)]

pub mod fixture_story_resolver;

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value, random};

use crate::configuration::Configuration;
use crate::factory::{Attributes, Factory};
use crate::factory_collection::FactoryCollection;

/// `Story::class`.
pub const STORY: &str = "Zenstruck\\Foundry\\Story";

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

/// `Zenstruck\Foundry\Story`: what a subclass gives.
pub trait Story: Send + Sync {
    /// `build()`: `story` is the loaded story (`$this`), to add states
    /// and pools to.
    ///
    /// # Errors
    ///
    /// What the story throws.
    fn build(&self, story: &StoryObject) -> Result<(), Thrown>;
}

/// A loaded story: `$this` of a `Story`, with its states and pools.
#[derive(Debug)]
pub struct StoryObject {
    class: &'static str,
    /// `$state`.
    state: RefCell<PhpArray>,
    /// `$pools`: in insertion order.
    pools: RefCell<Vec<(String, Vec<Value>)>>,
}

impl StoryObject {
    fn new(class: &'static str) -> Self {
        Self {
            class,
            state: RefCell::new(PhpArray::new()),
            pools: RefCell::new(Vec::new()),
        }
    }

    /// `static::class`.
    #[must_use]
    pub const fn class(&self) -> &'static str {
        self.class
    }

    /// `addState($name, $value, $pool)`.
    ///
    /// # Errors
    ///
    /// What creating the factory `$value` is throws.
    pub fn add_state(&self, name: &str, value: Value, pool: Option<&str>) -> Result<&Self, Thrown> {
        let value = normalize_factory(value)?;

        self.state.borrow_mut().insert(name, value.clone());

        if let Some(pool) = pool.filter(|pool| !pool.is_empty()) {
            self.add_to_pool(pool, value)?;
        }

        Ok(self)
    }

    /// `getState($name)` (and `__call($name)`).
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` for a state that was not added.
    pub fn get_state(&self, name: &str) -> Result<Value, Thrown> {
        let value = self.state.borrow().get(&Key::from(name)).cloned();
        let Some(value) = value else {
            return Err(Thrown::new(
                "InvalidArgumentException",
                format!(
                    "\"{name}\" was not registered. Did you forget to call \"{}::addState()\"?",
                    self.class
                ),
                0,
            ));
        };

        normalize_state(value)
    }

    /// `addToPool($pool, $value)`.
    ///
    /// # Errors
    ///
    /// What creating the factories of `$value` throws.
    pub fn add_to_pool(&self, pool: &str, value: Value) -> Result<&Self, Thrown> {
        let value = match FactoryCollection::of(&value) {
            Some(collection) => Value::Array(PhpArray::list(
                collection.clone().create(Attributes::default())?,
            )),
            None => value,
        };

        let items: Vec<Value> = match value {
            Value::Array(array) => array.values().cloned().collect(),
            value => vec![value],
        };

        for item in items {
            let item = normalize_factory(item)?;
            let mut pools = self.pools.borrow_mut();
            if let Some((_, values)) = pools.iter_mut().find(|(name, _)| name == pool) {
                values.push(item);
            } else {
                pools.push((pool.to_owned(), vec![item]));
            }
        }

        Ok(self)
    }

    /// The items of a pool, as `getPool()` normalizes them.
    fn pool(&self, pool: &str) -> Result<Vec<Value>, Thrown> {
        let values = self
            .pools
            .borrow()
            .iter()
            .find(|(name, _)| name == pool)
            .map_or_else(Vec::new, |(_, values)| values.clone());
        values.into_iter().map(normalize_state).collect()
    }
}

/// `normalizeFactory($value)`.
fn normalize_factory(value: Value) -> Result<Value, Thrown> {
    if let Some(factory) = Factory::of(&value) {
        return factory.create(Attributes::default());
    }
    Ok(value)
}

/// `normalizeState($value)`: stories (especially global ones) can outlive
/// the object manager their states were created with: swap detached
/// objects for an instance managed by the current object manager, so
/// tests never receive stale objects.
fn normalize_state(value: Value) -> Result<Value, Thrown> {
    let configuration = Configuration::instance()?;
    if !configuration.is_persistence_available() {
        return Ok(value);
    }

    match value {
        Value::Array(array) => {
            let mut normalized = PhpArray::new();
            for (key, item) in array.iter() {
                normalized.insert(key.clone(), normalize_state(item.clone())?);
            }
            Ok(Value::Array(normalized))
        }
        Value::Object(object) => Ok(Value::Object(reattach(&configuration, object)?)),
        value => Ok(value),
    }
}

/// `persistence()->reattach($object)`, the object itself on
/// `PersistenceNotAvailable`, `NoPersistenceStrategy` or
/// `RefreshObjectFailed`.
fn reattach(configuration: &Configuration, object: Object) -> Result<Object, Thrown> {
    match configuration
        .persistence()
        .and_then(|persistence| persistence.reattach(&object))
    {
        Ok(object) => Ok(object),
        Err(e)
            if matches!(
                e.class.as_str(),
                "Zenstruck\\Foundry\\Exception\\PersistenceNotAvailable"
                    | "Zenstruck\\Foundry\\Persistence\\Exception\\NoPersistenceStrategy"
                    | "Zenstruck\\Foundry\\Persistence\\Exception\\RefreshObjectFailed"
                    | "Zenstruck\\Foundry\\Persistence\\Exception\\ObjectHasUnsavedChanges"
                    | "Zenstruck\\Foundry\\Persistence\\Exception\\ObjectNoLongerExist"
            ) =>
        {
            Ok(object)
        }
        Err(e) => Err(e),
    }
}

/// The declared story classes.
static CLASSES: Mutex<Vec<StoryClass>> = Mutex::new(Vec::new());

/// [`CLASSES`], as a panic left them (PHP has no poisoning).
#[expect(clippy::disallowed_methods, reason = "PHP has no lock poisoning")]
fn declared_classes() -> MutexGuard<'static, Vec<StoryClass>> {
    CLASSES.lock().unwrap_or_else(PoisonError::into_inner)
}

impl StoryClass {
    /// Declares the class, so that [`Self::named()`] finds it. Declaring
    /// it again has no effect.
    pub fn declare(self) {
        let mut classes = declared_classes();
        if !classes.iter().any(|class| class.name == self.name) {
            classes.push(self);
        }
    }

    /// The declared class `$name`.
    ///
    /// # Errors
    ///
    /// PHP's `Error` for a class that is not declared.
    pub fn named(name: &str) -> Result<Self, Thrown> {
        let class = declared_classes()
            .iter()
            .find(|class| class.name.eq_ignore_ascii_case(name))
            .copied();
        class.ok_or_else(|| Thrown::new("Error", format!("Class \"{name}\" not found"), 0))
    }

    /// `Story::load()`: the class's story, built once per test.
    ///
    /// # Errors
    ///
    /// `FoundryNotBooted`, a `RuntimeException` for a story with
    /// dependencies, or what building the story throws.
    pub fn load(self) -> Result<Rc<StoryObject>, Thrown> {
        Configuration::instance()?.stories.load(self)
    }

    /// `Story::get($state)` (and `__callStatic($state)`).
    ///
    /// # Errors
    ///
    /// What [`Self::load()`] throws; an `InvalidArgumentException` for a
    /// state that was not added.
    pub fn get(self, state: &str) -> Result<Value, Thrown> {
        self.load()?.get_state(state)
    }

    /// `Story::getPool($pool)`.
    ///
    /// # Errors
    ///
    /// What [`Self::load()`] throws.
    pub fn get_pool(self, pool: &str) -> Result<Vec<Value>, Thrown> {
        self.load()?.pool(pool)
    }

    /// `Story::getRandom($pool)`.
    ///
    /// # Errors
    ///
    /// What [`Self::get_random_set()`] throws.
    pub fn get_random(self, pool: &str) -> Result<Value, Thrown> {
        Ok(self
            .get_random_set(pool, 1)?
            .into_iter()
            .next()
            .unwrap_or_default())
    }

    /// `Story::getRandomSet($pool, $number)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` for a number below 1, or what
    /// [`Self::get_random_range()`] throws.
    pub fn get_random_set(self, pool: &str, number: i64) -> Result<Vec<Value>, Thrown> {
        if number < 1 {
            return Err(Thrown::new(
                "InvalidArgumentException",
                format!("$number must be positive ({number} given)."),
                0,
            ));
        }

        self.get_random_range(pool, number, number)
    }

    /// `Story::getRandomRange($pool, $min, $max)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` for a wrong range, a
    /// `RuntimeException` when the pool has fewer than `max` items, or
    /// what [`Self::load()`] throws.
    pub fn get_random_range(self, pool: &str, min: i64, max: i64) -> Result<Vec<Value>, Thrown> {
        if min < 0 {
            return Err(Thrown::new(
                "InvalidArgumentException",
                format!("$min must be zero or greater ({min} given)."),
                0,
            ));
        }

        if max < min {
            return Err(Thrown::new(
                "InvalidArgumentException",
                format!("$max ({max}) cannot be less than $min ({min})."),
                0,
            ));
        }

        let mut values = self.get_pool(pool)?;

        random::shuffle(&mut values);

        let count = i64::try_from(values.len()).unwrap_or(i64::MAX);
        if count < max {
            return Err(Thrown::new(
                "RuntimeException",
                format!("At least {max} items must be in pool \"{pool}\" ({count} items found)."),
                0,
            ));
        }

        let length = random::mt_rand_range(min, max)
            .map_err(|message| Thrown::new("ValueError", message, 0))?;
        let length = usize::try_from(length).unwrap_or_default();
        values.truncate(length);
        Ok(values)
    }
}

/// The story services of the registry, read when it is used (a tagged
/// iterator): each with its class.
pub type StoryServices =
    Box<dyn Fn() -> Result<Vec<(String, Arc<dyn Story>)>, Thrown> + Send + Sync>;

/// A global story: `class-string<Story>|callable(): void`.
#[derive(Clone)]
pub enum GlobalStory {
    /// The name of a story class.
    Class(String),
    /// A callable.
    Callable(Arc<dyn Fn() -> Result<(), Thrown> + Send + Sync>),
}

impl fmt::Debug for GlobalStory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Class(class) => f.debug_tuple("Class").field(class).finish(),
            Self::Callable(_) => f.write_str("Callable"),
        }
    }
}

thread_local! {
    /// `StoryRegistry::$globalInstances`: the global stories, by class.
    static GLOBAL_INSTANCES: RefCell<HashMap<&'static str, Rc<StoryObject>>> = RefCell::new(HashMap::new());
    /// `StoryRegistry::$instances`: the loaded stories, by class.
    static INSTANCES: RefCell<HashMap<&'static str, Rc<StoryObject>>> = RefCell::new(HashMap::new());
}

/// `Zenstruck\Foundry\StoryRegistry`.
pub struct StoryRegistry {
    stories: StoryServices,
    global_stories: Vec<GlobalStory>,
    bundle_enabled: bool,
}

impl fmt::Debug for StoryRegistry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StoryRegistry")
            .field("bundle_enabled", &self.bundle_enabled)
            .finish_non_exhaustive()
    }
}

impl StoryRegistry {
    /// `StoryRegistry::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\StoryRegistry";

    /// `new StoryRegistry($stories, $globalStories, $bundleEnabled)`.
    #[must_use]
    pub fn new(
        stories: StoryServices,
        global_stories: Vec<GlobalStory>,
        bundle_enabled: bool,
    ) -> Self {
        Self {
            stories,
            global_stories,
            bundle_enabled,
        }
    }

    /// `new StoryRegistry([], [], $bundleEnabled)`.
    #[must_use]
    pub fn without_services(bundle_enabled: bool) -> Self {
        Self::new(Box::new(|| Ok(Vec::new())), Vec::new(), bundle_enabled)
    }

    /// `load($class)`.
    ///
    /// # Errors
    ///
    /// A `RuntimeException` for a story with dependencies, or what
    /// building the story throws.
    pub fn load(&self, class: StoryClass) -> Result<Rc<StoryObject>, Thrown> {
        // Global stories hold objects tied to the persistence layer they were built with:
        // when persistence is not available (ie: in a unit test), rebuild the story locally instead.
        if let Some(story) =
            GLOBAL_INSTANCES.with_borrow(|instances| instances.get(class.name).cloned())
            && Configuration::instance()?.is_persistence_available()
        {
            return Ok(story);
        }

        if let Some(story) = INSTANCES.with_borrow(|instances| instances.get(class.name).cloned()) {
            return Ok(story);
        }

        let story = self.get_or_create_story(class)?;
        let object = Rc::new(StoryObject::new(class.name));
        INSTANCES.with_borrow_mut(|instances| instances.insert(class.name, Rc::clone(&object)));
        story.build(&object)?;

        Ok(object)
    }

    /// `loadGlobalStories()`.
    ///
    /// # Errors
    ///
    /// What a global story throws.
    pub fn load_global_stories(&self) -> Result<(), Thrown> {
        GLOBAL_INSTANCES.with_borrow_mut(HashMap::clear);

        for story in &self.global_stories {
            match story {
                GlobalStory::Class(class) => {
                    self.load(StoryClass::named(class)?)?;
                }
                GlobalStory::Callable(story) => story()?,
            }
        }

        GLOBAL_INSTANCES.set(INSTANCES.take());
        Ok(())
    }

    /// `StoryRegistry::reset()`.
    pub fn reset() {
        INSTANCES.with_borrow_mut(HashMap::clear);
    }

    /// `getOrCreateStory($class)`.
    fn get_or_create_story(&self, class: StoryClass) -> Result<Arc<dyn Story>, Thrown> {
        if let Some((_, story)) = (self.stories)()?
            .into_iter()
            .find(|(name, _)| name == class.name)
        {
            return Ok(story);
        }

        match (class.new)() {
            Ok(story) => Ok(Arc::from(story)),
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
            Err(e) => Err(e),
        }
    }
}

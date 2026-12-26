//! Port of `Configuration`: Foundry's services, booted for a test.
//!
//! The static instance of the PHP class is per thread here: each Rust
//! test runs on its own thread, as each PHP test run is its own process.
//!
//! Upstream: zenstruck/foundry src/Configuration.php

#![expect(
    clippy::disallowed_types,
    reason = "the configuration is shared by the container and the factories (Arc), as PHP shares objects"
)]

use std::cell::RefCell;
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_fakerphp_faker::Generator;
use symfony_event_dispatcher::dependency_injection::dispatcher_of;
use symfony_event_dispatcher::{
    ContractsEventDispatcherInterface as EventDispatcherInterface, EventObject,
};

use crate::exception::{foundry_not_booted, persistence_disabled, persistence_not_available};
use crate::factory_registry::FactoryRegistryInterface;
use crate::faker_adapter::FakerAdapter;
use crate::in_memory::{InMemoryRepositoryRegistry, no_in_memory_repository_registry};
use crate::object::instantiator::InstantiatorCallable;
use crate::persistence::persisted_objects_tracker::PersistedObjectsTracker;
use crate::persistence::persistence_manager::PersistenceManager;
use crate::story::StoryRegistry;

/// `Zenstruck\Foundry\Configuration`.
#[expect(clippy::struct_excessive_bools, reason = "upstream's properties")]
pub struct Configuration {
    /// `$factories`.
    pub factories: Arc<dyn FactoryRegistryInterface>,
    /// `$fakerAdapter`.
    pub faker_adapter: Arc<FakerAdapter>,
    /// `$instantiator`.
    pub instantiator: InstantiatorCallable,
    /// `$stories`.
    pub stories: Arc<StoryRegistry>,
    persistence: Option<Arc<PersistenceManager>>,
    /// `$flushOnce`.
    pub flush_once: bool,
    in_memory_repository_registry: Option<Arc<InMemoryRepositoryRegistry>>,
    persisted_objects_tracker: Option<PersistedObjectsTracker>,
    enable_auto_refresh_with_lazy_objects: bool,
    event_dispatcher: Option<Value>,
    in_memory: AtomicBool,
    booted_for_data_provider: AtomicBool,
}

impl fmt::Debug for Configuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Configuration")
            .field("flush_once", &self.flush_once)
            .finish_non_exhaustive()
    }
}

/// `Configuration::$instance`: a configuration, or the closure that
/// gives it.
#[derive(Clone)]
pub enum Instance {
    /// A booted configuration.
    Configuration(Arc<Configuration>),
    /// `\Closure`: the configuration from the test's container.
    Closure(Arc<dyn Fn() -> Result<Arc<Configuration>, Thrown>>),
}

thread_local! {
    static INSTANCE: RefCell<Option<Instance>> = const { RefCell::new(None) };
}

impl Configuration {
    /// `Configuration::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\Configuration";

    /// `new Configuration($factories, $fakerAdapter, $instantiator,
    /// $stories, $persistence, $flushOnce, ..., $eventDispatcher)`.
    #[must_use]
    pub const fn new(
        factories: Arc<dyn FactoryRegistryInterface>,
        faker_adapter: Arc<FakerAdapter>,
        instantiator: InstantiatorCallable,
        stories: Arc<StoryRegistry>,
        persistence: Option<Arc<PersistenceManager>>,
        flush_once: bool,
        event_dispatcher: Option<Value>,
    ) -> Self {
        Self {
            factories,
            faker_adapter,
            instantiator,
            stories,
            persistence,
            flush_once,
            in_memory_repository_registry: None,
            persisted_objects_tracker: None,
            enable_auto_refresh_with_lazy_objects: false,
            event_dispatcher,
            in_memory: AtomicBool::new(false),
            booted_for_data_provider: AtomicBool::new(false),
        }
    }

    /// `$inMemoryRepositoryRegistry` of the constructor.
    #[must_use]
    pub fn with_in_memory_repository_registry(
        mut self,
        registry: Option<Arc<InMemoryRepositoryRegistry>>,
    ) -> Self {
        self.in_memory_repository_registry = registry;
        self
    }

    /// `$persistedObjectsTracker` and `$enableAutoRefreshWithLazyObjects`
    /// of the constructor.
    #[must_use]
    pub const fn with_auto_refresh(
        mut self,
        persisted_objects_tracker: Option<PersistedObjectsTracker>,
        enable_auto_refresh_with_lazy_objects: bool,
    ) -> Self {
        self.persisted_objects_tracker = persisted_objects_tracker;
        self.enable_auto_refresh_with_lazy_objects = enable_auto_refresh_with_lazy_objects;
        self
    }

    /// `$persistedObjectsTracker`.
    #[must_use]
    pub const fn persisted_objects_tracker(&self) -> Option<PersistedObjectsTracker> {
        self.persisted_objects_tracker
    }

    /// `$inMemoryRepositoryRegistry`.
    #[must_use]
    pub const fn in_memory_repository_registry(&self) -> Option<&Arc<InMemoryRepositoryRegistry>> {
        self.in_memory_repository_registry.as_ref()
    }

    /// `faker()`.
    #[must_use]
    pub fn faker(&self) -> Arc<Generator> {
        self.faker_adapter.faker()
    }

    /// `persistence()`.
    ///
    /// # Errors
    ///
    /// `PersistenceNotAvailable` without persistence managers.
    pub fn persistence(&self) -> Result<&Arc<PersistenceManager>, Thrown> {
        self.persistence.as_ref().ok_or_else(|| {
            persistence_not_available(
                "No persistence managers configured. Note: persistence cannot be used in unit tests.",
            )
        })
    }

    /// `isPersistenceAvailable()`.
    #[must_use]
    pub const fn is_persistence_available(&self) -> bool {
        self.persistence.is_some()
    }

    /// `isPersistenceEnabled()`.
    #[must_use]
    pub fn is_persistence_enabled(&self) -> bool {
        self.persistence
            .as_ref()
            .is_some_and(|persistence| persistence.is_enabled())
    }

    /// `assertPersistenceEnabled()`.
    ///
    /// # Errors
    ///
    /// `PersistenceDisabled` when persistence is not enabled.
    pub fn assert_persistence_enabled(&self) -> Result<(), Thrown> {
        if !self.is_persistence_enabled() {
            return Err(persistence_disabled(
                "Cannot get repository when persist is disabled (if in a unit test, you probably should not try to get the repository).",
            ));
        }
        Ok(())
    }

    /// `hasEventDispatcher()`.
    #[must_use]
    pub const fn has_event_dispatcher(&self) -> bool {
        self.event_dispatcher.is_some()
    }

    /// `eventDispatcher()`.
    ///
    /// # Errors
    ///
    /// A `RuntimeException` when no event dispatcher is configured.
    pub fn event_dispatcher(&self) -> Result<Arc<dyn EventDispatcherInterface>, Thrown> {
        self.event_dispatcher
            .as_ref()
            .and_then(dispatcher_of)
            .ok_or_else(|| Thrown::new("RuntimeException", "No event dispatcher configured.", 0))
    }

    /// `Configuration::instance()->eventDispatcher()->dispatch($event)`.
    ///
    /// # Errors
    ///
    /// What [`Self::instance()`], [`Self::event_dispatcher()`] or a
    /// listener throws.
    pub(crate) fn dispatch(event: &mut dyn EventObject) -> Result<(), Thrown> {
        Self::instance()?
            .event_dispatcher()?
            .dispatch(event, None)
            .map_err(|e| match e.downcast::<Thrown>() {
                Ok(thrown) => *thrown,
                Err(e) => Thrown::new("Error", e.to_string(), 0),
            })
    }

    /// `inADataProvider()`.
    #[must_use]
    pub fn in_a_data_provider(&self) -> bool {
        self.booted_for_data_provider.load(Ordering::Relaxed)
    }

    /// `enableInMemory()`.
    ///
    /// # Errors
    ///
    /// `CannotEnableInMemory` without a registry of repositories.
    pub fn enable_in_memory(&self) -> Result<(), Thrown> {
        if self.in_memory_repository_registry.is_none() {
            return Err(no_in_memory_repository_registry());
        }

        self.in_memory.store(true, Ordering::Relaxed);
        Ok(())
    }

    /// `isInMemoryEnabled()`.
    #[must_use]
    pub fn is_in_memory_enabled(&self) -> bool {
        self.in_memory.load(Ordering::Relaxed)
    }

    /// `Configuration::autoRefreshWithLazyObjectsIsEnabled()`.
    ///
    /// # Errors
    ///
    /// What the boot closure throws.
    pub fn auto_refresh_with_lazy_objects_is_enabled() -> Result<bool, Thrown> {
        Ok(Self::is_booted() && Self::instance()?.enable_auto_refresh_with_lazy_objects)
    }

    /// `Configuration::instance()`.
    ///
    /// # Errors
    ///
    /// `FoundryNotBooted`, or what the boot closure throws.
    pub fn instance() -> Result<Arc<Self>, Thrown> {
        let instance = INSTANCE
            .with_borrow(Clone::clone)
            .ok_or_else(foundry_not_booted)?;
        match instance {
            Instance::Configuration(configuration) => Ok(configuration),
            Instance::Closure(closure) => closure(),
        }
    }

    /// `Configuration::isBooted()`.
    #[must_use]
    pub fn is_booted() -> bool {
        INSTANCE.with_borrow(Option::is_some)
    }

    /// `Configuration::boot($configuration)`.
    pub fn boot(configuration: Instance) {
        INSTANCE.with_borrow_mut(|instance| *instance = Some(configuration));
    }

    /// `Configuration::bootForDataProvider($configuration)`: the closure
    /// runs now.
    ///
    /// # Errors
    ///
    /// What the closure throws.
    pub fn boot_for_data_provider(configuration: Instance) -> Result<(), Thrown> {
        let configuration = match configuration {
            Instance::Configuration(configuration) => configuration,
            Instance::Closure(closure) => closure()?,
        };
        configuration
            .booted_for_data_provider
            .store(true, Ordering::Relaxed);
        Self::boot(Instance::Configuration(configuration));
        Ok(())
    }

    /// `Configuration::shutdown()`.
    pub fn shutdown() {
        PersistedObjectsTracker::reset();
        StoryRegistry::reset();
        FakerAdapter::reset();
        INSTANCE.with_borrow_mut(|instance| *instance = None);
    }
}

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

use faker::Generator;
use php_value::{Thrown, Value};
use symfony_event_dispatcher::dependency_injection::dispatcher_of;
use symfony_event_dispatcher::{
    ContractsEventDispatcherInterface as EventDispatcherInterface, EventObject,
};

use crate::exception::{
    factories_trait_not_used, foundry_not_booted, persistence_disabled, persistence_not_available,
};
use crate::factory_registry::FactoryRegistryInterface;
use crate::faker_adapter::FakerAdapter;
use crate::in_memory::in_memory_repository_registry::InMemoryRepositoryRegistry;
use crate::in_memory::no_in_memory_repository_registry;
use crate::object::instantiator::InstantiatorCallable;
use crate::persistence::persisted_objects_tracker::PersistedObjectsTracker;
use crate::persistence::persistence_manager::PersistenceManager;
use crate::phpunit::foundry_extension::FoundryExtension;
use crate::story::StoryRegistry;

/// `$persistedObjectsTracker` and `$enableAutoRefreshWithLazyObjects`.
#[expect(clippy::struct_excessive_bools, reason = "upstream's two arguments")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AutoRefresh {
    /// Whether the container has the persisted objects tracker.
    pub has_tracker: bool,
    /// `$enableAutoRefreshWithLazyObjects`.
    pub enabled: bool,
}

/// `Zenstruck\Foundry\Configuration`.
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
    auto_refresh: AutoRefresh,
    event_dispatcher: Option<Value>,
    /// `$bootedForDataProvider`.
    booted_for_data_provider: AtomicBool,
    /// `$inMemory`.
    in_memory: AtomicBool,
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
    /// $stories, $persistence, $flushOnce, $inMemoryRepositoryRegistry,
    /// $persistedObjectsTracker, $enableAutoRefreshWithLazyObjects,
    /// $eventDispatcher)`.
    #[must_use]
    #[expect(clippy::too_many_arguments, reason = "upstream's constructor")]
    pub const fn new(
        factories: Arc<dyn FactoryRegistryInterface>,
        faker_adapter: Arc<FakerAdapter>,
        instantiator: InstantiatorCallable,
        stories: Arc<StoryRegistry>,
        persistence: Option<Arc<PersistenceManager>>,
        flush_once: bool,
        in_memory_repository_registry: Option<Arc<InMemoryRepositoryRegistry>>,
        auto_refresh: AutoRefresh,
        event_dispatcher: Option<Value>,
    ) -> Self {
        Self {
            factories,
            faker_adapter,
            instantiator,
            stories,
            persistence,
            flush_once,
            in_memory_repository_registry,
            auto_refresh,
            event_dispatcher,
            booted_for_data_provider: AtomicBool::new(false),
            in_memory: AtomicBool::new(false),
        }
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

    /// `$inMemoryRepositoryRegistry`.
    #[must_use]
    pub const fn in_memory_repository_registry(&self) -> Option<&Arc<InMemoryRepositoryRegistry>> {
        self.in_memory_repository_registry.as_ref()
    }

    /// `enableInMemory()`.
    ///
    /// # Errors
    ///
    /// `CannotEnableInMemory` without an in-memory repository registry.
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

    /// `Configuration::instance()`.
    ///
    /// # Errors
    ///
    /// `FoundryNotBooted`, or what the boot closure throws.
    pub fn instance() -> Result<Arc<Self>, Thrown> {
        let instance = INSTANCE
            .with_borrow(Clone::clone)
            .ok_or_else(foundry_not_booted)?;

        if !FoundryExtension::is_enabled() {
            factories_trait_not_used::throw_if_coming_from_kernel_test_case_without_factories_trait(
            );
        }

        match instance {
            Instance::Configuration(configuration) => Ok(configuration),
            Instance::Closure(closure) => closure(),
        }
    }

    /// `null !== $this->persistedObjectsTracker`.
    #[must_use]
    pub const fn has_persisted_objects_tracker(&self) -> bool {
        self.auto_refresh.has_tracker
    }

    /// `Configuration::autoRefreshWithLazyObjectsIsEnabled()`.
    ///
    /// # Errors
    ///
    /// What the boot closure throws.
    pub fn auto_refresh_with_lazy_objects_is_enabled() -> Result<bool, Thrown> {
        Ok(Self::is_booted() && Self::instance()?.auto_refresh.enabled)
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

    /// `Configuration::bootForDataProvider($configuration)`.
    ///
    /// # Errors
    ///
    /// What the boot closure throws.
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

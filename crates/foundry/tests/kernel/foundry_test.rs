//! The `Factories` and `ResetDatabase` traits of a `KernelTestCase`
//! ([`KernelTest`]), as PHPUnit runs their hooks.
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "Foundry's configuration closure and the test share the test case (Rc)"
)]

use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard};

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_zenstruck_foundry::in_memory::enable_in_memory;
use php2rs_zenstruck_foundry::orm::reset_database::schema_database_resetter::SchemaDatabaseResetter;
use php2rs_zenstruck_foundry::persistence::reset_database::resetter::BeforeEachTestResetter as _;
use php2rs_zenstruck_foundry::phpunit::{
    DataProviderTestCase, build_stories, data_provider, trigger_data_provider_persistence,
};
use php2rs_zenstruck_foundry::story::StoryClass;
use php2rs_zenstruck_foundry::test::factories::{boot_foundry, shutdown_foundry};
use php2rs_zenstruck_foundry::test::reset_database::{
    reset_database_before_each_test, reset_database_before_first_test,
};
use symfony_dependency_injection::container_interface::InvalidBehavior;
use symfony_dependency_injection::exception::Error as DiError;
use symfony_dotenv::Globals;
use symfony_framework_bundle::test::kernel_test_case::KernelTestCase;
use symfony_framework_bundle::test::test_container::TestContainer;
use symfony_framework_bundle::test::web_test_case::{SharedClient, WebTestCase};
use symfony_http_kernel::program;

use super::{Hooks, KERNEL_CLASS, Persistence, globals_with, kernel_test_case_in, one_at_a_time};
use crate::fixture;

/// `Zenstruck\Foundry\Configuration`'s service.
const CONFIGURATION: &str = ".zenstruck_foundry.configuration";

/// A container error as a thrown error.
pub fn thrown(e: &DiError) -> Thrown {
    Thrown::new(e.class(), e.message(), e.code())
}

/// A thrown error as a test failure.
pub fn fail(e: &Thrown) -> String {
    format!("{}: {}", e.class, e.message.to_string_lossy())
}

/// `getContainer()->get('.zenstruck_foundry.configuration')`, `None`
/// when the container has no such service.
fn configuration_service(case: &KernelTestCase<Hooks>) -> Result<Option<Value>, Thrown> {
    let container = case.get_container().map_err(|e| thrown(&e))?;
    let container = TestContainer::from_value(&container)
        .ok_or_else(|| Thrown::new("TypeError", "test.service_container", 0))?;
    if !container.has(CONFIGURATION).map_err(|e| thrown(&e))? {
        return Ok(None);
    }
    container
        .get(CONFIGURATION, InvalidBehavior::Exception)
        .map_err(|e| thrown(&e))
}

/// Which of Foundry's traits a test class uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Traits {
    /// Neither.
    None,
    /// `use ResetDatabase;`
    ResetDatabase,
    /// `use Factories;`
    Factories,
    /// `use Factories, ResetDatabase;`
    FactoriesAndResetDatabase,
    /// None, with Foundry's PHPUnit extension.
    Extension,
    /// `#[ResetDatabase]`, with Foundry's PHPUnit extension.
    ExtensionAndResetDatabase,
}

impl Traits {
    /// Whether the database is reset.
    const fn reset_database(self) -> bool {
        matches!(
            self,
            Self::ResetDatabase | Self::FactoriesAndResetDatabase | Self::ExtensionAndResetDatabase
        )
    }

    /// Whether Foundry is booted.
    const fn boot_foundry(self) -> bool {
        !matches!(self, Self::None | Self::ResetDatabase)
    }
}

/// A test class that extends `KernelTestCase`.
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is one attribute or hook of the class"
)]
pub struct TestClass {
    /// `static::class`.
    pub class: &'static str,
    /// Foundry's traits it uses.
    pub traits: Traits,
    /// `$_ENV`, `$_SERVER` and `getenv()`.
    pub globals: Arc<Mutex<Globals>>,
    /// The environment its `bootKernel()` override boots the kernel in.
    pub environment: Option<&'static str>,
    /// `getKernelClass()`.
    pub kernel_class: &'static str,
    /// Whether a `#[BeforeClass(10)]` hook boots the kernel before the
    /// database reset.
    pub boots_kernel_before_class: bool,
    /// `#[AsInMemoryTest]` (with the extension).
    pub in_memory: bool,
    /// `#[WithStory]` of the class, its parents and the method (with the
    /// extension).
    pub stories: Vec<StoryClass>,
}

impl TestClass {
    /// The class `class`, which uses `traits`, with MongoDB when it needs
    /// it (`RequiresMongo`, `#[RequiresEnvironmentVariable('MONGO_URL')]`),
    /// else with Doctrine ORM.
    pub fn new(class: &'static str, traits: Traits) -> Self {
        let requires_mongo = class.contains("\\Integration\\Mongo\\")
            || class.ends_with("\\DataProviderWithPersistentDocumentFactoryTest");
        Self::with_persistence(
            class,
            traits,
            if requires_mongo {
                Persistence::Mongo
            } else {
                Persistence::Orm
            },
        )
    }

    /// The class `class`, which uses `traits`, with the persistence layers
    /// `persistence`.
    pub fn with_persistence(class: &'static str, traits: Traits, persistence: Persistence) -> Self {
        Self {
            class,
            traits,
            globals: globals_with(persistence),
            environment: None,
            kernel_class: KERNEL_CLASS,
            boots_kernel_before_class: false,
            in_memory: false,
            stories: Vec::new(),
        }
    }

    fn test_case(&self) -> KernelTestCase<Hooks> {
        kernel_test_case_in(
            self.class,
            self.kernel_class,
            Arc::clone(&self.globals),
            self.environment,
        )
    }

    /// What `provider`, the data provider of the test `method`, gives: it
    /// runs before the test, on a kernel of its own.
    pub fn data_provider<T>(&self, method: &str, provider: impl FnOnce() -> T) -> T {
        let _one_at_a_time = one_at_a_time();
        Persistence::start(&self.globals);
        super::declare_orm_classes();
        fixture::register();
        program::declare(fixture::app::program());
        let case = self.test_case();
        data_provider(
            &format!("{}::{method}", self.class),
            &DataProviderTestCase::Kernel {
                configuration_service: &|| configuration_service(&case),
                ensure_kernel_shutdown: &|| {
                    case.ensure_kernel_shutdown()
                        .expect("ensureKernelShutdown()");
                },
            },
            self.in_memory,
            || Ok(provider()),
        )
        .unwrap_or_else(|e| panic!("{}", fail(&e)))
    }

    /// `ResetDatabase`: before the first test and before each test, each
    /// on a kernel of its own.
    fn reset_database(&self) {
        let reset = self.test_case();
        if self.boots_kernel_before_class {
            reset.boot_kernel(&PhpArray::new()).expect("bootKernel()");
        }
        reset_database_before_first_test(
            || configuration_service(&reset),
            || {
                reset
                    .ensure_kernel_shutdown()
                    .expect("ensureKernelShutdown()");
            },
        )
        .unwrap_or_else(|e| panic!("{}", fail(&e)));
        if self.in_memory {
            return;
        }
        if Persistence::of(&self.globals) == Persistence::Mongo {
            // PHP runs all tests of a process with the same databases. Here
            // a test with a relational database can come after this one: its
            // schema must then be made, so the first test is over for the
            // ORM's resetter too.
            // (An error comes when it is over already: there is no registry.)
            drop(
                SchemaDatabaseResetter::new(Value::Null, Vec::new(), Vec::new())
                    .reset_before_each_test(),
            );
        }
        let reset = self.test_case();
        reset_database_before_each_test(
            || configuration_service(&reset),
            || {
                reset
                    .ensure_kernel_shutdown()
                    .expect("ensureKernelShutdown()");
            },
        )
        .unwrap_or_else(|e| panic!("{}", fail(&e)));
    }
}

/// A running test of a `KernelTestCase` class: the database reset
/// (`#[BeforeClass]` and `#[Before]`) when the class uses
/// `ResetDatabase`, Foundry booted for the test case's container
/// (`#[Before]`) when it uses `Factories`; dropping it shuts Foundry and
/// the kernel down (`#[After]`, then `KernelTestCase::tearDown()`).
pub struct KernelTest {
    /// The test case (`self::getContainer()`, `self::bootKernel()`...).
    pub case: Rc<WebTestCase<Hooks>>,
    _one_at_a_time: MutexGuard<'static, ()>,
}

impl KernelTest {
    /// A test of the class `class`.
    pub fn new(class: &'static str, traits: Traits) -> Self {
        Self::start(&TestClass::new(class, traits))
    }

    /// A test of the class `class`, whose `bootKernel()` override boots
    /// the kernel in `environment`.
    pub fn in_environment(class: &'static str, traits: Traits, environment: &'static str) -> Self {
        Self::start(&TestClass {
            environment: Some(environment),
            ..TestClass::new(class, traits)
        })
    }

    /// A test of `class`.
    pub fn start(class: &TestClass) -> Self {
        let guard = one_at_a_time();
        Persistence::start(&class.globals);
        super::declare_orm_classes();
        fixture::register();
        program::declare(fixture::app::program());
        if class.traits.reset_database() {
            class.reset_database();
        }
        let test = Self {
            case: Rc::new(WebTestCase::new(class.test_case())),
            _one_at_a_time: guard,
        };
        if class.traits.boot_foundry() {
            test.boot_foundry();
        }
        if class.in_memory {
            enable_in_memory(class.class, true).unwrap_or_else(|e| panic!("{}", fail(&e)));
        }
        build_stories(class.class, true, &class.stories).unwrap_or_else(|e| panic!("{}", fail(&e)));
        test
    }

    /// A test of `class` with the arguments that its data provider gave.
    pub fn with_provided_data(class: &TestClass, provided_data: &Value) -> Self {
        let test = Self::start(class);
        trigger_data_provider_persistence(provided_data).unwrap_or_else(|e| panic!("{}", fail(&e)));
        test
    }

    /// `Configuration::boot()` with the test case's container.
    pub fn boot_foundry(&self) {
        let booted = Rc::clone(&self.case);
        boot_foundry(move || configuration_service(&booted));
    }

    /// `self::getContainer()->get($id)`.
    pub fn get(&self, id: &str) -> Value {
        self.case
            .with_test_container(|container| container.get(id, InvalidBehavior::Exception))
            .expect(id)
            .unwrap_or_default()
    }

    /// `self::createClient()`.
    pub fn create_client(&self) -> SharedClient {
        self.case
            .create_client(&PhpArray::new(), &PhpArray::new())
            .unwrap_or_else(|e| panic!("{}", fail(&thrown(&e))))
    }

    /// `self::ensureKernelShutdown()`.
    pub fn ensure_kernel_shutdown(&self) {
        self.case
            .ensure_kernel_shutdown()
            .expect("ensureKernelShutdown()");
    }
}

impl Drop for KernelTest {
    fn drop(&mut self) {
        shutdown_foundry();
        drop(self.case.tear_down());
    }
}

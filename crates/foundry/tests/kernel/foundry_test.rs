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

use foundry::test::factories::{boot_foundry, shutdown_foundry};
use foundry::test::reset_database::{
    BootedKernel, reset_database_before_each_test, reset_database_before_first_test,
};
use php_value::{PhpArray, Thrown, Value};
use symfony_dependency_injection::container_interface::InvalidBehavior;
use symfony_dependency_injection::exception::Error as DiError;
use symfony_dotenv::Globals;
use symfony_framework_bundle::test::kernel_test_case::KernelTestCase;
use symfony_framework_bundle::test::test_container::TestContainer;
use symfony_framework_bundle::test::web_test_case::{SharedClient, WebTestCase};

use super::timing::{self, Phase, Timer};
use super::{
    Hooks, KERNEL_CLASS, globals, globals_with_mongo, kernel_test_case_in, one_at_a_time,
};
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

/// The kernel `getContainer()` boots, with its configuration service.
fn booted_kernel(case: &KernelTestCase<Hooks>) -> Result<BootedKernel, Thrown> {
    let configuration = configuration_service(case)?;
    let kernel = case
        .kernel()
        .ok_or_else(|| Thrown::new("LogicException", "The kernel is not booted.", 0))?;
    Ok((kernel, configuration))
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
}

/// A test class that extends `KernelTestCase`.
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
}

impl TestClass {
    /// The class `class`, which uses `traits`.
    pub fn new(class: &'static str, traits: Traits) -> Self {
        Self {
            class,
            traits,
            globals: globals(),
            environment: None,
            kernel_class: KERNEL_CLASS,
            boots_kernel_before_class: false,
        }
    }

    /// The class `class`, which uses `traits` and `RequiresMongo` (call
    /// `requires_mongo!()` first).
    pub fn with_mongo(class: &'static str, traits: Traits) -> Self {
        Self {
            globals: globals_with_mongo(),
            ..Self::new(class, traits)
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

    /// `ResetDatabase`: before the first test and before each test, each
    /// on a kernel of its own.
    fn reset_database(&self) {
        let reset = self.test_case();
        if self.boots_kernel_before_class {
            reset.boot_kernel(&PhpArray::new()).expect("bootKernel()");
        }
        reset_database_before_first_test(
            || booted_kernel(&reset),
            || {
                reset
                    .ensure_kernel_shutdown()
                    .expect("ensureKernelShutdown()");
            },
        )
        .unwrap_or_else(|e| panic!("{}", fail(&e)));
        let reset = self.test_case();
        reset_database_before_each_test(
            || booted_kernel(&reset),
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
    /// The test case (`self::getContainer()`, `self::bootKernel()`...),
    /// with what `WebTestCase` adds to `KernelTestCase`.
    pub case: Rc<WebTestCase<Hooks>>,
    time: Timer,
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
        let time = timing::start(Phase::Test);
        super::declare_fixture_classes();
        fixture::register();
        if matches!(
            class.traits,
            Traits::ResetDatabase | Traits::FactoriesAndResetDatabase
        ) {
            let reset = timing::start(Phase::ResetDatabase);
            class.reset_database();
            reset.stop();
        }
        let test = Self {
            case: Rc::new(WebTestCase::new(class.test_case())),
            time,
            _one_at_a_time: guard,
        };
        if matches!(
            class.traits,
            Traits::Factories | Traits::FactoriesAndResetDatabase
        ) {
            test.boot_foundry();
        }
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
            .expect("createClient()")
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
        self.time.stop();
        timing::report();
    }
}

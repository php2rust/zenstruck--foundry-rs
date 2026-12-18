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
    reset_database_before_each_test, reset_database_before_first_test,
};
use php_value::{PhpArray, Thrown, Value};
use symfony_dependency_injection::container_interface::InvalidBehavior;
use symfony_dependency_injection::exception::Error as DiError;
use symfony_dotenv::Globals;
use symfony_framework_bundle::test::kernel_test_case::KernelTestCase;
use symfony_framework_bundle::test::test_container::TestContainer;

use super::{Hooks, globals, kernel_test_case_with, one_at_a_time};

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
    /// `use Factories;`
    Factories,
    /// `use Factories, ResetDatabase;`
    FactoriesAndResetDatabase,
}

/// A running test of a `KernelTestCase` class: the database reset
/// (`#[BeforeClass]` and `#[Before]`) when the class uses
/// `ResetDatabase`, Foundry booted for the test case's container
/// (`#[Before]`); dropping it shuts Foundry and the kernel down
/// (`#[After]`, then `KernelTestCase::tearDown()`).
pub struct KernelTest {
    /// The test case (`self::getContainer()`, `self::bootKernel()`...).
    pub case: Rc<KernelTestCase<Hooks>>,
    _one_at_a_time: MutexGuard<'static, ()>,
}

impl KernelTest {
    /// A test of the class `class`.
    pub fn new(class: &'static str, traits: Traits) -> Self {
        Self::with_globals(class, traits, globals())
    }

    /// A test of the class `class`, with `globals` (`$_ENV`, `$_SERVER`
    /// and `getenv()`).
    pub fn with_globals(class: &'static str, traits: Traits, globals: Arc<Mutex<Globals>>) -> Self {
        let guard = one_at_a_time();
        super::declare_orm_classes();
        crate::fixture::register();
        if traits == Traits::FactoriesAndResetDatabase {
            reset_database(class, &globals);
        }
        let case = Rc::new(kernel_test_case_with(class, globals));
        let booted = Rc::clone(&case);
        boot_foundry(move || configuration_service(&booted));
        Self {
            case,
            _one_at_a_time: guard,
        }
    }

    /// `self::getContainer()->get($id)`.
    pub fn service(&self, id: &str) -> Value {
        let container = self.case.get_container().expect("getContainer()");
        let container = TestContainer::from_value(&container).expect("test.service_container");
        container
            .get(id, InvalidBehavior::Exception)
            .unwrap_or_else(|e| panic!("get({id}): {e}"))
            .unwrap_or_default()
    }

    /// `self::ensureKernelShutdown()`.
    pub fn ensure_kernel_shutdown(&self) {
        self.case
            .ensure_kernel_shutdown()
            .expect("ensureKernelShutdown()");
    }

    /// `self::bootKernel($options)`.
    pub fn boot_kernel(&self, options: &PhpArray) {
        self.case.boot_kernel(options).expect("bootKernel()");
    }
}

impl Drop for KernelTest {
    fn drop(&mut self) {
        shutdown_foundry();
        drop(self.case.tear_down());
    }
}

/// `ResetDatabase`: before the first test and before each test, each on
/// a kernel of its own.
fn reset_database(class: &'static str, globals: &Arc<Mutex<Globals>>) {
    let reset = kernel_test_case_with(class, Arc::clone(globals));
    reset_database_before_first_test(
        || configuration_service(&reset),
        || {
            reset
                .ensure_kernel_shutdown()
                .expect("ensureKernelShutdown()");
        },
    )
    .unwrap_or_else(|e| panic!("{}", fail(&e)));
    let reset = kernel_test_case_with(class, Arc::clone(globals));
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

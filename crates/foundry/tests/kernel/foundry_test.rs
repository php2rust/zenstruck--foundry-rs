//! The `Factories` and `ResetDatabase` traits of a `KernelTestCase`
//! ([`KernelTest`]), as PHPUnit runs their hooks, and Foundry's PHPUnit
//! extension ([`TestClass::with_extension()`], [`UnitTest`]), as PHPUnit
//! emits its events.
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "Foundry's configuration closure and the test share the test case (Rc)"
)]

use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard};

use foundry::exception::factories_trait_not_used::{
    KernelTestCaseClass, set_running_kernel_test_case,
};
use foundry::factory::Factory;
use foundry::persistence::reset_database::reset_database_manager::ResetDatabaseManager;
use foundry::phpunit::foundry_extension::FoundryExtension;
use foundry::phpunit::{Attribute, KernelTestCaseHelper, TestMethod};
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
use symfony_http_kernel::kernel::KernelInterface;

use super::timing::{self, Phase, Timer};
use super::{Hooks, KERNEL_CLASS, globals, globals_with_mongo, kernel_test_case_in, one_at_a_time};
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

/// `KernelTestCaseHelper` of a test case.
struct Helper(Rc<WebTestCase<Hooks>>);

impl KernelTestCaseHelper for Helper {
    fn configuration(&self) -> Result<Option<Value>, Thrown> {
        configuration_service(&self.0)
    }

    fn boot_kernel(&self) -> Result<Arc<dyn KernelInterface>, Thrown> {
        self.0.boot_kernel(&PhpArray::new()).map_err(|e| thrown(&e))
    }

    fn ensure_kernel_shutdown(&self) -> Result<(), Thrown> {
        // It also sets `static::$class` and `static::$kernel` to null, as
        // `KernelTestCase::tearDown()` does.
        self.0.tear_down().map_err(|e| thrown(&e))
    }
}

/// The arguments a data set gives a test.
pub trait ProvidedData {
    /// The arguments that are PHP values.
    fn values(&self) -> Vec<Value>;
}

impl ProvidedData for Vec<Value> {
    fn values(&self) -> Vec<Value> {
        self.clone()
    }
}

/// A factory: Foundry does not look into it.
impl ProvidedData for Factory {
    fn values(&self) -> Vec<Value> {
        Vec::new()
    }
}

/// `$e ?? null`, for an exception.
impl ProvidedData for Option<Thrown> {
    fn values(&self) -> Vec<Value> {
        Vec::new()
    }
}

/// A test whose events Foundry's extension gets.
struct ExtensionTest {
    extension: FoundryExtension,
    method: TestMethod,
}

impl ExtensionTest {
    /// The test `method` of the class `class`.
    fn new(
        class: &str,
        method: &str,
        kernel_test_case: Option<Rc<dyn KernelTestCaseHelper>>,
        attributes: Vec<Attribute>,
    ) -> Self {
        Self {
            extension: FoundryExtension::bootstrap(false),
            method: TestMethod {
                class_name: class.to_owned(),
                method_name: method.to_owned(),
                data_set_name: None,
                kernel_test_case,
                attributes,
            },
        }
    }

    /// The data set `data_set` of `#[DataProvider($provider)]`.
    fn data_set<T>(&mut self, data_set: usize, provider: impl FnOnce() -> Vec<T>) -> T {
        self.extension
            .data_provider_method_called(&self.method)
            .unwrap_or_else(|e| panic!("{}", fail(&e)));
        let mut data_sets = provider();
        self.extension
            .data_provider_method_finished(&self.method)
            .unwrap_or_else(|e| panic!("{}", fail(&e)));
        self.method.data_set_name = Some(data_set.to_string());
        data_sets.swap_remove(data_set)
    }

    /// The events before `setUp()`, and the class's `#[BeforeClass]` hook
    /// `before_class`.
    fn prepare(&self, before_class: impl FnOnce()) -> Result<(), Thrown> {
        self.extension.test_suite_started(&self.method)?;
        before_class();
        self.extension.preparation_started(&self.method)
    }

    /// The event after `setUp()`.
    fn prepared(&self, data: &[Value]) {
        self.extension
            .prepared(&self.method, data)
            .unwrap_or_else(|e| panic!("{}", fail(&e)));
    }
}

/// A test of a class that extends PHPUnit's `TestCase`, not
/// `KernelTestCase`, with Foundry's extension.
pub struct UnitTest(ExtensionTest);

impl UnitTest {
    fn new(class: &str, method: &str) -> Self {
        fixture::register();
        Self(ExtensionTest::new(class, method, None, Vec::new()))
    }

    fn prepare(self, data: &[Value]) -> Self {
        self.0
            .prepare(|| ())
            .unwrap_or_else(|e| panic!("{}", fail(&e)));
        self.0.prepared(data);
        self
    }

    /// The test `method` of `class`.
    pub fn start(class: &str, method: &str) -> Self {
        Self::new(class, method).prepare(&[])
    }

    /// The test `method` of `class`, with the data set `data_set` of
    /// `provider`.
    pub fn with_data<T: ProvidedData>(
        class: &str,
        method: &str,
        data_set: usize,
        provider: impl FnOnce() -> Vec<T>,
    ) -> (Self, T) {
        let mut test = Self::new(class, method);
        let data = test.0.data_set(data_set, provider);
        (test.prepare(&data.values()), data)
    }
}

impl Drop for UnitTest {
    fn drop(&mut self) {
        self.0.extension.finished();
    }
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
    /// With Foundry's extension, its attributes on the class and its
    /// parents.
    pub extension: Option<Vec<Attribute>>,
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
            extension: None,
        }
    }

    /// The class `class`, with Foundry's extension and `attributes`.
    pub fn with_extension(class: &'static str, attributes: Vec<Attribute>) -> Self {
        Self {
            extension: Some(attributes),
            ..Self::new(class, Traits::None)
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
    extension: Option<ExtensionTest>,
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
        if class.extension.is_some() {
            let test = Self::set_up(class, "test", &[]);
            test.prepared();
            return test;
        }
        let test = Self::declare(class);
        if matches!(
            class.traits,
            Traits::ResetDatabase | Traits::FactoriesAndResetDatabase
        ) {
            let reset = timing::start(Phase::ResetDatabase);
            class.reset_database();
            reset.stop();
        }
        if matches!(
            class.traits,
            Traits::Factories | Traits::FactoriesAndResetDatabase
        ) {
            test.boot_foundry();
        }
        test
    }

    /// The test case of `class`, before any hook.
    fn declare(class: &TestClass) -> Self {
        let guard = one_at_a_time();
        let time = timing::start(Phase::Test);
        super::declare_fixture_classes();
        fixture::register();
        set_running_kernel_test_case(Some(KernelTestCaseClass {
            class: class.class.to_owned(),
            has_factories_trait: matches!(
                class.traits,
                Traits::Factories | Traits::FactoriesAndResetDatabase
            ),
        }));
        Self {
            case: Rc::new(WebTestCase::new(class.test_case())),
            extension: None,
            time,
            _one_at_a_time: guard,
        }
    }

    /// The same with Foundry's extension, for the test `method` with
    /// `attributes`.
    fn extension(class: &TestClass, method: &str, attributes: &[Attribute]) -> Self {
        let mut test = Self::declare(class);
        let mut all = class.extension.clone().unwrap_or_default();
        all.extend_from_slice(attributes);
        if !ResetDatabaseManager::database_has_been_reset_before_first_test()
            && all
                .iter()
                .any(|attribute| matches!(attribute, Attribute::ResetDatabase))
        {
            test.warm_up();
        }
        test.extension = Some(ExtensionTest::new(
            class.class,
            method,
            Some(Rc::new(Helper(Rc::clone(&test.case)))),
            all,
        ));
        test
    }

    /// Boots the kernel once, so that its container is in the cache. The
    /// extension's first database reset fails on a cold cache, in PHP too
    /// (`The "kernel" service is synthetic`): `bootKernel()` reboots the
    /// kernel after the warm-up, and Foundry keeps the configuration of the
    /// first container, which was reset.
    fn warm_up(&self) {
        self.case
            .boot_kernel(&PhpArray::new())
            .expect("bootKernel()");
        self.case.tear_down().expect("tearDown()");
        shutdown_foundry();
    }

    /// PHPUnit's events and hooks before `setUp()`.
    fn prepare(self, class: &TestClass) -> Self {
        if let Some(extension) = &self.extension {
            let reset = timing::start(Phase::ResetDatabase);
            let result = extension.prepare(|| {
                if class.boots_kernel_before_class {
                    self.case
                        .boot_kernel(&PhpArray::new())
                        .expect("bootKernel()");
                }
            });
            reset.stop();
            result.unwrap_or_else(|e| panic!("{}", fail(&e)));
        }
        self
    }

    /// The test `method` (with `attributes`) of a class with Foundry's
    /// extension, where PHPUnit calls `setUp()`: call
    /// [`Self::prepared()`] after it.
    pub fn set_up(class: &TestClass, method: &str, attributes: &[Attribute]) -> Self {
        Self::extension(class, method, attributes).prepare(class)
    }

    /// The test `method` (with `attributes`) of a class with Foundry's
    /// extension.
    pub fn method(class: &TestClass, method: &str, attributes: &[Attribute]) -> Self {
        let test = Self::set_up(class, method, attributes);
        test.prepared();
        test
    }

    /// The test is prepared: `setUp()` ran.
    pub fn prepared(&self) {
        if let Some(extension) = &self.extension {
            extension.prepared(&[]);
        }
    }

    /// The test `method` (with `attributes`) of a class with Foundry's
    /// extension, with the data set `data_set` of `provider`.
    #[expect(
        clippy::significant_drop_tightening,
        reason = "the caller gets the running test"
    )]
    pub fn with_data<T: ProvidedData>(
        class: &TestClass,
        method: &str,
        attributes: &[Attribute],
        data_set: usize,
        provider: impl FnOnce() -> Vec<T>,
    ) -> (Self, T) {
        let mut test = Self::extension(class, method, attributes);
        let data = test
            .extension
            .as_mut()
            .expect("the extension")
            .data_set(data_set, provider);
        let test = test.prepare(class);
        if let Some(extension) = &test.extension {
            extension.prepared(&data.values());
        }
        (test, data)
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
        if let Some(extension) = &self.extension {
            drop(self.case.tear_down());
            extension.extension.finished();
        } else {
            shutdown_foundry();
            drop(self.case.tear_down());
        }
        set_running_kernel_test_case(None);
        self.time.stop();
        timing::report();
    }
}

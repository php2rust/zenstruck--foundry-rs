//! The `Zenstruck\Foundry\PHPUnit` namespace: what Foundry does around
//! each test when its PHPUnit extension is enabled.
//!
//! PHPUnit emits the events and the extension's subscribers reflect the
//! test's class. A Rust test's harness calls
//! [`FoundryExtension`](foundry_extension::FoundryExtension)'s method for
//! each event, with the [`TestMethod`] that says what the class and its
//! attributes are.
//!
//! Upstream: zenstruck/foundry src/Attribute/ResetDatabase.php src/Attribute/WithStory.php src/InMemory/AsInMemoryTest.php src/PHPUnit/KernelTestCaseHelper.php

#![expect(
    clippy::disallowed_types,
    reason = "the kernel (Arc) and the test case (Rc) are shared objects, as PHP shares objects"
)]

pub mod data_provider;
pub mod foundry_extension;
pub mod reset_database;

use std::fmt;
use std::rc::Rc;
use std::sync::Arc;

use php_value::{Thrown, Value};
use symfony_http_kernel::kernel::KernelInterface;

use crate::configuration::Instance;
use crate::exception::logic;
use crate::services::configuration_of;
use crate::story::StoryClass;

/// `KernelTestCaseHelper`, for a test class that extends
/// `KernelTestCase`: its protected static methods.
pub trait KernelTestCaseHelper {
    /// `getContainer()->get('.zenstruck_foundry.configuration')`, `None`
    /// when the container has no such service.
    ///
    /// # Errors
    ///
    /// What booting the kernel or making the service throws.
    fn configuration(&self) -> Result<Option<Value>, Thrown>;

    /// `bootKernel()`.
    ///
    /// # Errors
    ///
    /// What booting the kernel throws.
    fn boot_kernel(&self) -> Result<Arc<dyn KernelInterface>, Thrown>;

    /// `ensureKernelShutdown()`.
    ///
    /// # Errors
    ///
    /// What shutting the kernel down throws.
    fn ensure_kernel_shutdown(&self) -> Result<(), Thrown>;
}

/// An attribute of Foundry's on a test class, one of its parents, or a
/// test method.
#[derive(Debug, Clone, Copy)]
pub enum Attribute {
    /// `#[ResetDatabase]` (of a class).
    ResetDatabase,
    /// `#[WithStory($story)]`.
    WithStory(StoryClass),
    /// `#[AsInMemoryTest]`.
    AsInMemoryTest,
}

/// `PHPUnit\Event\Code\TestMethod`, with what the extension reads from the
/// class.
#[derive(Clone)]
pub struct TestMethod {
    /// `className()`.
    pub class_name: String,
    /// `methodName()`.
    pub method_name: String,
    /// The name of the data set, for a test with a data provider.
    pub data_set_name: Option<String>,
    /// The test class's `KernelTestCase`, `None` when it does not extend
    /// it.
    pub kernel_test_case: Option<Rc<dyn KernelTestCaseHelper>>,
    /// The attributes of the class and its parents, then of the method.
    pub attributes: Vec<Attribute>,
}

impl fmt::Debug for TestMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TestMethod")
            .field("id", &self.id())
            .field("attributes", &self.attributes)
            .finish_non_exhaustive()
    }
}

impl TestMethod {
    /// `id()`.
    #[must_use]
    pub fn id(&self) -> String {
        let name = self.name();
        self.data_set_name
            .as_ref()
            .map_or_else(|| name.clone(), |data_set| format!("{name}#{data_set}"))
    }

    /// `"{$className}::{$methodName}"`.
    fn name(&self) -> String {
        format!("{}::{}", self.class_name, self.method_name)
    }

    /// `AttributeReader::classOrParentsHasAttribute($class,
    /// ResetDatabase::class)`.
    fn has_reset_database_attribute(&self) -> bool {
        self.attributes
            .iter()
            .any(|attribute| matches!(attribute, Attribute::ResetDatabase))
    }

    /// `AsInMemoryTest::shouldEnableInMemory($class, $method)`.
    fn should_enable_in_memory(&self) -> bool {
        self.attributes
            .iter()
            .any(|attribute| matches!(attribute, Attribute::AsInMemoryTest))
    }

    /// The stories of the `#[WithStory]` attributes.
    fn stories(&self) -> impl Iterator<Item = StoryClass> + '_ {
        self.attributes
            .iter()
            .filter_map(|attribute| match attribute {
                Attribute::WithStory(story) => Some(*story),
                _ => None,
            })
    }
}

/// The closure the subscribers boot Foundry with for a kernel test case.
#[expect(
    clippy::arc_with_non_send_sync,
    reason = "the configuration is per thread, as the test case is"
)]
fn container_configuration(kernel_test_case: Rc<dyn KernelTestCaseHelper>) -> Instance {
    Instance::Closure(Arc::new(move || {
        let Some(configuration) = kernel_test_case.configuration()? else {
            return Err(logic(
                "ZenstruckFoundryBundle is not enabled. Ensure it is added to your config/bundles.php.",
            ));
        };
        configuration_of(&configuration)
    }))
}

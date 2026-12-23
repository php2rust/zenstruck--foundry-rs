//! `MakerTestCase`: a `KernelTestCase` whose makers write their files to
//! a temporary directory.
//!
//! PHPUnit runs the tests one after the other in one directory
//! (`tests/Fixture/Maker/tmp`, removed before each test). Here each test
//! has a directory of its own (`tmp-<n>`), with a Composer class loader on
//! the test's thread that maps `App\` and `App\Tests\` into it, as
//! upstream's `composer.json` maps them into `tmp`; the tests run in
//! parallel.
//!
//! Upstream: zenstruck/foundry tests/Integration/Maker/MakerTestCase.php

#![expect(
    clippy::disallowed_types,
    reason = "the class loader is shared with the autoloader functions (Arc)"
)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::fs;

use foundry::test::factories::shutdown_foundry;
use php_value::{PhpArray, Thrown, php_array};
use symfony_console::application::Application as BaseApplication;
use symfony_console::exception::ConsoleError;
use symfony_console::tester::command_tester::CommandTester;
use symfony_dotenv::Globals;
use symfony_error_handler::engine::autoload::{
    self, Autoloader, ClassLoader,
};
use symfony_framework_bundle::console::application::Application;
use symfony_framework_bundle::test::kernel_test_case::KernelTestCase;

use crate::kernel::foundry_test::thrown;
use crate::kernel::{Hooks, KERNEL_CLASS, declare_fixture_classes, kernel_test_case_in, project_dir};

/// The directories of the running tests.
static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A running test of a `MakerTestCase` class.
pub struct MakerTest {
    /// The test case (`self::bootKernel()`...).
    pub case: KernelTestCase<Hooks>,
    /// `self::tempDir()`, the test's own.
    temp_dir: String,
    /// The class loader of `composer.json`'s `App\` and `App\Tests\`.
    class_loader: Autoloader,
}

impl MakerTest {
    /// A test of the class `class`, with `globals`: `cleanupTempDir()`.
    pub fn new(class: &'static str, globals: Arc<Mutex<Globals>>) -> Self {
        declare_fixture_classes();
        crate::fixture::register();
        let temp_dir = format!(
            "{}/tests/Fixture/Maker/tmp-{}",
            project_dir(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        drop(fs::remove_dir_all(&temp_dir));

        // composer.json's autoload-dev
        let mut class_loader = ClassLoader::default();
        class_loader.add_psr4("App\\", PathBuf::from(format!("{temp_dir}/src")));
        class_loader.add_psr4("App\\Tests\\", PathBuf::from(format!("{temp_dir}/tests")));
        let class_loader = Autoloader::Composer(Arc::new(class_loader));
        autoload::spl_autoload_register(class_loader.clone());

        Self {
            case: kernel_test_case_in(class, KERNEL_CLASS, globals, None),
            temp_dir,
            class_loader,
        }
    }

    /// `self::tempDir()`.
    pub fn temp_dir(&self) -> &str {
        &self.temp_dir
    }

    /// `self::tempFile($path)`.
    pub fn temp_file(&self, path: &str) -> String {
        format!("{}/{path}", self.temp_dir)
    }

    /// `new CommandTester((new Application(self::bootKernel($options)))->find($command))`.
    pub fn try_command_tester(
        &self,
        command: &str,
        environment: Option<&'static str>,
    ) -> Result<CommandTester, Thrown> {
        let options = environment.map_or_else(
            PhpArray::new,
            |environment| php_array!["environment" => environment],
        );
        let kernel = self.case.boot_kernel(&options).map_err(|e| thrown(&e))?;
        let mut application: BaseApplication = Application::new(kernel)
            .map_err(ConsoleError::into_thrown)?
            .into();
        application
            .find(command)
            .map(CommandTester::new)
            .map_err(ConsoleError::into_thrown)
    }

    /// The same, as the test fails when it throws.
    pub fn command_tester(&self, command: &str, environment: Option<&'static str>) -> CommandTester {
        self.try_command_tester(command, environment)
            .unwrap_or_else(|e| panic!("{}: {}", e.class, e.message.to_string_lossy()))
    }

    /// `expectedFile()`: `tests/Fixture/Maker/expected/<slug>.php`, the
    /// slug of the test's name (with its data set) given.
    pub fn expected_file(slug: &str) -> String {
        let path = format!(
            "{}/tests/fixture/maker/expected/{slug}.php",
            env!("CARGO_MANIFEST_DIR")
        );
        assert!(fs::exists(&path).unwrap_or(false), "Failed asserting that file \"{path}\" exists.");
        path
    }

    /// `assertFileFromMakerSameAsExpectedFile($fileFromMaker)`.
    #[track_caller]
    pub fn assert_file_from_maker_same_as_expected_file(&self, slug: &str, file_from_maker: &str) {
        assert_file_exists(file_from_maker);
        let expected_file = Self::expected_file(slug);
        let expected = fs::read_to_string(&expected_file).expect("the expected file");
        let actual = fs::read_to_string(file_from_maker).expect("the file from the maker");
        assert_eq!(
            expected, actual,
            "File \"{file_from_maker}\" is different from expected file \"{expected_file}\"."
        );
    }
}

impl Drop for MakerTest {
    fn drop(&mut self) {
        shutdown_foundry();
        drop(self.case.tear_down());
        autoload::spl_autoload_unregister(&self.class_loader);
        drop(fs::remove_dir_all(&self.temp_dir));
    }
}

/// `assertFileExists($file)`.
#[track_caller]
pub fn assert_file_exists(file: &str) {
    assert!(
        fs::exists(file).unwrap_or(false),
        "Failed asserting that file \"{file}\" exists."
    );
}

/// `assertFileDoesNotExist($file)`.
#[track_caller]
pub fn assert_file_does_not_exist(file: &str) {
    assert!(
        !fs::exists(file).unwrap_or(true),
        "Failed asserting that file \"{file}\" does not exist."
    );
}

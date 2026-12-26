//! `MakerTestCase`: a test of a maker command, which writes the generated
//! classes in `tests/Fixture/Maker/tmp`.
//!
//! Upstream: zenstruck/foundry tests/Integration/Maker/MakerTestCase.php

mod make_factory_test;
mod make_story_test;
mod recorded_test;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::{env, fs};

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use symfony_console::application::Application as BaseApplication;
use symfony_console::exception::ConsoleError;
use symfony_console::tester::command_tester::{CommandTester, ExecuteOptions};
use symfony_error_handler::engine::{
    Autoloader, ClassLoader, spl_autoload_register, spl_autoload_unregister_all,
};
use symfony_framework_bundle::console::application::Application;

use super::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, TestClass, Traits, thrown};
use crate::kernel::{Persistence, project_dir, reflected_classes};

/// `self::tempFile($path)`.
fn temp_file(path: &str) -> PathBuf {
    PathBuf::from(format!("{}/tests/Fixture/Maker/tmp/{path}", project_dir()))
}

/// Removes a directory that a test wrote.
fn remove_dir(directory: &Path) {
    if directory.exists() {
        fs::remove_dir_all(directory).expect("remove the directory");
    }
}

/// The files of `directory`, by their paths from it.
fn files(directory: &Path) -> Vec<(String, String)> {
    fn collect(root: &Path, directory: &Path, files: &mut Vec<(String, String)>) {
        let Ok(entries) = fs::read_dir(directory) else {
            return;
        };
        for entry in entries {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                collect(root, &path, files);
            } else {
                let name = path.strip_prefix(root).expect("a path in the root");
                files.push((
                    name.to_string_lossy().replace('\\', "/"),
                    fs::read_to_string(&path).expect("a generated file"),
                ));
            }
        }
    }
    let mut found = Vec::new();
    collect(directory, directory, &mut found);
    found.sort();
    found
}

/// A running test of a subclass.
struct MakerTest {
    test: KernelTest,
}

impl MakerTest {
    /// The test of `class` with these persistence layers, after the
    /// `#[Before]` hooks.
    fn new(class: &'static str, persistence: Persistence) -> Self {
        let test = KernelTest::start(&TestClass::with_persistence(
            class,
            Traits::None,
            persistence,
        ));
        reflected_classes::declare();
        remove_dir(&temp_file(""));
        // composer.json's autoload-dev, in the order of Composer's autoloader
        // (the longer prefix first)
        let mut class_loader = ClassLoader::default();
        class_loader.add_psr4("App\\Tests\\", temp_file("tests"));
        class_loader.add_psr4("App\\", temp_file("src"));
        spl_autoload_unregister_all();
        spl_autoload_register(Autoloader::Composer(Arc::new(class_loader)));
        Self { test }
    }

    /// `new CommandTester((new Application(self::bootKernel($options)))->find($name))`.
    fn command_tester(&self, name: &str, environment: Option<&str>) -> MakerTester {
        let options = environment.map_or_else(
            PhpArray::new,
            |environment| php_array!["environment" => environment],
        );
        let kernel = ok(self.test.case.boot_kernel(&options).map_err(|e| thrown(&e)));
        let mut application: BaseApplication =
            ok(Application::new(kernel).map_err(ConsoleError::into_thrown)).into();
        MakerTester(CommandTester::new(ok(application
            .find(name)
            .map_err(ConsoleError::into_thrown))))
    }
}

impl Drop for MakerTest {
    fn drop(&mut self) {
        spl_autoload_unregister_all();
    }
}

/// `CommandTester`.
struct MakerTester(CommandTester);

impl MakerTester {
    fn set_inputs(&mut self, inputs: &[&str]) {
        self.0.set_inputs(inputs.iter().copied());
    }

    fn try_execute(&mut self, input: PhpArray, options: ExecuteOptions) -> Result<i64, Thrown> {
        self.0
            .execute(input, options)
            .map_err(ConsoleError::into_thrown)
    }

    /// `$tester->execute($input)`.
    #[track_caller]
    fn execute(&mut self, input: PhpArray) {
        ok(self.try_execute(input, ExecuteOptions::default()));
    }

    /// `$tester->getDisplay()`.
    fn display(&mut self) -> String {
        ok(self.0.get_display(false).map_err(ConsoleError::into_thrown))
    }
}

/// `['class' => $class, ...$flags]`, each flag `true`.
fn input(argument: &str, value: &str, flags: &[&str]) -> PhpArray {
    let mut input = php_array![argument => value];
    for flag in flags {
        input.insert(*flag, Value::Bool(true));
    }
    input
}

#[track_caller]
fn assert_file_exists(path: &str) {
    assert!(temp_file(path).is_file(), "{path} does not exist");
}

#[track_caller]
fn assert_contains(needle: &str, haystack: &str) {
    assert!(haystack.contains(needle), "{needle:?} is not in {haystack}");
}

/// `assertFileFromMakerSameAsExpectedFile(self::tempFile($path))`;
/// `expected` is the slug of the test's name with its data set.
#[track_caller]
fn assert_file_from_maker_same_as_expected_file(expected: &str, path: &str) {
    let expected = format!(
        "{}/tests/fixture/maker/expected/{expected}.php",
        env!("CARGO_MANIFEST_DIR")
    );
    assert_eq!(
        fs::read_to_string(&expected).expect(&expected),
        fs::read_to_string(temp_file(path)).expect(path),
        "File \"{path}\" is different from expected file \"{expected}\"."
    );
}

//! Upstream: zenstruck/foundry tests/Integration/Maker/MakeStoryTest.php

use std::fs;

use php_value::{PhpArray, php_array};
use rstest::rstest;
use symfony_console::tester::command_tester::ExecuteOptions;

use super::maker_test_case::{MakerTest, assert_file_does_not_exist, assert_file_exists};
use crate::kernel::globals;

const CLASS: &str = "Zenstruck\\Foundry\\Tests\\Integration\\Maker\\MakeStoryTest";

/// The story every test makes.
const FOO_BAR_STORY: &str = "<?php

namespace App\\Story;

use Zenstruck\\Foundry\\Story;

final class FooBarStory extends Story
{
    public function build(): void
    {
        // TODO build your story here (https://symfony.com/bundles/ZenstruckFoundryBundle/current/index.html#stories)
    }
}
";

/// The same in `tests/`.
const FOO_BAR_TEST_STORY: &str = "<?php

namespace App\\Tests\\Story;

use Zenstruck\\Foundry\\Story;

final class FooBarStory extends Story
{
    public function build(): void
    {
        // TODO build your story here (https://symfony.com/bundles/ZenstruckFoundryBundle/current/index.html#stories)
    }
}
";

fn test() -> MakerTest {
    MakerTest::new(CLASS, globals())
}

fn read(file: &str) -> String {
    fs::read_to_string(file).expect("the generated file")
}

/// `$tester->execute($input)`.
fn execute(tester: &mut symfony_console::tester::command_tester::CommandTester, input: PhpArray) {
    tester
        .execute(input, ExecuteOptions::default())
        .unwrap_or_else(|e| {
            let e = e.into_thrown();
            panic!("{}: {}", e.class, e.message.to_string_lossy())
        });
}

/// `storyNameProvider()`.
#[rstest]
#[case::data_set_0("FooBar")]
#[case::data_set_1("FooBarStory")]
fn can_create_story(#[case] name: &str) {
    let test = test();
    let mut tester = test.command_tester("make:story", None);

    assert_file_does_not_exist(&test.temp_file("src/Story/FooBarStory.php"));

    execute(&mut tester, php_array!["name" => name]);

    assert_file_exists(&test.temp_file("src/Story/FooBarStory.php"));
    assert_eq!(FOO_BAR_STORY, read(&test.temp_file("src/Story/FooBarStory.php")));
}

#[rstest]
#[case::data_set_0("FooBar")]
#[case::data_set_1("FooBarStory")]
fn can_create_story_interactively(#[case] name: &str) {
    let test = test();
    let mut tester = test.command_tester("make:story", None);

    assert_file_does_not_exist(&test.temp_file("src/Story/FooBarStory.php"));

    tester.set_inputs([name]);
    execute(&mut tester, PhpArray::new());

    let output = tester.get_display(false).expect("getDisplay()");

    assert_file_exists(&test.temp_file("src/Story/FooBarStory.php"));
    assert!(
        output.contains("Note: pass --test if you want to generate stories in your tests/ directory"),
        "{output}"
    );
    assert_eq!(FOO_BAR_STORY, read(&test.temp_file("src/Story/FooBarStory.php")));
}

#[rstest]
#[case::data_set_0("FooBar")]
#[case::data_set_1("FooBarStory")]
fn can_create_story_in_test_dir(#[case] name: &str) {
    let test = test();
    let mut tester = test.command_tester("make:story", None);

    assert_file_does_not_exist(&test.temp_file("tests/Story/FooBarStory.php"));

    execute(&mut tester, php_array!["name" => name, "--test" => true]);

    assert_file_exists(&test.temp_file("tests/Story/FooBarStory.php"));
    assert_eq!(FOO_BAR_TEST_STORY, read(&test.temp_file("tests/Story/FooBarStory.php")));
}

#[rstest]
#[case::data_set_0("FooBar")]
#[case::data_set_1("FooBarStory")]
fn can_create_story_in_test_dir_interactively(#[case] name: &str) {
    let test = test();
    let mut tester = test.command_tester("make:story", None);

    assert_file_does_not_exist(&test.temp_file("tests/Story/FooBarStory.php"));

    tester.set_inputs([name]);
    execute(&mut tester, php_array!["--test" => true]);

    let output = tester.get_display(false).expect("getDisplay()");

    assert_file_exists(&test.temp_file("tests/Story/FooBarStory.php"));
    assert!(
        !output.contains("Note: pass --test if you want to generate stories in your tests/ directory"),
        "{output}"
    );
    assert_eq!(FOO_BAR_TEST_STORY, read(&test.temp_file("tests/Story/FooBarStory.php")));
}

/// `namespaceProvider()`.
#[rstest]
#[case::data_set_0(
    "src/Some/Namespace/FooBarStory.php",
    php_array!["--namespace" => "Some\\Namespace"],
    "App\\Some\\Namespace"
)]
#[case::data_set_1(
    "src/Some/Namespace/FooBarStory.php",
    php_array!["--namespace" => "App\\Some\\Namespace"],
    "App\\Some\\Namespace"
)]
#[case::data_set_2(
    "tests/Some/Namespace/FooBarStory.php",
    php_array!["--namespace" => "Some\\Namespace", "--test" => true],
    "App\\Tests\\Some\\Namespace"
)]
#[case::data_set_3(
    "tests/Some/Namespace/FooBarStory.php",
    php_array!["--namespace" => "App\\Tests\\Some\\Namespace", "--test" => true],
    "App\\Tests\\Some\\Namespace"
)]
fn can_customize_namespace(
    #[case] file_path: &str,
    #[case] command_options: PhpArray,
    #[case] expected_full_namespace: &str,
) {
    let test = test();
    let mut tester = test.command_tester("make:story", None);

    assert_file_does_not_exist(&test.temp_file(file_path));

    // ['name' => 'FooBar'] + $commandOptions
    let mut input = php_array!["name" => "FooBar"];
    for (key, value) in command_options.iter() {
        if !input.contains_key(key) {
            input.insert(key.clone(), value.clone());
        }
    }
    execute(&mut tester, input);

    assert_file_exists(&test.temp_file(file_path));
    let contents = read(&test.temp_file(file_path));
    assert!(
        contents.contains(&format!("namespace {expected_full_namespace}")),
        "{contents}"
    );
}

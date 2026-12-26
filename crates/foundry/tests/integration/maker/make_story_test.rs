//! Port of `MakeStoryTest`.
//!
//! Upstream: zenstruck/foundry tests/Integration/Maker/MakeStoryTest.php

use std::fs;

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use rstest::rstest;

use super::{MakerTest, MakerTester, assert_contains, assert_file_exists, input, temp_file};
use crate::kernel::Persistence;

const CLASS: &str = "Zenstruck\\Foundry\\Tests\\Integration\\Maker\\MakeStoryTest";
const NOTE: &str = "Note: pass --test if you want to generate stories in your tests/ directory";

/// The test, and the tester of `make:story`.
fn tester() -> (MakerTest, MakerTester) {
    let test = MakerTest::new(CLASS, Persistence::Orm);
    let tester = test.command_tester("make:story", None);
    (test, tester)
}

#[track_caller]
fn assert_story(path: &str, namespace: &str) {
    assert_file_exists(path);
    assert_eq!(
        format!(
            "<?php

namespace {namespace};

use Zenstruck\\Foundry\\Story;

final class FooBarStory extends Story
{{
    public function build(): void
    {{
        // TODO build your story here (https://symfony.com/bundles/ZenstruckFoundryBundle/current/index.html#stories)
    }}
}}
"
        ),
        fs::read_to_string(temp_file(path)).unwrap()
    );
}

#[rstest]
#[case("FooBar")]
#[case("FooBarStory")]
fn can_create_story(#[case] name: &str) {
    let (_test, mut tester) = tester();
    assert!(!temp_file("src/Story/FooBarStory.php").exists());

    tester.execute(input("name", name, &[]));

    assert_story("src/Story/FooBarStory.php", "App\\Story");
}

#[rstest]
#[case("FooBar")]
#[case("FooBarStory")]
fn can_create_story_interactively(#[case] name: &str) {
    let (_test, mut tester) = tester();
    assert!(!temp_file("src/Story/FooBarStory.php").exists());

    tester.set_inputs(&[name]);
    tester.execute(PhpArray::new());

    let output = tester.display();
    assert_contains(NOTE, &output);
    assert_story("src/Story/FooBarStory.php", "App\\Story");
}

#[rstest]
#[case("FooBar")]
#[case("FooBarStory")]
fn can_create_story_in_test_dir(#[case] name: &str) {
    let (_test, mut tester) = tester();
    assert!(!temp_file("tests/Story/FooBarStory.php").exists());

    tester.execute(input("name", name, &["--test"]));

    assert_story("tests/Story/FooBarStory.php", "App\\Tests\\Story");
}

#[rstest]
#[case("FooBar")]
#[case("FooBarStory")]
fn can_create_story_in_test_dir_interactively(#[case] name: &str) {
    let (_test, mut tester) = tester();
    assert!(!temp_file("tests/Story/FooBarStory.php").exists());

    tester.set_inputs(&[name]);
    tester.execute(php_array!["--test" => true]);

    let output = tester.display();
    assert!(!output.contains(NOTE), "{output}");
    assert_story("tests/Story/FooBarStory.php", "App\\Tests\\Story");
}

#[rstest]
#[case(
    "src/Some/Namespace/FooBarStory.php",
    "Some\\Namespace",
    &[],
    "App\\Some\\Namespace"
)]
#[case(
    "src/Some/Namespace/FooBarStory.php",
    "App\\Some\\Namespace",
    &[],
    "App\\Some\\Namespace"
)]
#[case(
    "tests/Some/Namespace/FooBarStory.php",
    "Some\\Namespace",
    &["--test"],
    "App\\Tests\\Some\\Namespace"
)]
#[case(
    "tests/Some/Namespace/FooBarStory.php",
    "App\\Tests\\Some\\Namespace",
    &["--test"],
    "App\\Tests\\Some\\Namespace"
)]
fn can_customize_namespace(
    #[case] file_path: &str,
    #[case] namespace: &str,
    #[case] flags: &[&str],
    #[case] expected_full_namespace: &str,
) {
    let (_test, mut tester) = tester();
    assert!(!temp_file(file_path).exists());

    let mut arguments = input("name", "FooBar", flags);
    arguments.insert("--namespace", Value::from(namespace));
    tester.execute(arguments);

    assert_file_exists(file_path);
    assert_contains(
        &format!("namespace {expected_full_namespace}"),
        &fs::read_to_string(temp_file(file_path)).unwrap(),
    );
}

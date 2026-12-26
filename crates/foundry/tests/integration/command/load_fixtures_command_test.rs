//! Upstream: zenstruck/foundry tests/Integration/Command/LoadFixturesCommandTest.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array, random};
use php2rs_zenstruck_foundry::factory::{Attributes, Factory};
use php2rs_zenstruck_foundry::persistence::functions::repository;
use rstest::rstest;
use symfony_console::application::Application as BaseApplication;
use symfony_console::exception::ConsoleError;
use symfony_console::output::output::VERBOSITY_VERBOSE;
use symfony_console::tester::command_tester::{CommandTester, ExecuteOptions};
use symfony_framework_bundle::console::application::Application;

use crate::fixture::factories::GenericEntityFactory;
use crate::fixture::stories::{FIXTURE_STORY, GLOBAL_ENTITY};
use crate::fixture::{assert_throws, new};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, Traits, thrown};

/// `LoadFixturesCommandTest` (`use Factories, RequiresORM,
/// ResetDatabase;`).
fn test() -> KernelTest {
    KernelTest::new(
        "Zenstruck\\Foundry\\Tests\\Integration\\Command\\LoadFixturesCommandTest",
        Traits::FactoriesAndResetDatabase,
    )
}

/// `GenericEntityFactory::assert()->count($count, $criteria)`.
#[track_caller]
fn assert_count(count: i64, criteria: &PhpArray) {
    let factory = new::<GenericEntityFactory>();
    ok(ok(Factory::assert(factory.definition())).count(count, criteria));
}

/// `GenericEntityFactory::assert()->count(1, ['prop1' => $prop1])`.
#[track_caller]
fn assert_one(prop1: &str) {
    assert_count(1, &php_array!["prop1" => prop1]);
}

/// `GenericEntityFactory::assert()->count($count)`.
#[track_caller]
fn assert_total(count: i64) {
    assert_count(count, &PhpArray::new());
}

/// `commandTester($options)`, in the environment `environment` when it is
/// given.
fn try_command_tester(
    test: &KernelTest,
    environment: Option<&'static str>,
) -> Result<CommandTester, Thrown> {
    // randomly choose the real command name or an alias
    let commands = [
        "foundry:load-fixtures",
        "foundry:load-fixture",
        "foundry:load-stories",
        "foundry:load-story",
    ];
    let options = environment.map_or_else(
        PhpArray::new,
        |environment| php_array!["environment" => environment],
    );

    let kernel = test.case.boot_kernel(&options).map_err(|e| thrown(&e))?;
    let mut application: BaseApplication = Application::new(kernel)
        .map_err(ConsoleError::into_thrown)?
        .into();
    let index = random::mt_rand_range(0, 3).expect("mt_rand()");
    let command = commands[usize::try_from(index).expect("an index")];
    application
        .find(command)
        .map(CommandTester::new)
        .map_err(ConsoleError::into_thrown)
}

/// `$commandTester = $this->commandTester($options)` in `test`.
fn command_tester(
    test: KernelTest,
    environment: Option<&'static str>,
) -> (KernelTest, CommandTester) {
    let tester = ok(try_command_tester(&test, environment));
    (test, tester)
}

/// `$commandTester->execute($input)`.
fn execute(tester: &mut CommandTester, input: PhpArray) -> Result<i64, Thrown> {
    tester
        .execute(input, ExecuteOptions::default())
        .map_err(ConsoleError::into_thrown)
}

/// `$commandTester->execute($input, ['verbosity' => VERBOSITY_VERBOSE])`.
fn execute_verbose(tester: &mut CommandTester, input: PhpArray) {
    let options = ExecuteOptions {
        verbosity: Some(VERBOSITY_VERBOSE),
        ..ExecuteOptions::default()
    };
    ok(tester
        .execute(input, options)
        .map_err(ConsoleError::into_thrown));
}

/// `$commandTester->getDisplay()`.
fn display(tester: &mut CommandTester) -> String {
    ok(tester.get_display(false).map_err(ConsoleError::into_thrown))
}

/// `['name' => $names, '--append' => true]`.
fn append(names: &[&str]) -> PhpArray {
    php_array!["name" => list(names), "--append" => true]
}

/// `['name' => $names]`.
fn names(names: &[&str]) -> PhpArray {
    php_array!["name" => list(names)]
}

fn list(names: &[&str]) -> Value {
    Value::Array(PhpArray::list(names.iter().map(|&name| Value::from(name))))
}

/// `assertStringContainsString($needle, $haystack)`.
#[track_caller]
fn assert_contains(needle: &str, haystack: &str) {
    assert!(haystack.contains(needle), "{needle:?} in {haystack}");
}

const STORIES: Option<&str> = Some("stories_as_fixtures");

#[test]
fn it_throws_if_no_story_marked_as_fixture() {
    let (_test, mut tester) = command_tester(test(), None);

    assert_throws(
        execute(&mut tester, names(&["foo"])),
        "Symfony\\Component\\Console\\Exception\\LogicException",
        "No story as fixture available",
    );
}

#[test]
fn it_throws_if_story_does_not_exist() {
    let (_test, mut tester) = command_tester(test(), STORIES);

    assert_throws(
        execute(&mut tester, append(&["invalid-name"])),
        "Zenstruck\\Foundry\\Story\\FixtureStoryNotFound",
        "Fixture story with name or group \"invalid-name\" not found",
    );
}

#[test]
fn it_can_load_a_story() {
    let (_test, mut tester) = command_tester(test(), STORIES);
    ok(execute(&mut tester, append(&["fixture-story"])));

    assert_total(1);
    assert_one("fixture-story");
}

#[test]
fn it_can_load_a_story_with_verbose_mode() {
    let (_test, mut tester) = command_tester(test(), STORIES);
    execute_verbose(&mut tester, append(&["fixture-story"]));

    assert_total(1);
    assert_one("fixture-story");

    assert_contains("loaded (name: fixture-story)", &display(&mut tester));
}

#[test]
fn it_can_still_load_a_story_when_the_name_argument_is_a_string() {
    let (_test, mut tester) = command_tester(test(), STORIES);
    ok(execute(
        &mut tester,
        php_array!["name" => "fixture-story", "--append" => true],
    ));

    assert_total(1);
}

#[test]
fn it_can_load_multiple_stories() {
    let (_test, mut tester) = command_tester(test(), STORIES);
    ok(execute(
        &mut tester,
        append(&["fixture-story", "fixture-story-for-group"]),
    ));

    assert_total(2);
    assert_one("fixture-story");
    assert_one("fixture-story-for-group");
}

#[test]
fn it_can_load_multiple_groups() {
    let (_test, mut tester) = command_tester(test(), STORIES);
    execute_verbose(
        &mut tester,
        append(&["single-fixture-in-group", "multiple-fixtures-in-group"]),
    );

    // "fixture-story" belongs to both groups, but is only loaded once
    assert_total(2);

    // SymfonyStyle wraps long lines, so words may be split by whitespace across lines
    let display = display(&mut tester);
    let display = display.split_whitespace().collect::<Vec<_>>().join(" ");
    assert_contains("loaded (name: fixture-story)", &display);
    assert_contains(
        &format!(
            "Story \"{}\" (name: fixture-story) already loaded. Skipping...",
            FIXTURE_STORY.name
        ),
        &display,
    );
}

#[test]
fn it_can_load_a_mix_of_stories_and_groups() {
    let (_test, mut tester) = command_tester(test(), STORIES);
    ok(execute(
        &mut tester,
        append(&["fixture-story", "multiple-fixtures-in-group"]),
    ));

    assert_total(2);

    let display = display(&mut tester);
    assert_contains("Loading story with name \"fixture-story\"", &display);
    assert_contains(
        "Loading stories group \"multiple-fixtures-in-group\"",
        &display,
    );
}

#[test]
fn it_does_not_load_anything_if_one_of_the_names_is_invalid() {
    let (_test, mut tester) = command_tester(test(), STORIES);

    assert_throws(
        execute(&mut tester, append(&["fixture-story", "invalid-name"])),
        "Zenstruck\\Foundry\\Story\\FixtureStoryNotFound",
        "Fixture story with name or group \"invalid-name\" not found",
    );

    // "fixture-story" is valid, but must not have been loaded
    assert_total(0);
}

#[test]
fn it_does_not_keep_any_story_if_one_of_them_fails() {
    let (_test, mut tester) = command_tester(test(), Some("stories_as_fixtures_with_failure"));

    assert_throws(
        execute(&mut tester, append(&["fixture-story", "failing-fixture"])),
        "RuntimeException",
        "This story fails after persisting an entity.",
    );

    // "fixture-story" was loaded before the failure, and "failing-fixture" persisted an entity
    assert_total(0);
}

#[test]
fn it_keeps_the_stories_loaded_before_a_failure_without_transaction() {
    let (_test, mut tester) = command_tester(test(), Some("stories_as_fixtures_with_failure"));

    let mut input = append(&["fixture-story", "failing-fixture"]);
    input.insert("--no-transaction", Value::Bool(true));
    assert_throws(
        execute(&mut tester, input),
        "RuntimeException",
        "This story fails after persisting an entity.",
    );

    assert_total(2);
}

#[test]
fn it_throws_if_name_collision_between_two_stories_name() {
    let test = test();

    assert_throws(
        try_command_tester(&test, Some("story_fixture_with_name_collision")).map(drop),
        "Symfony\\Component\\DependencyInjection\\Exception\\LogicException",
        &format!(
            "Cannot use #[AsFixture] name \"fixture-story\" for service \"Zenstruck\\Foundry\\Tests\\Fixture\\Stories\\Fixtures\\FixtureStoryWithNameCollision\". This name is already used by service \"{}\".",
            FIXTURE_STORY.name
        ),
    );
}

#[test]
fn it_throws_if_name_collision_between_story_name_and_group_name() {
    let test = test();

    assert_throws(
        try_command_tester(&test, Some("story_fixture_with_group_name_collision")).map(drop),
        "Symfony\\Component\\DependencyInjection\\Exception\\LogicException",
        "Cannot use #[AsFixture] group(s) \"fixture-story\", they collide with fixture names.",
    );
}

#[test]
fn it_can_load_one_single_story_based_on_its_group_name() {
    let (_test, mut tester) = command_tester(test(), STORIES);
    ok(execute(&mut tester, append(&["single-fixture-in-group"])));

    assert_total(1);
    assert_one("fixture-story");
}

#[test]
fn it_can_load_multiple_stories_based_on_their_group_name() {
    let (_test, mut tester) = command_tester(test(), STORIES);
    ok(execute(
        &mut tester,
        append(&["multiple-fixtures-in-group"]),
    ));

    assert_total(2);
    assert_one("fixture-story");
    assert_one("fixture-story-for-group");
}

#[rstest]
#[case::by_fixture_name("fixture-using-another-fixture")]
#[case::by_group_name("fixture-using-another-fixture-group")]
fn it_can_load_fixture_which_loads_another_fixture(#[case] name: &str) {
    let (_test, mut tester) = command_tester(test(), STORIES);
    ok(execute(&mut tester, append(&[name])));

    assert_total(2);
    assert_one("fixture-using-another-fixture");
    assert_one("fixture-story");
}

/// A test that starts with `GenericEntityFactory::createMany(5)`.
fn test_with_five_entities() -> KernelTest {
    let test = test();
    let factory = new::<GenericEntityFactory>();
    ok(ok(factory.many(5)).create(Attributes::default()));
    test
}

#[test]
fn it_can_load_a_story_and_reset_database() {
    let (_test, mut tester) = command_tester(test_with_five_entities(), STORIES);
    ok(execute(&mut tester, names(&["fixture-story"])));

    assert_total(1);
    assert_one("fixture-story");
}

#[test]
fn user_can_refuse_to_reset_database() {
    let (_test, mut tester) = command_tester(test(), STORIES);
    tester.set_inputs(["no"]);
    ok(execute(&mut tester, names(&["fixture-story"])));

    assert_contains(
        "[WARNING] Aborting command execution",
        &display(&mut tester),
    );

    assert_total(0);
}

#[test]
fn it_does_not_reset_database_if_append_option_is_used() {
    let (_test, mut tester) = command_tester(test_with_five_entities(), STORIES);
    ok(execute(&mut tester, append(&["fixture-story"])));

    assert_total(6);
}

#[test]
fn if_no_name_provided_it_asks_for_story_to_load() {
    let (_test, mut tester) = command_tester(test(), STORIES);

    tester.set_inputs(["0"]);
    ok(execute(&mut tester, php_array!["--append" => true]));

    assert_total(1);
    assert_one("fixture-story");

    assert_contains(
        "Loading story with name \"fixture-story\"",
        &display(&mut tester),
    );
}

#[test]
fn if_no_name_provided_it_asks_for_group_to_load() {
    let (_test, mut tester) = command_tester(test(), STORIES);

    tester.set_inputs(["3", "1"]); // ["chose a group to load", "multiple-fixtures-in-group"]
    ok(execute(&mut tester, php_array!["--append" => true]));

    assert_total(2);
    assert_one("fixture-story");
    assert_one("fixture-story-for-group");

    assert_contains(
        "Loading stories group \"multiple-fixtures-in-group\"",
        &display(&mut tester),
    );
}

#[test]
fn if_no_name_provided_and_on_one_story_fixture_it_loads_it_automatically() {
    let (_test, mut tester) = command_tester(test(), Some("stories_as_fixture_unique"));
    ok(execute(&mut tester, php_array!["--append" => true]));

    assert_total(1);
    assert_one("fixture-story");

    assert_contains(
        "Loading story with name \"fixture-story\"",
        &display(&mut tester),
    );
}

#[test]
fn it_does_not_load_global_state() {
    let (_test, mut tester) = command_tester(test(), Some("story_fixture_and_global_state"));
    ok(execute(&mut tester, PhpArray::new()));

    ok(ok(repository(GLOBAL_ENTITY))
        .assert()
        .count(0, &PhpArray::new()));
}

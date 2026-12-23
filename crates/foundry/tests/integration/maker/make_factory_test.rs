//! Upstream: zenstruck/foundry tests/Integration/Maker/MakeFactoryTest.php
//!
//! `#[RequiresPhp('>=8.4.0')]` holds: the port is PHP 8.4's. The tests
//! that upstream skips without `DATABASE_URL` run on the ORM's kernel (the
//! recorded `.env` has it); those that need MongoDB use `RequiresMongo`'s
//! environment and skip without a server; the one that needs neither runs
//! with both variables empty, as upstream's CI job without persistence.

use std::fs;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use foundry::maker::factory::factory_generator::{PHPSTAN_PATH, PSALM_PATH};
use php_value::{PhpArray, Thrown, php_array};
use rstest::rstest;
use symfony_console::exception::ConsoleError;
use symfony_console::tester::command_tester::{CommandTester, ExecuteOptions};

use super::maker_test_case::{MakerTest, assert_file_does_not_exist, assert_file_exists};
use crate::kernel::{globals, globals_with_mongo, globals_without_persistence, mongo_url, project_dir};
use crate::requires_mongo;

const CLASS: &str = "Zenstruck\\Foundry\\Tests\\Integration\\Maker\\MakeFactoryTest";

const GENERIC_DOCUMENT: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Document\\GenericDocument";
const WITH_EMBEDDABLE_DOCUMENT: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Document\\WithEmbeddableDocument";
const WITH_ENUM_ARRAYS_DOCUMENT: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Document\\WithEnumArraysDocument";
const CATEGORY: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\Category";
const CONTACT: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\Contact";
const GENERIC_ENTITY: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\GenericEntity";
const WITH_EMBEDDABLE_ENTITY: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\WithEmbeddableEntity";
const WITH_ENUM_ARRAYS_ENTITY: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\WithEnumArraysEntity";
const WITH_NESTED_EMBEDDABLE_ENTITY: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\WithNestedEmbeddableEntity";
const WITH_UID_COLUMN: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\WithUidColumn";
const WITH_JSONB_COLUMN: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Maker\\Entity\\WithJsonbColumn";
const OBJECT1: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Object1";
const OBJECT_WITH_ENUM: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\ObjectWithEnum";
const OBJECT_WITH_NON_WRITEABLE: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\ObjectWithNonWriteable";
const OBJECT_WITH_NULLABLE_PROPERTIES: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\ObjectWithNullableProperties";

/// `RuntimeCommandException::class`.
const RUNTIME_COMMAND_EXCEPTION: &str = "Symfony\\Bundle\\MakerBundle\\Exception\\RuntimeCommandException";

/// The tests whose factories have `@method` annotations: the static
/// analysis tool is a file of the project directory, which
/// `emulateSCAToolEnabled()` writes. They run one at a time; the others
/// do not read it.
fn static_analysis_tool() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    #[expect(
        clippy::disallowed_methods,
        reason = "a failed test leaves nothing to undo"
    )]
    let guard = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    guard
}

/// `self::PHPSTAN_PATH` or `self::PSALM_PATH`.
fn sca_path(path: &str) -> String {
    format!("{}{path}", project_dir())
}

/// `setUp()`: the directory does not exist yet.
fn test() -> MakerTest {
    set_up(MakerTest::new(CLASS, globals()))
}

fn set_up(test: MakerTest) -> MakerTest {
    assert!(
        !Path::new(test.temp_dir()).is_dir(),
        "Failed asserting that directory \"{}\" does not exist.",
        test.temp_dir()
    );
    test
}

/// `tearDown()`'s `$removeSCAMock` of both paths.
struct RemoveScaMock;

impl Drop for RemoveScaMock {
    fn drop(&mut self) {
        for path in [PHPSTAN_PATH, PSALM_PATH] {
            let file = sca_path(path);
            if Path::new(&file).exists() {
                drop(fs::remove_file(&file));
                let directory = Path::new(&file).parent().expect("a directory");
                drop(fs::remove_dir_all(directory));
                drop(fs::remove_dir_all(directory.parent().expect("a directory")));
            }
        }
    }
}

/// `emulateSCAToolEnabled($scaToolFilePath)`.
fn emulate_sca_tool_enabled(sca_tool_file_path: &str) {
    let file = Path::new(sca_tool_file_path);
    fs::create_dir_all(file.parent().expect("a directory")).expect("mkdir()");
    fs::write(file, b"").expect("touch()");
}

/// `makeFactoryCommandTester($options)`.
fn make_factory_command_tester(test: &MakerTest, environment: Option<&'static str>) -> CommandTester {
    test.command_tester("make:factory", environment)
}

/// `$tester->execute($input, $options)`.
fn try_execute(tester: &mut CommandTester, input: PhpArray, interactive: Option<bool>) -> Result<i64, Thrown> {
    tester
        .execute(
            input,
            ExecuteOptions {
                interactive,
                ..ExecuteOptions::default()
            },
        )
        .map_err(ConsoleError::into_thrown)
}

/// The same, as the test fails when it throws.
fn execute(tester: &mut CommandTester, input: PhpArray) {
    try_execute(tester, input, None)
        .unwrap_or_else(|e| panic!("{}: {}", e.class, e.message.to_string_lossy()));
}

fn display(tester: &mut CommandTester) -> String {
    tester.get_display(false).expect("getDisplay()")
}

#[track_caller]
fn assert_contains(needle: &str, haystack: &str) {
    assert!(
        haystack.contains(needle),
        "Failed asserting that '{haystack}' contains \"{needle}\"."
    );
}

#[test]
fn can_create_factory() {
    let test = test();
    let mut tester = make_factory_command_tester(&test, None);

    execute(&mut tester, php_array!["class" => CATEGORY]);

    let output = display(&mut tester);

    assert_contains("Note: pass --test if you want to generate factories in your tests/ directory", &output);

    test.assert_file_from_maker_same_as_expected_file(
        "can_create_factory",
        &test.temp_file("src/Factory/CategoryFactory.php"),
    );
}

#[test]
fn can_create_factory_with_uid() {
    let test = test();
    let mut tester = make_factory_command_tester(&test, None);

    execute(&mut tester, php_array!["class" => WITH_UID_COLUMN]);

    let output = display(&mut tester);

    assert_contains("Note: pass --test if you want to generate factories in your tests/ directory", &output);

    test.assert_file_from_maker_same_as_expected_file(
        "can_create_factory_with_uid",
        &test.temp_file("src/Factory/WithUidColumnFactory.php"),
    );
}

#[test]
fn can_create_factory_with_jsonb() {
    let test = test();
    let mut tester = make_factory_command_tester(&test, Some("maker_jsonb"));

    execute(&mut tester, php_array!["class" => WITH_JSONB_COLUMN]);

    test.assert_file_from_maker_same_as_expected_file(
        "can_create_factory_with_jsonb",
        &test.temp_file("src/Factory/WithJsonbColumnFactory.php"),
    );
}

#[test]
fn can_create_factory_interactively() {
    let test = test();
    let mut tester = make_factory_command_tester(&test, None);

    tester.set_inputs([
        CONTACT, // which class to create a factory for?
        "yes",   // should create PostFactory for Contact::$address?
    ]);
    try_execute(&mut tester, PhpArray::new(), Some(true))
        .unwrap_or_else(|e| panic!("{}: {}", e.class, e.message.to_string_lossy()));

    let output = display(&mut tester);
    assert_contains(
        "A factory for class \"Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\Address\" is missing for field Contact::$address. Do you want to create it?",
        &output,
    );

    assert_file_exists(&test.temp_file("src/Factory/AddressFactory.php"));
    test.assert_file_from_maker_same_as_expected_file(
        "can_create_factory_interactively",
        &test.temp_file("src/Factory/ContactFactory.php"),
    );
}

#[test]
fn can_create_factory_in_test_dir() {
    let test = test();
    let mut tester = make_factory_command_tester(&test, None);

    execute(&mut tester, php_array!["class" => CATEGORY, "--test" => true]);

    assert_file_exists(&test.temp_file("tests/Factory/CategoryFactory.php"));
}

/// `scaToolProvider()`; `#[IgnoreDeprecations]`.
#[rstest]
#[case::phpstan(PHPSTAN_PATH, "can_create_factory_with_static_analysis_annotations_with_data_set_phpstan")]
#[case::psalm(PSALM_PATH, "can_create_factory_with_static_analysis_annotations_with_data_set_psalm")]
fn can_create_factory_with_static_analysis_annotations(#[case] sca_tool: &str, #[case] expected: &str) {
    let _static_analysis_tool = static_analysis_tool();
    let _tear_down = RemoveScaMock;
    let test = test();

    emulate_sca_tool_enabled(&sca_path(sca_tool));

    let mut tester = make_factory_command_tester(&test, None);

    execute(
        &mut tester,
        php_array!["class" => CATEGORY, "--test" => true, "--with-phpdoc" => true],
    );

    test.assert_file_from_maker_same_as_expected_file(
        expected,
        &test.temp_file("tests/Factory/CategoryFactory.php"),
    );
}

/// `#[IgnoreDeprecations]`.
#[test]
fn can_create_factory_for_entity_with_repository() {
    let _static_analysis_tool = static_analysis_tool();
    let _tear_down = RemoveScaMock;
    let test = test();
    let mut tester = make_factory_command_tester(&test, None);

    execute(&mut tester, php_array!["class" => GENERIC_ENTITY, "--with-phpdoc" => true]);

    test.assert_file_from_maker_same_as_expected_file(
        "can_create_factory_for_entity_with_repository",
        &test.temp_file("src/Factory/GenericEntityFactory.php"),
    );
}

#[test]
fn invalid_entity_throws_exception() {
    let test = test();
    let mut tester = make_factory_command_tester(&test, None);

    match try_execute(&mut tester, php_array!["class" => "Invalid"], None) {
        Err(e) if e.class == RUNTIME_COMMAND_EXCEPTION => {
            assert_eq!("Class \"Invalid\" not found.", e.message.to_string_lossy());
            assert_file_does_not_exist(&test.temp_file("src/Factory/InvalidFactory.php"));
        }
        Err(e) => panic!("{}: {}", e.class, e.message.to_string_lossy()),
        Ok(_) => panic!("Exception not thrown."),
    }
}

#[test]
fn can_create_factory_for_not_persisted_class() {
    let test = test();
    let mut tester = make_factory_command_tester(&test, None);

    execute(
        &mut tester,
        php_array!["class" => OBJECT1, "--no-persistence" => true, "--all-fields" => true],
    );

    test.assert_file_from_maker_same_as_expected_file(
        "can_create_factory_for_not_persisted_class",
        &test.temp_file("src/Factory/Object1Factory.php"),
    );
}

#[test]
fn can_create_factory_without_hints() {
    let test = test();
    let mut tester = make_factory_command_tester(&test, Some("maker_no_hints"));

    execute(
        &mut tester,
        php_array!["class" => OBJECT1, "--no-persistence" => true, "--all-fields" => true],
    );

    test.assert_file_from_maker_same_as_expected_file(
        "can_create_factory_without_hints",
        &test.temp_file("src/Factory/Object1Factory.php"),
    );
}

#[test]
fn can_create_factory_for_not_persisted_class_interactively() {
    let test = test();
    let mut tester = make_factory_command_tester(&test, None);

    tester.set_inputs(["Foo", OBJECT1]); // "Foo" will generate a validation error
    execute(&mut tester, php_array!["--no-persistence" => true]);

    let output = display(&mut tester);

    assert_contains("Not persisted fully qualified class name to create a factory for:", &output);
    assert_contains("[ERROR] Given class \"Foo\" does not exist", &output);

    assert_file_exists(&test.temp_file("src/Factory/Object1Factory.php"));
}

/// `can_customize_namespace*()`: the factory of `GenericEntity` made with
/// `$input`, in `$file` with the namespace `$namespace`.
fn customize_namespace(input: PhpArray, file: &str, namespace: &str) {
    let test = test();
    let mut tester = make_factory_command_tester(&test, None);

    tester.set_inputs([GENERIC_ENTITY]);
    execute(&mut tester, input);

    let expected_file = test.temp_file(file);
    assert_file_exists(&expected_file);
    assert_contains(namespace, &fs::read_to_string(&expected_file).unwrap_or_default());
}

#[test]
fn can_customize_namespace() {
    customize_namespace(
        php_array!["--namespace" => "My\\Namespace"],
        "src/My/Namespace/GenericEntityFactory.php",
        "namespace App\\My\\Namespace;",
    );
}

#[test]
fn can_customize_namespace_with_test_flag() {
    customize_namespace(
        php_array!["--namespace" => "My\\Namespace", "--test" => true],
        "tests/My/Namespace/GenericEntityFactory.php",
        "namespace App\\Tests\\My\\Namespace;",
    );
}

#[test]
fn can_customize_namespace_with_root_namespace_prefix() {
    customize_namespace(
        php_array!["--namespace" => "App\\My\\Namespace"],
        "src/My/Namespace/GenericEntityFactory.php",
        "namespace App\\My\\Namespace;",
    );
}

#[test]
fn can_customize_namespace_with_test_flag_with_root_namespace_prefix() {
    customize_namespace(
        php_array!["--namespace" => "App\\Tests\\My\\Namespace", "--test" => true],
        "tests/My/Namespace/GenericEntityFactory.php",
        "namespace App\\Tests\\My\\Namespace;",
    );
}

/// `documentProvider()`.
#[rstest]
#[case::document(GENERIC_DOCUMENT, "GenericDocumentFactory")]
#[case::embedded_document(WITH_EMBEDDABLE_DOCUMENT, "WithEmbeddableDocumentFactory")]
fn can_create_factory_for_odm(#[case] class: &str, #[case] file: &str) {
    requires_mongo!();
    let test = set_up(MakerTest::new(CLASS, globals_with_mongo()));
    let mut tester = make_factory_command_tester(&test, None);

    tester.set_inputs([class]);
    execute(&mut tester, PhpArray::new());

    assert_file_exists(&test.temp_file(&format!("src/Factory/{file}.php")));
}

#[test]
fn can_create_all_factories_for_doctrine_objects() {
    let test = set_up(MakerTest::new(CLASS, globals_with_mongo()));
    let mut tester = make_factory_command_tester(&test, None);

    let inputs = ["All"]; // which factory to generate?

    tester.set_inputs(inputs);
    execute(&mut tester, PhpArray::new());

    // DATABASE_URL is set
    let mut expected_factories = vec![
        "EmbeddableFactory",
        "GenericEntityFactory",
        "GlobalEntityFactory",
        "WithEmbeddableEntityFactory",
    ];

    if mongo_url().is_some() {
        expected_factories.extend([
            "GenericDocumentFactory",
            "GlobalDocumentFactory",
            "WithEmbeddableDocumentFactory",
        ]);
    }

    for expected_factory in expected_factories {
        assert_file_exists(&test.temp_file(&format!("src/Factory/{expected_factory}.php")));
    }
}

#[test]
fn can_create_factory_with_auto_activated_not_persisted_option() {
    let test = set_up(MakerTest::new(CLASS, globals_without_persistence()));
    let mut tester = make_factory_command_tester(&test, None);

    execute(&mut tester, php_array!["class" => GENERIC_ENTITY]);

    let output = display(&mut tester);
    assert_contains("Note: Doctrine not enabled: auto-activating --no-persistence option.", &output);

    test.assert_file_from_maker_same_as_expected_file(
        "can_create_factory_with_auto_activated_not_persisted_option",
        &test.temp_file("src/Factory/GenericEntityFactory.php"),
    );
}

#[test]
fn can_create_factory_with_all_fields() {
    let test = test();
    let mut tester = make_factory_command_tester(&test, None);

    execute(&mut tester, php_array!["class" => GENERIC_ENTITY, "--all-fields" => true]);

    test.assert_file_from_maker_same_as_expected_file(
        "can_create_factory_with_all_fields",
        &test.temp_file("src/Factory/GenericEntityFactory.php"),
    );
}

/// `objectsWithEmbeddableProvider()`: `orm` with `DATABASE_URL`, `odm`
/// with `MONGO_URL`.
#[rstest]
#[case::orm(WITH_EMBEDDABLE_ENTITY, "WithEmbeddableEntityFactory", false)]
#[case::odm(WITH_EMBEDDABLE_DOCUMENT, "WithEmbeddableDocumentFactory", true)]
fn can_create_factory_with_embeddable(
    #[case] object_class: &str,
    #[case] object_factory_name: &str,
    #[case] odm: bool,
) {
    if odm {
        requires_mongo!();
    }
    let test = set_up(MakerTest::new(CLASS, if odm { globals_with_mongo() } else { globals() }));
    let mut tester = make_factory_command_tester(&test, None);

    execute(&mut tester, php_array!["class" => object_class, "--all-fields" => true]);

    assert_file_exists(&test.temp_file("src/Factory/EmbeddableFactory.php"));
    test.assert_file_from_maker_same_as_expected_file(
        &format!(
            "can_create_factory_with_embeddable_with_data_set_{}",
            if odm { "odm" } else { "orm" }
        ),
        &test.temp_file(&format!("src/Factory/{object_factory_name}.php")),
    );
}

#[test]
fn can_create_factory_with_nested_embeddable() {
    let test = test();
    let mut tester = make_factory_command_tester(&test, None);

    execute(
        &mut tester,
        php_array!["class" => WITH_NESTED_EMBEDDABLE_ENTITY, "--all-fields" => true],
    );

    assert_file_exists(&test.temp_file("src/Factory/NestedEmbeddableFactory.php"));
    assert_file_exists(&test.temp_file("src/Factory/EmbeddableFactory.php"));
    test.assert_file_from_maker_same_as_expected_file(
        "can_create_factory_with_nested_embeddable",
        &test.temp_file("src/Factory/WithNestedEmbeddableEntityFactory.php"),
    );
}

#[test]
fn can_create_factory_with_optional_defaults_for_nullable_properties() {
    let test = test();
    let mut tester = make_factory_command_tester(&test, None);

    execute(
        &mut tester,
        php_array![
            "class" => OBJECT_WITH_NULLABLE_PROPERTIES,
            "--no-persistence" => true,
            "--all-fields" => true,
        ],
    );

    test.assert_file_from_maker_same_as_expected_file(
        "can_create_factory_with_optional_defaults_for_nullable_properties",
        &test.temp_file("src/Factory/ObjectWithNullablePropertiesFactory.php"),
    );
}

#[test]
fn can_create_factory_with_default_enum() {
    let test = test();
    let mut tester = make_factory_command_tester(&test, None);

    execute(&mut tester, php_array!["class" => OBJECT_WITH_ENUM, "--no-persistence" => true]);

    test.assert_file_from_maker_same_as_expected_file(
        "can_create_factory_with_default_enum",
        &test.temp_file("src/Factory/ObjectWithEnumFactory.php"),
    );
}

/// `objectsWithEnumArraysProvider()`: `orm` with `DATABASE_URL`, `odm`
/// with `MONGO_URL`.
#[rstest]
#[case::orm(WITH_ENUM_ARRAYS_ENTITY, "WithEnumArraysEntityFactory", false)]
#[case::odm(WITH_ENUM_ARRAYS_DOCUMENT, "WithEnumArraysDocumentFactory", true)]
fn can_create_factory_with_enum_arrays(
    #[case] object_class: &str,
    #[case] object_factory_name: &str,
    #[case] odm: bool,
) {
    if odm {
        requires_mongo!();
    }
    let test = set_up(MakerTest::new(CLASS, if odm { globals_with_mongo() } else { globals() }));
    let mut tester = make_factory_command_tester(&test, None);

    execute(&mut tester, php_array!["class" => object_class]);

    test.assert_file_from_maker_same_as_expected_file(
        &format!(
            "can_create_factory_with_enum_arrays_with_data_set_{}",
            if odm { "odm" } else { "orm" }
        ),
        &test.temp_file(&format!("src/Factory/{object_factory_name}.php")),
    );
}

#[test]
fn does_not_initialize_non_settable() {
    let test = test();
    let mut tester = make_factory_command_tester(&test, None);

    execute(
        &mut tester,
        php_array!["class" => OBJECT_WITH_NON_WRITEABLE, "--no-persistence" => true],
    );

    test.assert_file_from_maker_same_as_expected_file(
        "does_not_initialize_non_settable",
        &test.temp_file("src/Factory/ObjectWithNonWriteableFactory.php"),
    );
}

#[test]
fn does_force_initialization_of_non_settable_with_always_force() {
    let test = test();
    let mut tester = make_factory_command_tester(&test, Some("always_force"));

    execute(
        &mut tester,
        php_array!["class" => OBJECT_WITH_NON_WRITEABLE, "--no-persistence" => true],
    );

    test.assert_file_from_maker_same_as_expected_file(
        "does_force_initialization_of_non_settable_with_always_force",
        &test.temp_file("src/Factory/ObjectWithNonWriteableFactory.php"),
    );
}

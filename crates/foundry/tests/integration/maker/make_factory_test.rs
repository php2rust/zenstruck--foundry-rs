//! Port of `MakeFactoryTest`.
//!
//! Upstream: zenstruck/foundry tests/Integration/Maker/MakeFactoryTest.php

use std::fs;

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_zenstruck_foundry::maker::factory::factory_generator::FactoryGenerator;
use rstest::rstest;
use symfony_console::tester::command_tester::ExecuteOptions;

use super::{
    MakerTest, MakerTester, assert_contains, assert_file_exists,
    assert_file_from_maker_same_as_expected_file, input, remove_dir, temp_file,
};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::{Persistence, project_dir};

const CLASS: &str = "Zenstruck\\Foundry\\Tests\\Integration\\Maker\\MakeFactoryTest";
const TEST_NOTE: &str =
    "Note: pass --test if you want to generate factories in your tests/ directory";
const GENERIC_ENTITY: &str = "Entity\\GenericEntity";

/// `Zenstruck\Foundry\Tests\Fixture\$name`.
fn fixture(name: &str) -> String {
    format!("Zenstruck\\Foundry\\Tests\\Fixture\\{name}")
}

/// `$this->makeFactoryCommandTester(['environment' => $environment])`, in
/// a test with these persistence layers.
fn tester_in(persistence: Persistence, environment: Option<&str>) -> (MakerTest, MakerTester) {
    let test = MakerTest::new(CLASS, persistence);
    let tester = test.command_tester("make:factory", environment);
    (test, tester)
}

/// `$this->makeFactoryCommandTester()`, with Doctrine ORM.
fn tester() -> (MakerTest, MakerTester) {
    tester_in(Persistence::Orm, None)
}

/// `['class' => $class, ...$flags]`.
fn arguments(class: &str, flags: &[&str]) -> PhpArray {
    input("class", &fixture(class), flags)
}

#[test]
fn can_create_factory() {
    let (_test, mut tester) = tester();

    tester.execute(arguments("Entity\\Category", &[]));

    assert_contains(TEST_NOTE, &tester.display());
    assert_file_from_maker_same_as_expected_file(
        "can_create_factory",
        "src/Factory/CategoryFactory.php",
    );
}

#[test]
fn can_create_factory_with_uid() {
    let (_test, mut tester) = tester();

    tester.execute(arguments("Entity\\WithUidColumn", &[]));

    assert_contains(TEST_NOTE, &tester.display());
    assert_file_from_maker_same_as_expected_file(
        "can_create_factory_with_uid",
        "src/Factory/WithUidColumnFactory.php",
    );
}

#[test]
fn can_create_factory_with_jsonb() {
    let (_test, mut tester) = tester_in(Persistence::Orm, Some("maker_jsonb"));

    tester.execute(arguments("Maker\\Entity\\WithJsonbColumn", &[]));

    assert_file_from_maker_same_as_expected_file(
        "can_create_factory_with_jsonb",
        "src/Factory/WithJsonbColumnFactory.php",
    );
}

#[test]
fn can_create_factory_interactively() {
    let (_test, mut tester) = tester();

    tester.set_inputs(&[
        &fixture("Entity\\Contact"), // which class to create a factory for?
        "yes",                       // should create PostFactory for Contact::$address?
    ]);
    ok(tester.try_execute(
        PhpArray::new(),
        ExecuteOptions {
            interactive: Some(true),
            ..ExecuteOptions::default()
        },
    ));

    assert_contains(
        "A factory for class \"Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\Address\" is missing for field Contact::$address. Do you want to create it?",
        &tester.display(),
    );
    assert_file_exists("src/Factory/AddressFactory.php");
    assert_file_from_maker_same_as_expected_file(
        "can_create_factory_interactively",
        "src/Factory/ContactFactory.php",
    );
}

#[test]
fn can_create_factory_in_test_dir() {
    let (_test, mut tester) = tester();

    tester.execute(arguments("Entity\\Category", &["--test"]));

    assert_file_exists("tests/Factory/CategoryFactory.php");
}

/// The empty file of a static analysis tool, removed after the test.
struct ScaTool(String);

impl ScaTool {
    /// `$this->emulateSCAToolEnabled($scaToolFilePath)`.
    fn emulate(path: &str) -> Self {
        let path = format!("{}{path}", project_dir());
        let (directory, _) = path.rsplit_once('/').unwrap();
        fs::create_dir_all(directory).unwrap();
        fs::write(&path, b"").unwrap();
        Self(path)
    }
}

impl Drop for ScaTool {
    fn drop(&mut self) {
        let (package, _) = self.0.rsplit_once('/').unwrap();
        let (vendor, _) = package.rsplit_once('/').unwrap();
        remove_dir(vendor.as_ref());
    }
}

#[rstest]
#[case::phpstan("phpstan", FactoryGenerator::PHPSTAN_PATH)]
#[case::psalm("psalm", FactoryGenerator::PSALM_PATH)]
fn can_create_factory_with_static_analysis_annotations(
    #[case] data_set: &str,
    #[case] sca_tool: &str,
) {
    let (_test, mut tester) = tester();
    let _sca_tool = ScaTool::emulate(sca_tool);

    tester.execute(arguments("Entity\\Category", &["--test", "--with-phpdoc"]));

    assert_file_from_maker_same_as_expected_file(
        &format!("can_create_factory_with_static_analysis_annotations_with_data_set_{data_set}"),
        "tests/Factory/CategoryFactory.php",
    );
}

#[test]
fn can_create_factory_for_entity_with_repository() {
    let (_test, mut tester) = tester();

    tester.execute(arguments(GENERIC_ENTITY, &["--with-phpdoc"]));

    assert_file_from_maker_same_as_expected_file(
        "can_create_factory_for_entity_with_repository",
        "src/Factory/GenericEntityFactory.php",
    );
}

#[test]
fn invalid_entity_throws_exception() {
    let (_test, mut tester) = tester();

    let e = tester
        .try_execute(input("class", "Invalid", &[]), ExecuteOptions::default())
        .expect_err("Exception not thrown.");

    assert_eq!(
        "Symfony\\Bundle\\MakerBundle\\Exception\\RuntimeCommandException",
        e.class
    );
    assert_eq!("Class \"Invalid\" not found.", e.message.to_string_lossy());
    assert!(!temp_file("src/Factory/InvalidFactory.php").exists());
}

#[test]
fn can_create_factory_for_not_persisted_class() {
    let (_test, mut tester) = tester();

    tester.execute(arguments("Object1", &["--no-persistence", "--all-fields"]));

    assert_file_from_maker_same_as_expected_file(
        "can_create_factory_for_not_persisted_class",
        "src/Factory/Object1Factory.php",
    );
}

#[test]
fn can_create_factory_without_hints() {
    let (_test, mut tester) = tester_in(Persistence::Orm, Some("maker_no_hints"));

    tester.execute(arguments("Object1", &["--no-persistence", "--all-fields"]));

    assert_file_from_maker_same_as_expected_file(
        "can_create_factory_without_hints",
        "src/Factory/Object1Factory.php",
    );
}

#[test]
fn can_create_factory_for_not_persisted_class_interactively() {
    let (_test, mut tester) = tester();

    // "Foo" will generate a validation error
    tester.set_inputs(&["Foo", &fixture("Object1")]);
    tester.execute(php_array!["--no-persistence" => true]);

    let output = tester.display();
    assert_contains(
        "Not persisted fully qualified class name to create a factory for:",
        &output,
    );
    assert_contains("[ERROR] Given class \"Foo\" does not exist", &output);
    assert_file_exists("src/Factory/Object1Factory.php");
}

/// Chooses `GenericEntity`, with this `--namespace`.
#[track_caller]
fn assert_customized_namespace(namespace: &str, flags: &[&str], file: &str, expected: &str) {
    let (_test, mut tester) = tester();

    let mut arguments = php_array!["--namespace" => namespace];
    for flag in flags {
        arguments.insert(*flag, Value::Bool(true));
    }
    tester.set_inputs(&[&fixture(GENERIC_ENTITY)]);
    tester.execute(arguments);

    assert_file_exists(file);
    assert_contains(
        &format!("namespace {expected};"),
        &fs::read_to_string(temp_file(file)).unwrap(),
    );
}

#[test]
fn can_customize_namespace() {
    assert_customized_namespace(
        "My\\Namespace",
        &[],
        "src/My/Namespace/GenericEntityFactory.php",
        "App\\My\\Namespace",
    );
}

#[test]
fn can_customize_namespace_with_test_flag() {
    assert_customized_namespace(
        "My\\Namespace",
        &["--test"],
        "tests/My/Namespace/GenericEntityFactory.php",
        "App\\Tests\\My\\Namespace",
    );
}

#[test]
fn can_customize_namespace_with_root_namespace_prefix() {
    assert_customized_namespace(
        "App\\My\\Namespace",
        &[],
        "src/My/Namespace/GenericEntityFactory.php",
        "App\\My\\Namespace",
    );
}

#[test]
fn can_customize_namespace_with_test_flag_with_root_namespace_prefix() {
    assert_customized_namespace(
        "App\\Tests\\My\\Namespace",
        &["--test"],
        "tests/My/Namespace/GenericEntityFactory.php",
        "App\\Tests\\My\\Namespace",
    );
}

#[rstest]
#[case::document("Document\\GenericDocument", "GenericDocumentFactory")]
#[case::embedded_document("Document\\WithEmbeddableDocument", "WithEmbeddableDocumentFactory")]
fn can_create_factory_for_odm(#[case] class: &str, #[case] file: &str) {
    let (_test, mut tester) = tester_in(Persistence::Mongo, None);

    tester.set_inputs(&[&fixture(class)]);
    tester.execute(PhpArray::new());

    assert_file_exists(&format!("src/Factory/{file}.php"));
}

#[rstest]
#[case::orm(Persistence::Orm)]
#[case::odm(Persistence::Mongo)]
#[case::orm_and_odm(Persistence::OrmAndMongo)]
fn can_create_all_factories_for_doctrine_objects(#[case] persistence: Persistence) {
    let (_test, mut tester) = tester_in(persistence, None);

    // which factory to generate?
    tester.set_inputs(&["All"]);
    tester.execute(PhpArray::new());

    let mut expected_factories = Vec::new();
    if persistence.has_orm() {
        expected_factories.extend([
            "EmbeddableFactory",
            "GenericEntityFactory",
            "GlobalEntityFactory",
            "WithEmbeddableEntityFactory",
        ]);
    }
    if persistence.has_mongo() {
        expected_factories.extend([
            "GenericDocumentFactory",
            "GlobalDocumentFactory",
            "WithEmbeddableDocumentFactory",
        ]);
    }
    for expected_factory in expected_factories {
        assert_file_exists(&format!("src/Factory/{expected_factory}.php"));
    }
}

#[test]
fn can_create_factory_with_auto_activated_not_persisted_option() {
    let (_test, mut tester) = tester_in(Persistence::None, None);

    tester.execute(arguments(GENERIC_ENTITY, &[]));

    assert_contains(
        "Note: Doctrine not enabled: auto-activating --no-persistence option.",
        &tester.display(),
    );
    assert_file_from_maker_same_as_expected_file(
        "can_create_factory_with_auto_activated_not_persisted_option",
        "src/Factory/GenericEntityFactory.php",
    );
}

#[test]
fn can_create_factory_with_all_fields() {
    let (_test, mut tester) = tester();

    tester.execute(arguments(GENERIC_ENTITY, &["--all-fields"]));

    assert_file_from_maker_same_as_expected_file(
        "can_create_factory_with_all_fields",
        "src/Factory/GenericEntityFactory.php",
    );
}

#[rstest]
#[case::orm(Persistence::Orm, "orm", "Entity", "WithEmbeddableEntity")]
#[case::odm(Persistence::Mongo, "odm", "Document", "WithEmbeddableDocument")]
fn can_create_factory_with_embeddable(
    #[case] persistence: Persistence,
    #[case] data_set: &str,
    #[case] namespace: &str,
    #[case] class: &str,
) {
    let (_test, mut tester) = tester_in(persistence, None);

    tester.execute(arguments(
        &format!("{namespace}\\{class}"),
        &["--all-fields"],
    ));

    assert_file_exists("src/Factory/EmbeddableFactory.php");
    assert_file_from_maker_same_as_expected_file(
        &format!("can_create_factory_with_embeddable_with_data_set_{data_set}"),
        &format!("src/Factory/{class}Factory.php"),
    );
}

#[test]
fn can_create_factory_with_nested_embeddable() {
    let (_test, mut tester) = tester();

    tester.execute(arguments(
        "Entity\\WithNestedEmbeddableEntity",
        &["--all-fields"],
    ));

    assert_file_exists("src/Factory/NestedEmbeddableFactory.php");
    assert_file_exists("src/Factory/EmbeddableFactory.php");
    assert_file_from_maker_same_as_expected_file(
        "can_create_factory_with_nested_embeddable",
        "src/Factory/WithNestedEmbeddableEntityFactory.php",
    );
}

#[test]
fn can_create_factory_with_optional_defaults_for_nullable_properties() {
    let (_test, mut tester) = tester();

    tester.execute(arguments(
        "ObjectWithNullableProperties",
        &["--no-persistence", "--all-fields"],
    ));

    assert_file_from_maker_same_as_expected_file(
        "can_create_factory_with_optional_defaults_for_nullable_properties",
        "src/Factory/ObjectWithNullablePropertiesFactory.php",
    );
}

#[test]
fn can_create_factory_with_defaults_guessed_from_field_names() {
    let (_test, mut tester) = tester();

    tester.execute(arguments(
        "Entity\\WithGuessableFieldNames",
        &["--all-fields"],
    ));

    assert_file_from_maker_same_as_expected_file(
        "can_create_factory_with_defaults_guessed_from_field_names",
        "src/Factory/WithGuessableFieldNamesFactory.php",
    );
}

#[test]
fn can_create_factory_for_not_persisted_class_with_defaults_guessed_from_property_names() {
    let (_test, mut tester) = tester();

    tester.execute(arguments(
        "ObjectWithGuessablePropertyNames",
        &["--no-persistence"],
    ));

    assert_file_from_maker_same_as_expected_file(
        "can_create_factory_for_not_persisted_class_with_defaults_guessed_from_property_names",
        "src/Factory/ObjectWithGuessablePropertyNamesFactory.php",
    );
}

#[test]
fn can_create_factory_with_default_enum() {
    let (_test, mut tester) = tester();

    tester.execute(arguments("ObjectWithEnum", &["--no-persistence"]));

    assert_file_from_maker_same_as_expected_file(
        "can_create_factory_with_default_enum",
        "src/Factory/ObjectWithEnumFactory.php",
    );
}

#[rstest]
#[case::orm(Persistence::Orm, "orm", "Entity", "WithEnumArraysEntity")]
#[case::odm(Persistence::Mongo, "odm", "Document", "WithEnumArraysDocument")]
fn can_create_factory_with_enum_arrays(
    #[case] persistence: Persistence,
    #[case] data_set: &str,
    #[case] namespace: &str,
    #[case] class: &str,
) {
    let (_test, mut tester) = tester_in(persistence, None);

    tester.execute(arguments(&format!("{namespace}\\{class}"), &[]));

    assert_file_from_maker_same_as_expected_file(
        &format!("can_create_factory_with_enum_arrays_with_data_set_{data_set}"),
        &format!("src/Factory/{class}Factory.php"),
    );
}

#[rstest]
#[case::orm(Persistence::Orm, "orm", "Entity", "WithUniqueFieldsEntity")]
#[case::odm(Persistence::Mongo, "odm", "Document", "WithUniqueFieldsDocument")]
fn can_create_factory_with_unique_fields(
    #[case] persistence: Persistence,
    #[case] data_set: &str,
    #[case] namespace: &str,
    #[case] class: &str,
) {
    let (_test, mut tester) = tester_in(persistence, None);

    tester.execute(arguments(
        &format!("{namespace}\\{class}"),
        &["--all-fields"],
    ));

    assert_file_from_maker_same_as_expected_file(
        &format!("can_create_factory_with_unique_fields_with_data_set_{data_set}"),
        &format!("src/Factory/{class}Factory.php"),
    );
}

#[test]
fn does_not_initialize_non_settable() {
    let (_test, mut tester) = tester();

    tester.execute(arguments("ObjectWithNonWriteable", &["--no-persistence"]));

    assert_file_from_maker_same_as_expected_file(
        "does_not_initialize_non_settable",
        "src/Factory/ObjectWithNonWriteableFactory.php",
    );
}

#[test]
fn does_force_initialization_of_non_settable_with_always_force() {
    let (_test, mut tester) = tester_in(Persistence::Orm, Some("always_force"));

    tester.execute(arguments("ObjectWithNonWriteable", &["--no-persistence"]));

    assert_file_from_maker_same_as_expected_file(
        "does_force_initialization_of_non_settable_with_always_force",
        "src/Factory/ObjectWithNonWriteableFactory.php",
    );
}

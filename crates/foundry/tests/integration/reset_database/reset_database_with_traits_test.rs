//! Upstream: zenstruck/foundry tests/Integration/ResetDatabase/ResetDatabaseWithTraitsTest.php tests/Integration/ResetDatabase/ResetDatabaseTestCase.php

use std::sync::atomic::Ordering;

use foundry::factory::Factory;
use php_value::{PhpArray, php_array};
use php2rust_doctrine_dbal::schema::AbstractSchemaManager as _;
use php2rust_doctrine_orm::run_now::run_now;
use symfony_console::application::Application as BaseApplication;
use symfony_console::exception::ConsoleError;
use symfony_console::input::input::Input;
use symfony_console::output::output::BufferedOutput;
use symfony_framework_bundle::console::application::Application;

use super::test_class;
use crate::fixture::factories::GenericEntityFactory;
use crate::fixture::reset_database::{
    CALLED_BEFORE_EACH_TEST, CALLED_BEFORE_FIRST_TEST, MONGO_CALLED_BEFORE_EACH_TEST,
    OrmResetterDecorator,
};
use crate::fixture::{create_one, new};
use crate::integration::orm::edge_case::entity_manager;
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, TestClass};
use crate::kernel::globals_with_mongo;
use crate::kernel::own_process::in_own_process;
use crate::requires_mongo;

/// `ResetDatabaseWithTraitsTest::class`.
const CLASS: &str =
    "Zenstruck\\Foundry\\Tests\\Integration\\ResetDatabase\\ResetDatabaseWithTraitsTest";

/// `ResetDatabaseWithTraitsTest` (`use Factories, ResetDatabase;`).
fn test() -> KernelTest {
    KernelTest::start(&test_class(CLASS))
}

/// `GenericEntityFactory::assert()->count($count)`.
#[track_caller]
fn assert_count(count: i64) {
    let factory = new::<GenericEntityFactory>();
    ok(ok(Factory::assert(factory.definition())).count(count, &PhpArray::new()));
}

#[test]
fn it_generates_valid_schema() {
    let test = test();
    let kernel = test
        .case
        .boot_kernel(&PhpArray::new())
        .expect("bootKernel()");
    let mut application: BaseApplication =
        ok(Application::new(kernel).map_err(ConsoleError::into_thrown)).into();
    application.set_auto_exit(false);

    let mut input = ok(Input::array(
        php_array!["command" => "doctrine:schema:validate", "-v" => true],
        None,
    )
    .map_err(ConsoleError::into_thrown));
    let mut output = BufferedOutput::new(None, false, None);
    let exit = ok(application
        .run(&mut input, &mut output)
        .map_err(ConsoleError::into_thrown));

    // Don't know why sqlite always generate those requests with the derived entity
    let command_output = output.fetch();
    assert_eq!(2, exit, "Schema is not valid: {command_output}");
    for expected in [
        "5 schema diff(s) detected",
        "CREATE TEMPORARY TABLE __temp__edge_case_derived_id_inverse_side",
        "DROP TABLE edge_case_derived_id_inverse_side;",
        "CREATE TABLE edge_case_derived_id_inverse_side",
        "INSERT INTO edge_case_derived_id_inverse_side",
        "DROP TABLE __temp__edge_case_derived_id_inverse_side;",
    ] {
        assert!(
            command_output.contains(expected),
            "{expected:?} in {command_output}"
        );
    }
    drop(test);
}

#[test]
fn it_resets_with_the_expected_mode() {
    let _test = test();
    let em = entity_manager();
    let migrations_table = run_now(async {
        let schema_manager = em
            .get_connection()
            .create_schema_manager()
            .await
            .expect("createSchemaManager()");
        Ok(schema_manager
            .tables_exist(&["doctrine_migration_versions"])
            .await
            .expect("tablesExist()"))
    });

    assert!(!ok(migrations_table));
}

/// `it_can_store_object()`.
fn store_object() {
    let _test = test();
    assert_count(0);
    create_one::<GenericEntityFactory>(PhpArray::new());
    assert_count(1);
}

#[test]
fn it_can_store_object() {
    store_object();
}

#[test]
fn it_still_starts_from_fresh_db() {
    store_object();

    let _test = test();
    assert_count(0);
}

/// `can_extend_orm_reset_mechanism_first()`.
fn extend_orm_reset_mechanism_first() {
    let _test = test();
    assert!(CALLED_BEFORE_FIRST_TEST.load(Ordering::SeqCst));
    assert!(CALLED_BEFORE_EACH_TEST.load(Ordering::SeqCst));

    OrmResetterDecorator::reset();
}

#[test]
fn can_extend_orm_reset_mechanism_first() {
    in_own_process(
        module_path!(),
        "can_extend_orm_reset_mechanism_first",
        None,
        extend_orm_reset_mechanism_first,
    );
}

#[test]
fn can_extend_orm_reset_mechanism_second() {
    in_own_process(
        module_path!(),
        "can_extend_orm_reset_mechanism_second",
        None,
        || {
            extend_orm_reset_mechanism_first();

            let _test = test();
            assert!(!CALLED_BEFORE_FIRST_TEST.load(Ordering::SeqCst));
            assert!(CALLED_BEFORE_EACH_TEST.load(Ordering::SeqCst));
        },
    );
}

#[test]
fn can_extend_mongo_reset_mechanism_first() {
    requires_mongo!();
    let _test = KernelTest::start(&TestClass {
        globals: globals_with_mongo(),
        ..test_class(CLASS)
    });

    assert!(MONGO_CALLED_BEFORE_EACH_TEST.load(Ordering::SeqCst));
}

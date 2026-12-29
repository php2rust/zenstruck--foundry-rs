//! Upstream: zenstruck/foundry tests/Integration/ResetDatabase/ResetDatabaseTestCase.php

use std::sync::atomic::Ordering;

use php2rs_compatibility_tools::value::{PhpArray, php_array};
use php2rs_doctrine_dbal::schema::AbstractSchemaManager as _;
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_zenstruck_foundry::factory::{Factory, FactoryDefinition};
use symfony_console::application::Application as BaseApplication;
use symfony_console::exception::ConsoleError;
use symfony_console::input::input::Input;
use symfony_console::output::output::BufferedOutput;
use symfony_framework_bundle::console::application::Application;

use super::{Class, test_class};
use crate::fixture::documents::GenericDocumentFactory;
use crate::fixture::factories::GenericEntityFactory;
use crate::fixture::reset_database::{
    CALLED_BEFORE_EACH_TEST, CALLED_BEFORE_FIRST_TEST, MONGO_CALLED_BEFORE_EACH_TEST,
    OrmResetterDecorator,
};
use crate::fixture::{create_one, new};
use crate::integration::orm::edge_case::entity_manager;
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::KernelTest;
use crate::kernel::own_process::in_own_process;
use crate::kernel::uses_sqlite;

/// `ResetDatabaseWithTraitsTest` (`use Factories, ResetDatabase;`).
fn test(class: Class) -> KernelTest {
    KernelTest::start(&test_class(class))
}

/// `$factory::assert()->count($count)`.
#[track_caller]
fn assert_count<F: FactoryDefinition + Default>(count: i64) {
    ok(ok(Factory::assert(new::<F>().definition())).count(count, &PhpArray::new()));
}

/// `it_generates_valid_schema()`.
pub fn it_generates_valid_schema(class: Class) {
    let test = test(class);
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

    let command_output = output.fetch();
    if !uses_sqlite() {
        assert_eq!(0, exit, "Schema is not valid: {command_output}");
        drop(test);
        return;
    }

    // Don't know why sqlite always generate those requests with the derived entity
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

/// `it_resets_with_the_expected_mode()`.
pub fn it_resets_with_the_expected_mode(class: Class) {
    let _test = test(class);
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
fn store_object(class: Class) {
    let _test = test(class);
    assert_count::<GenericEntityFactory>(0);
    create_one::<GenericEntityFactory>(PhpArray::new());
    assert_count::<GenericEntityFactory>(1);

    assert_count::<GenericDocumentFactory>(0);
    create_one::<GenericDocumentFactory>(PhpArray::new());
    assert_count::<GenericDocumentFactory>(1);
}

/// `it_can_store_object()`.
pub fn it_can_store_object(class: Class) {
    store_object(class);
}

/// `it_still_starts_from_fresh_db()`.
pub fn it_still_starts_from_fresh_db(class: Class) {
    store_object(class);

    let _test = test(class);
    assert_count::<GenericEntityFactory>(0);
    assert_count::<GenericDocumentFactory>(0);
}

/// `can_extend_orm_reset_mechanism_first()`.
fn extend_orm_reset_mechanism_first(class: Class) {
    let _test = test(class);
    assert!(CALLED_BEFORE_FIRST_TEST.load(Ordering::SeqCst));
    assert!(CALLED_BEFORE_EACH_TEST.load(Ordering::SeqCst));

    OrmResetterDecorator::reset();
}

/// `can_extend_orm_reset_mechanism_first()`.
pub fn can_extend_orm_reset_mechanism_first(class: Class) {
    in_own_process(
        class.module,
        "can_extend_orm_reset_mechanism_first",
        None,
        || extend_orm_reset_mechanism_first(class),
    );
}

/// `can_extend_orm_reset_mechanism_second()`.
pub fn can_extend_orm_reset_mechanism_second(class: Class) {
    in_own_process(
        class.module,
        "can_extend_orm_reset_mechanism_second",
        None,
        || {
            extend_orm_reset_mechanism_first(class);

            let _test = test(class);
            assert!(!CALLED_BEFORE_FIRST_TEST.load(Ordering::SeqCst));
            assert!(CALLED_BEFORE_EACH_TEST.load(Ordering::SeqCst));
        },
    );
}

/// `can_extend_mongo_reset_mechanism_first()`.
pub fn can_extend_mongo_reset_mechanism_first(class: Class) {
    in_own_process(
        class.module,
        "can_extend_mongo_reset_mechanism_first",
        None,
        || {
            let _test = test(class);
            assert!(MONGO_CALLED_BEFORE_EACH_TEST.load(Ordering::SeqCst));
        },
    );
}

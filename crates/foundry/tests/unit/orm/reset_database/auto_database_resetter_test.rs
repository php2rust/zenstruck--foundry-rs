//! Port of `Tests\Unit\ORM\ResetDatabase\AutoDatabaseResetterTest`: the
//! test that needs no Doctrine Migrations.
//!
//! Upstream: zenstruck/foundry tests/Unit/ORM/ResetDatabase/AutoDatabaseResetterTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_zenstruck_foundry::orm::reset_database::auto_database_resetter::AutoDatabaseResetter;

fn auto_database_resetter(dependency_factory: Value) -> AutoDatabaseResetter {
    AutoDatabaseResetter::new(
        Value::Null,
        vec!["default".to_owned()],
        vec!["default".to_owned()],
        dependency_factory,
    )
}

/// PHP asserts the class of the inner resetter; here its type says it.
#[test]
fn it_resets_the_schema_without_the_migrations_bundle() {
    assert!(auto_database_resetter(Value::Null).inner().is_ok());
}

/// Not in upstream: Doctrine Migrations is not ported.
#[test]
fn it_gives_an_error_with_the_migrations_bundle() {
    let error = auto_database_resetter(Value::from(true))
        .inner()
        .unwrap_err();
    assert_eq!("LogicException", error.class.as_str());
    assert_eq!(
        "Resetting the database of an app with Doctrine Migrations is not ported",
        error.message.to_string_lossy()
    );
}

//! Upstream: zenstruck/foundry tests/Integration/ORM/RefreshDirtyCheckTest.php

use php2rs_compatibility_tools::value::{Value, php_array};
use php2rs_zenstruck_foundry::configuration::Configuration;
use php2rs_zenstruck_foundry::factory::{Attributes, Factory};
use php2rs_zenstruck_foundry::persistence::functions::{persistent_factory, refresh};

use crate::fixture::classes::GENERIC_ENTITY;
use crate::fixture::{call, entity, s};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// `RefreshDirtyCheckTest` (`use Factories, RequiresORM, ResetDatabase;`).
const CLASS: &str = "Zenstruck\\Foundry\\Tests\\Integration\\ORM\\RefreshDirtyCheckTest";

/// The subclasses of `RefreshObjectFailed`.
const REFRESH_OBJECT_FAILED: [&str; 2] = [
    "Zenstruck\\Foundry\\Persistence\\Exception\\ObjectHasUnsavedChanges",
    "Zenstruck\\Foundry\\Persistence\\Exception\\ObjectNoLongerExist",
];

#[test]
fn modifications_before_and_after_a_dirty_refresh_are_all_flushed() {
    let _test = KernelTest::new(CLASS, Traits::FactoriesAndResetDatabase);

    let factory = ok(persistent_factory(GENERIC_ENTITY, Attributes::default()));
    let object = ok(factory.create_object(Attributes::Array(php_array![
        "prop1" => "original",
        "bool" => false,
    ])));
    call(&object, "setProp1", &[s("changed")]);

    match refresh(&object) {
        Ok(_) => panic!("refresh() should have refused: there are unsaved changes"),
        // `catch (RefreshObjectFailed)`
        Err(e) => assert!(
            REFRESH_OBJECT_FAILED.contains(&e.class.as_str()),
            "{}",
            e.class
        ),
    }

    entity(&object).set("bool", Value::Bool(true));
    // `self::getContainer()->get(EntityManagerInterface::class)->flush()`
    for om in ok(ok(Configuration::instance())
        .persistence()
        .and_then(|persistence| persistence.object_managers()))
    {
        ok(om.flush());
    }

    ok(
        ok(Factory::assert(factory.definition())).exists(&Value::from(php_array![
            "prop1" => "changed",
            "bool" => true,
        ])),
    );
}

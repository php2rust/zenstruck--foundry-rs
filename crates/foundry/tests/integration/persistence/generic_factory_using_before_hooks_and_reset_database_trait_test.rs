//! `GenericFactoryUsingBeforeHooksAndResetDatabaseTraitTest`: the tests of
//! `GenericFactoryUsingBeforeHooksTestCase`, whose `setUp()` the trait's
//! `#[Before(1)]` and `#[Before(-1)]` hooks call again (three objects).
//!
//! Upstream: zenstruck/foundry tests/Integration/Persistence/GenericFactoryUsingBeforeHooksAndResetDatabaseTraitTest.php tests/Integration/Persistence/GenericFactoryUsingBeforeHooksTestCase.php tests/Integration/Persistence/GenericFactoryUsingBeforeHooksTrait.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by its factories (Arc)"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_zenstruck_foundry::factory::{Attributes, Factory, FactoryDefinition};

use super::generic_factory_test_case::ok;
use crate::fixture::factories::GenericEntityFactory;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// `GenericEntityFactory::class`.
fn factory() -> Arc<dyn FactoryDefinition> {
    Arc::new(GenericEntityFactory)
}

/// `setUp()`: `GenericEntityFactory::createOne()`.
fn set_up() {
    ok(Factory::create_one(factory(), Attributes::default()));
}

/// The test of `class`: the reset and the boot of Foundry
/// (`#[Before(10)]` and `#[Before(5)]` of the traits), then
/// `beforeSetup()` (`#[Before(1)]`), `setUp()` and `afterSetup()`
/// (`#[Before(-1)]`).
#[track_caller]
pub fn assert_objects(class: &'static str, traits: Traits) {
    let test = KernelTest::new(class, traits);
    set_up();
    set_up();
    set_up();

    ok(ok(Factory::assert(&factory())).count(3, &PhpArray::new()));
    drop(test);
}

/// `GenericFactoryUsingBeforeHooksAndResetDatabaseTraitTest::class`.
const CLASS: &str = "Zenstruck\\Foundry\\Tests\\Integration\\Persistence\\GenericFactoryUsingBeforeHooksAndResetDatabaseTraitTest";

#[test]
fn assert_objects_created() {
    assert_objects(CLASS, Traits::FactoriesAndResetDatabase);
}

#[test]
fn assert_objects_created_2() {
    assert_objects(CLASS, Traits::FactoriesAndResetDatabase);
}

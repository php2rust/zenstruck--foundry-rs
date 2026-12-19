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

use foundry::factory::{Attributes, Factory, FactoryDefinition};
use php_value::PhpArray;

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

/// The test: `#[Before(10)]` `ResetDatabase`, `#[Before(5)]` `Factories`,
/// then `beforeSetup()` (`#[Before(1)]`), `setUp()` and `afterSetup()`
/// (`#[Before(-1)]`).
fn test() -> KernelTest {
    let test = KernelTest::new(
        "Zenstruck\\Foundry\\Tests\\Integration\\Persistence\\GenericFactoryUsingBeforeHooksAndResetDatabaseTraitTest",
        Traits::FactoriesAndResetDatabase,
    );
    set_up();
    set_up();
    set_up();
    test
}

#[test]
fn assert_objects_created() {
    let _test = test();

    ok(ok(Factory::assert(&factory())).count(3, &PhpArray::new()));
}

#[test]
fn assert_objects_created_2() {
    let _test = test();

    ok(ok(Factory::assert(&factory())).count(3, &PhpArray::new()));
}

//! The tests of `GenericFactoryUsingBeforeHooksTestCase`, whose `setUp()` the trait's
//! `#[Before(1)]` and `#[Before(-1)]` hooks call again (three objects).
//!
//! Upstream: zenstruck/foundry tests/Integration/Persistence/GenericFactoryUsingBeforeHooksTestCase.php tests/Integration/Persistence/GenericFactoryUsingBeforeHooksTrait.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by its factories (Arc)"
)]

use std::sync::Arc;

use foundry::factory::{Attributes, Factory, FactoryDefinition};
use php_value::PhpArray;

use super::generic_factory_test_case::ok;
use crate::fixture::factories::GenericEntityFactory;

/// `GenericEntityFactory::class`.
fn factory() -> Arc<dyn FactoryDefinition> {
    Arc::new(GenericEntityFactory)
}

/// `beforeSetup()` (`#[Before(1)]`), `setUp()` and `afterSetup()`
/// (`#[Before(-1)]`): each `GenericEntityFactory::createOne()`.
pub(super) fn set_up() {
    for _ in 0..3 {
        ok(Factory::create_one(factory(), Attributes::default()));
    }
}

/// `GenericEntityFactory::assert()->count(3)`, of `assert_objects_created()`
/// and `assert_objects_created_2()`.
#[track_caller]
pub(super) fn assert_objects_created() {
    ok(ok(Factory::assert(&factory())).count(3, &PhpArray::new()));
}

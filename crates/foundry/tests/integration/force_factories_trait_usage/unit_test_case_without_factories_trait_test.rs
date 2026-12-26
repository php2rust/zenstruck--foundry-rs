//! Upstream: zenstruck/foundry tests/Integration/ForceFactoriesTraitUsage/UnitTestCaseWithoutFactoriesTraitTest.php

use std::sync::Arc;

use php2rs_zenstruck_foundry::factory::{Attributes, Factory};

use crate::fixture::factories::Object1Factory;
use crate::fixture::{assert_throws, register};

#[test]
fn should_throw() {
    register();

    assert_throws(
        Factory::create_one(Arc::new(Object1Factory::default()), Attributes::default()),
        "Zenstruck\\Foundry\\Exception\\FoundryNotBooted",
        "Foundry is not yet booted.",
    );
}

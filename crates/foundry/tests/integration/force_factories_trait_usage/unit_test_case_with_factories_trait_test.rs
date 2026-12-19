//! Upstream: zenstruck/foundry tests/Integration/ForceFactoriesTraitUsage/UnitTestCaseWithFactoriesTraitTest.php

use php_value::PhpArray;

use crate::fixture::factories::Object1Factory;
use crate::fixture::{create_one, factories};

#[test]
fn should_not_throw() {
    let _foundry = factories();

    create_one::<Object1Factory>(PhpArray::new());
}

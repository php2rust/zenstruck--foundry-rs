//! Upstream: zenstruck/foundry tests/Integration/ForceFactoriesTraitUsage/UsingExtension/UnitTestCaseWithoutFactoriesTraitTest.php

use php_value::PhpArray;

use crate::fixture::create_one;
use crate::fixture::factories::Object1Factory;
use crate::kernel::foundry_test::UnitTest;

#[test]
fn should_not_throw() {
    let _test = UnitTest::start(
        "Zenstruck\\Foundry\\Tests\\Integration\\ForceFactoriesTraitUsage\\UsingExtension\\UnitTestCaseWithoutFactoriesTraitTest",
        "should_not_throw",
    );

    create_one::<Object1Factory>(PhpArray::new());
}

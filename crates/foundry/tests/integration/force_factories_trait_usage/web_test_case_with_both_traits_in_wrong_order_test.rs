//! Upstream: zenstruck/foundry tests/Integration/ForceFactoriesTraitUsage/WebTestCaseWithBothTraitsInWrongOrderTest.php

use php2rs_compatibility_tools::value::PhpArray;
use symfony_doctrine_bridge::form::values::ObjectManagerObject;

use super::kernel_test_case_without_factories_trait::CONFIGURATION;
use crate::fixture::create_one;
use crate::fixture::factories::{GenericEntityFactory, Object1Factory};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// `WebTestCaseWithBothTraitsInWrongOrderTest` (`use ResetDatabase, Factories,
/// RequiresORM;`: in a different order than usual on purpose).
fn test() -> KernelTest {
    KernelTest::new(
        "Zenstruck\\Foundry\\Tests\\Integration\\ForceFactoriesTraitUsage\\WebTestCaseWithBothTraitsInWrongOrderTest",
        Traits::FactoriesAndResetDatabase,
    )
}

#[test]
fn should_not_throw() {
    let _test = test();

    create_one::<Object1Factory>(PhpArray::new());
}

#[test]
fn should_not_throw_even_when_kernel_is_booted() {
    let test = test();
    test.get(CONFIGURATION);

    create_one::<Object1Factory>(PhpArray::new());
    drop(test);
}

#[test]
fn ensure_entity_manager_instance_is_shared() {
    let test = test();
    test.create_client();

    let object = create_one::<GenericEntityFactory>(PhpArray::new());

    let em =
        ObjectManagerObject::entity_manager_of(&test.get("Doctrine\\ORM\\EntityManagerInterface"))
            .expect("an entity manager");
    assert!(ok(em.contains(&object)));
}

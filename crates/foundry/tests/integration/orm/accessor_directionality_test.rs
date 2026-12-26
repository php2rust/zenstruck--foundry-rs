//! Upstream: zenstruck/foundry tests/Integration/ORM/AccessorDirectionalityTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_doctrine_orm::collection_object as collection;
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_zenstruck_foundry::factory::{Attributes, Factory};
use php2rs_zenstruck_foundry::persistence::functions::persistent_factory;

use crate::fixture::edge_cases::{ACCESSOR_DIRECTIONALITY_CATEGORY, ACCESSOR_DIRECTIONALITY_ITEM};
use crate::fixture::{call, object, prop};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// `AccessorDirectionalityTest` (`use Factories, RequiresORM, ResetDatabase;`).
fn test() -> KernelTest {
    KernelTest::new(
        "Zenstruck\\Foundry\\Tests\\Integration\\ORM\\AccessorDirectionalityTest",
        Traits::FactoriesAndResetDatabase,
    )
}

/// `persistent_factory($class)`.
fn factory(class: &str) -> Factory {
    ok(persistent_factory(class, Attributes::default()))
}

#[test]
fn adder_is_used_when_creating_from_the_collection_side() {
    let _test = test();
    let category_factory = factory(ACCESSOR_DIRECTIONALITY_CATEGORY);
    let item_factory = factory(ACCESSOR_DIRECTIONALITY_ITEM);

    let category = ok(category_factory.create_object(Attributes::Array(php_array![
        "items" => ok(item_factory.many(2)).value(),
    ])));

    assert_eq!(Value::Int(2), prop(&category, "adderCalls"));
    let items = call(&category, "getItems", &[]);
    assert_eq!(2, ok(run_now(collection::count(&items))));

    let item = ok(run_now(collection::first(&items)));
    assert_ne!(Value::Bool(false), item);
    assert!(Value::Object(category.clone()).identical(&call(&object(&item), "getCategory", &[])));
    ok(ok(Factory::assert(item_factory.definition())).count(2, &PhpArray::new()));
}

#[test]
fn adder_side_effects_are_not_triggered_when_creating_from_the_owning_side() {
    let _test = test();
    let category_factory = factory(ACCESSOR_DIRECTIONALITY_CATEGORY);
    let item_factory = factory(ACCESSOR_DIRECTIONALITY_ITEM);

    let item = ok(item_factory.create_object(Attributes::Array(php_array![
        "category" => category_factory.value(),
    ])));

    let category = call(&item, "getCategory", &[]);
    assert!(!category.is_null());
    let category = object(&category);
    assert_eq!(Value::Int(0), prop(&category, "adderCalls"));
    let Value::Int(setter_calls) = prop(&item, "setterCalls") else {
        panic!("setterCalls is an int");
    };
    assert!(setter_calls >= 1);
    assert_eq!(
        1,
        ok(run_now(collection::count(&call(
            &category,
            "getItems",
            &[]
        ))))
    );
    ok(ok(Factory::assert(item_factory.definition())).count(1, &PhpArray::new()));
}

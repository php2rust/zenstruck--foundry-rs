//! Upstream: zenstruck/foundry tests/Integration/ORM/ReuseEntityTest.php

use php2rs_compatibility_tools::value::{Object, PhpArray, Value, php_array};
use php2rs_doctrine_orm::collection_object as collection;
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_zenstruck_foundry::factory::{Attributes, Factory};

use crate::fixture::factories::{AddressFactory, CategoryFactory, ContactFactory, TagFactory};
use crate::fixture::{call, create_one, new, new_with, object};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// `ReuseEntityTest` (`use Factories, RequiresORM, ResetDatabase;`).
fn test() -> KernelTest {
    KernelTest::new(
        "Zenstruck\\Foundry\\Tests\\Integration\\ORM\\ReuseEntityTest",
        Traits::FactoriesAndResetDatabase,
    )
}

/// `$factory->reuse(...$objects)->create($attributes)`.
fn reuse_and_create(factory: &Factory, objects: &[&Object], attributes: PhpArray) -> Object {
    let objects: Vec<Value> = objects
        .iter()
        .map(|o| Value::Object((*o).clone()))
        .collect();
    ok(ok(factory.reuse(&objects)).create_object(Attributes::Array(attributes)))
}

/// `$object->$getter()`.
fn get(object: &Object, getter: &str) -> Value {
    call(object, getter, &[])
}

/// `assertSame($expected, $actual)` of objects.
#[track_caller]
fn assert_same(expected: &Object, actual: &Value) {
    assert!(Value::Object(expected.clone()).identical(actual));
}

/// The elements of a collection.
fn items(collection: &Value) -> Vec<Value> {
    ok(run_now(collection::get_values(collection)))
}

#[test]
fn it_can_reuse_an_object_in_one_to_one() {
    let _test = test();
    let address = create_one::<AddressFactory>(Attributes::default());

    let contact = reuse_and_create(&new::<ContactFactory>(), &[&address], PhpArray::new());

    assert_same(&address, &get(&contact, "getAddress"));
}

#[test]
fn it_can_reuse_an_object_in_inverse_one_to_one() {
    let _test = test();
    let contact = create_one::<ContactFactory>(Attributes::default());

    let address = reuse_and_create(&new::<AddressFactory>(), &[&contact], PhpArray::new());

    assert_same(&contact, &get(&address, "getContact"));
}

#[test]
fn it_can_propagate_reused_objects_through_inversed_one_to_one() {
    let _test = test();
    let category = create_one::<CategoryFactory>(Attributes::default());

    let address = reuse_and_create(
        &new_with::<AddressFactory>(php_array!["contact" => new::<ContactFactory>().value()]),
        &[&category],
        PhpArray::new(),
    );

    let contact = object(&get(&address, "getContact"));
    assert_same(&category, &get(&contact, "getCategory"));
    assert_same(&category, &get(&contact, "getSecondaryCategory"));
}

#[test]
fn reused_object_in_sub_factory_has_priority() {
    let _test = test();
    let category = create_one::<CategoryFactory>(Attributes::default());
    let category2 = create_one::<CategoryFactory>(Attributes::default());

    let address = reuse_and_create(
        &new_with::<AddressFactory>(php_array![
            "contact" => ok(new::<ContactFactory>().reuse(&[Value::Object(category2.clone())])).value(),
        ]),
        &[&category],
        PhpArray::new(),
    );

    let contact = object(&get(&address, "getContact"));
    assert_same(&category2, &get(&contact, "getCategory"));
    assert_same(&category2, &get(&contact, "getSecondaryCategory"));
}

#[test]
fn reuse_has_no_effect_on_collections() {
    let _test = test();
    let contact = create_one::<ContactFactory>(Attributes::default());

    let category = reuse_and_create(
        &new::<CategoryFactory>(),
        &[&contact],
        php_array!["contacts" => ok(new::<ContactFactory>().many(2)).value()],
    );

    let contacts = get(&category, "getContacts");
    let contact = Value::Object(contact);
    assert!(!contact.identical(&ok(run_now(collection::get(&contacts, 0)))));
    assert!(!contact.identical(&ok(run_now(collection::get(&contacts, 1)))));
}

/// `it_can_propagate_reused_objects_through_inversed_one_to_many()` and
/// `..._many_to_many()`: the contacts of the object that `factory`
/// makes reuse the address.
fn propagates_reused_address_to_contacts(factory: &Factory) {
    let address = create_one::<AddressFactory>(Attributes::default());

    let owner = reuse_and_create(
        factory,
        &[&address],
        php_array!["contacts" => ok(new::<ContactFactory>().many(2)).value()],
    );

    let contacts = items(&get(&owner, "getContacts"));
    assert_eq!(2, contacts.len());
    for contact in &contacts {
        assert_same(&address, &get(&object(contact), "getAddress"));
    }
}

#[test]
fn it_can_propagate_reused_objects_through_inversed_one_to_many() {
    let _test = test();

    propagates_reused_address_to_contacts(&new::<CategoryFactory>());
}

#[test]
fn it_can_propagate_reused_objects_through_inversed_many_to_many() {
    let _test = test();

    propagates_reused_address_to_contacts(&new::<TagFactory>());
}

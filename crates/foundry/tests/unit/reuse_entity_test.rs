//! Upstream: zenstruck/foundry tests/Unit/ReuseEntityTest.php

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Object, Value, php_array};
use php2rs_doctrine_orm::collection_object::get_values;
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_zenstruck_foundry::factory::{Attributes, Factory};
use php2rs_zenstruck_foundry::functions::{factory, object as create_object};

use crate::fixture::classes::{INTERFACE_ENTITY, OTHER_ENTITY};
use crate::fixture::factories::{AddressFactory, CategoryFactory, ContactFactory};
use crate::fixture::{
    assert_throws, attributes, call, create_one, factories, new, new_with, object, objects, prop,
};

fn create(factory: &Factory) -> Object {
    factory.create_object(Attributes::default()).unwrap()
}

fn same(expected: &Object, actual: &Value) {
    assert_eq!(&Value::Object(expected.clone()), actual);
}

fn v(object: &Object) -> Value {
    Value::Object(object.clone())
}

#[test]
fn it_can_reuse_an_object() {
    let _foundry = factories();

    let address = create_one::<AddressFactory>(Attributes::default());

    let contact = create(&new::<ContactFactory>().reuse(&[v(&address)]).unwrap());

    same(&address, &call(&contact, "getAddress", &[]));
}

#[test]
fn last_reused_object_is_used_if_recycling_two_objects_of_same_type() {
    let _foundry = factories();

    let address = create_one::<AddressFactory>(Attributes::default());
    let contact = create(
        &new::<ContactFactory>()
            .reuse(&[v(&create_one::<AddressFactory>(Attributes::default()))])
            .unwrap()
            .reuse(&[v(&address)])
            .unwrap(),
    );

    same(&address, &call(&contact, "getAddress", &[]));
}

#[test]
fn it_throws_if_recycling_two_objects_of_same_type_with_spread_parameters() {
    let _foundry = factories();

    let address = create_one::<AddressFactory>(Attributes::default());
    let contact = create(
        &new::<ContactFactory>()
            .reuse(&[
                v(&create_one::<AddressFactory>(Attributes::default())),
                v(&address),
            ])
            .unwrap(),
    );

    same(&address, &call(&contact, "getAddress", &[]));
}

#[test]
fn it_throws_if_recycling_a_factory() {
    let _foundry = factories();

    assert_throws(
        new::<ContactFactory>().reuse(&[new::<AddressFactory>().value()]),
        "InvalidArgumentException",
        "",
    );
}

#[test]
fn it_does_nothing_if_reused_object_is_not_used() {
    let _foundry = factories();

    create(
        &new::<ContactFactory>()
            .reuse(&[Value::new_object(StdClass::default())])
            .unwrap(),
    );
}

#[test]
fn it_can_call_reuse_multiple_times() {
    let _foundry = factories();

    let address = create_one::<AddressFactory>(Attributes::default());
    let category = create_one::<CategoryFactory>(Attributes::default());

    let contact = create(
        &new::<ContactFactory>()
            .reuse(&[v(&address)])
            .unwrap()
            .reuse(&[v(&category)])
            .unwrap(),
    );

    same(&address, &call(&contact, "getAddress", &[]));
    same(&category, &call(&contact, "getCategory", &[]));
}

#[test]
fn it_can_call_reuse_multiple_times_with_spread_parameters() {
    let _foundry = factories();

    let address = create_one::<AddressFactory>(Attributes::default());
    let category = create_one::<CategoryFactory>(Attributes::default());

    let contact = create(
        &new::<ContactFactory>()
            .reuse(&[v(&address), v(&category)])
            .unwrap(),
    );

    same(&address, &call(&contact, "getAddress", &[]));
    same(&category, &call(&contact, "getCategory", &[]));
}

#[test]
fn it_reuse_the_same_object_multiple_times() {
    let _foundry = factories();

    let category = create_one::<CategoryFactory>(Attributes::default());

    let contact = create(&new::<ContactFactory>().reuse(&[v(&category)]).unwrap());

    same(&category, &call(&contact, "getCategory", &[]));
    same(&category, &call(&contact, "getSecondaryCategory", &[]));
}

#[test]
fn it_propagate_reused_objects() {
    let _foundry = factories();

    let category = create_one::<CategoryFactory>(Attributes::default());

    let address = create(
        &new_with::<AddressFactory>(php_array!["contact" => new::<ContactFactory>().value()])
            .reuse(&[v(&category)])
            .unwrap(),
    );

    let contact = object(&call(&address, "getContact", &[]));
    same(&category, &call(&contact, "getCategory", &[]));
    same(&category, &call(&contact, "getSecondaryCategory", &[]));
}

#[test]
fn reused_object_in_sub_factory_has_priority() {
    let _foundry = factories();

    let category = create_one::<CategoryFactory>(Attributes::default());
    let category2 = create_one::<CategoryFactory>(Attributes::default());

    let address = create(
        &new_with::<AddressFactory>(php_array![
            "contact" => new::<ContactFactory>().reuse(&[v(&category2)]).unwrap().value(),
        ])
        .reuse(&[v(&category)])
        .unwrap(),
    );

    let contact = object(&call(&address, "getContact", &[]));
    same(&category2, &call(&contact, "getCategory", &[]));
    same(&category2, &call(&contact, "getSecondaryCategory", &[]));
}

#[test]
fn reused_object_dont_have_priority_over_states() {
    let _foundry = factories();

    let address = create_one::<AddressFactory>(Attributes::default());

    let contact = new::<ContactFactory>()
        .reuse(&[v(&address)])
        .unwrap()
        .create_object(attributes(
            php_array!["address" => new::<AddressFactory>().value()],
        ))
        .unwrap();

    assert_ne!(v(&address), call(&contact, "getAddress", &[]));
}

#[test]
fn reused_object_on_interface_property() {
    let _foundry = factories();

    let entity = create_object(INTERFACE_ENTITY, Attributes::default()).unwrap();
    let other_entity = create(
        &factory(OTHER_ENTITY, Attributes::default())
            .unwrap()
            .reuse(&[v(&entity)])
            .unwrap(),
    );

    same(&entity, &prop(&other_entity, "entity"));
}

#[test]
fn it_can_reuse_objects_in_collection() {
    let _foundry = factories();

    let address = create_one::<AddressFactory>(Attributes::default());

    let contacts = objects(
        &new::<ContactFactory>()
            .reuse(&[v(&address)])
            .unwrap()
            .many(2)
            .unwrap()
            .create(Attributes::default())
            .unwrap(),
    );

    same(&address, &call(&contacts[0], "getAddress", &[]));
    same(&address, &call(&contacts[1], "getAddress", &[]));
}

#[test]
fn it_propagates_reused_objects_to_collection() {
    let _foundry = factories();

    let address = create_one::<AddressFactory>(Attributes::default());

    let category = new::<CategoryFactory>()
        .reuse(&[v(&address)])
        .unwrap()
        .create_object(attributes(php_array![
            "contacts" => new::<ContactFactory>().many(2).unwrap().value(),
        ]))
        .unwrap();

    let contacts = run_now(get_values(&call(&category, "getContacts", &[]))).unwrap();
    assert_eq!(2, contacts.len());
    for contact in objects(&contacts) {
        same(&address, &call(&contact, "getAddress", &[]));
    }
}

//! Upstream: zenstruck/foundry tests/Unit/Persistence/PersistentObjectFactoryTest.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_doctrine_orm::object::construct;
use php2rs_zenstruck_foundry::factory::{Attributes, Factory};
use php2rs_zenstruck_foundry::factory_collection::{FactoryCollection, Sequence};
use rstest::rstest;

use crate::fixture::classes::GENERIC_ENTITY;
use crate::fixture::factories::GenericEntityFactory;
use crate::fixture::{attributes, call, create_one, factories, new, object, register, s};

#[test]
fn can_create() {
    let _foundry = factories();

    let entity1 = create_one::<GenericEntityFactory>(Attributes::default());

    assert!(entity1.instance_of(GENERIC_ENTITY));
    assert_eq!(s("default1"), call(&entity1, "getProp1", &[]));

    let entity2 = create_one::<GenericEntityFactory>(attributes(php_array!["prop1" => "value"]));

    assert!(entity2.instance_of(GENERIC_ENTITY));
    assert_eq!(s("value"), call(&entity2, "getProp1", &[]));
}

#[test]
fn find_or_create() {
    let _foundry = factories();

    let entity = object(
        &Factory::find_or_create(Arc::new(GenericEntityFactory), php_array!["prop1" => "foo"])
            .unwrap(),
    );

    assert_eq!(s("foo"), call(&entity, "getProp1", &[]));
}

#[test]
fn random_or_create() {
    let _foundry = factories();

    let entity = object(
        &Factory::random_or_create(Arc::new(GenericEntityFactory), php_array!["prop1" => "foo"])
            .unwrap(),
    );

    assert_eq!(s("foo"), call(&entity, "getProp1", &[]));
}

/// `factoryCollectionDataProvider()`: run before Foundry is booted.
fn factory_collection_data_provider() -> FactoryCollection {
    register();
    new::<GenericEntityFactory>()
        .sequence(Sequence::array(php_array![php_array!["prop1" => "foo"]]))
        .unwrap()
}

#[rstest]
#[case(factory_collection_data_provider())]
fn can_use_factory_collection_methods_in_data_providers(#[case] collection: FactoryCollection) {
    let _foundry = factories();

    assert!(loose_equals(
        &Value::Array(php_array![Value::Object(
            construct(GENERIC_ENTITY, &[s("foo")]).unwrap()
        )]),
        &Value::Array(PhpArray::list(
            collection.create(Attributes::default()).unwrap()
        )),
    ));
}

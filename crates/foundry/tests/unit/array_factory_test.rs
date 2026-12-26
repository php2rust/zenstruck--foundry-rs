//! Upstream: zenstruck/foundry tests/Unit/ArrayFactoryTest.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_zenstruck_foundry::factory::{Attributes, Factory};
use php2rs_zenstruck_foundry::factory_collection::Sequence;
use php2rs_zenstruck_foundry::lazy_value::LazyValue;

use crate::fixture::factories::ArrayFactory;
use crate::fixture::{factories, new_with};

fn array(value: &Value) -> PhpArray {
    value.as_array().cloned().expect("an array")
}

#[test]
fn can_create_with_defaults() {
    let _foundry = factories();

    assert_eq!(
        Value::Array(php_array![
            "router" => false,
            "default1" => "default value 1",
            "default2" => "default value 2",
            "fake" => "value",
        ]),
        Factory::create_one(Arc::new(ArrayFactory::default()), Attributes::default()).unwrap()
    );
}

#[test]
fn can_create_with_overrides() {
    let _foundry = factories();

    assert_eq!(
        Value::Array(php_array![
            "router" => false,
            "default1" => "default value 1",
            "default2" => "override value 2",
            "fake" => "value",
            "foo" => "baz",
        ]),
        new_with::<ArrayFactory>(php_array!["foo" => "bar"])
            .with(Attributes::callable(|_| {
                Ok(php_array!["foo" => LazyValue::new(Arc::new(|| Ok(Value::from("baz"))))])
            }))
            .create(Attributes::Array(
                php_array!["default2" => "override value 2"]
            ))
            .unwrap()
    );
}

#[test]
fn can_create_many() {
    let _foundry = factories();

    assert_eq!(
        2,
        Factory::create_many(Arc::new(ArrayFactory::default()), 2, Attributes::default())
            .unwrap()
            .len()
    );
    assert_eq!(
        Value::Array(php_array![
            "router" => false,
            "default1" => "default value 1",
            "default2" => "default value 2",
            "fake" => "value",
        ]),
        Factory::create_many(Arc::new(ArrayFactory::default()), 1, Attributes::default()).unwrap()
            [0]
    );
}

#[test]
fn can_create_range() {
    let _foundry = factories();

    let range = Factory::create_range(
        Arc::new(ArrayFactory::default()),
        2,
        4,
        Attributes::default(),
    )
    .unwrap();

    assert!(range.len() >= 2);
    assert!(range.len() <= 4);
}

#[test]
fn can_create_sequence() {
    let _foundry = factories();

    let sequence = Factory::create_sequence(
        Arc::new(ArrayFactory::default()),
        Sequence::array(php_array![
            php_array!["foo" => "bar"],
            php_array!["foo" => "baz"],
        ]),
    )
    .unwrap();

    assert_eq!(2, sequence.len());
    assert_eq!(
        Some(&Value::from("bar")),
        array(&sequence[0]).get(&"foo".into())
    );
    assert_eq!(
        Some(&Value::from("baz")),
        array(&sequence[1]).get(&"foo".into())
    );
}

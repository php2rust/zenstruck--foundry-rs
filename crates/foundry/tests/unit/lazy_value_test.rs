//! Upstream: zenstruck/foundry tests/Unit/LazyValueTest.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Value, php_array};
use php2rs_zenstruck_foundry::lazy_value::{
    LazyValue, lazy as lazy_value, memoize as memoized_value,
};
use symfony_deprecation_contracts::collect;

use crate::fixture::classes::SIMPLE_OBJECT;
use crate::fixture::factories::SimpleObjectFactory;
use crate::fixture::{factories, new};

/// `$value()`.
fn invoke(value: &Value) -> Value {
    LazyValue::of(value)
        .expect("a lazy value")
        .invoke()
        .unwrap()
}

fn std_class() -> Value {
    Value::new_object(StdClass::default())
}

#[test]
fn lazy() {
    let _foundry = factories();

    let value = lazy_value(|| Ok(std_class()));

    assert_ne!(invoke(&value), invoke(&value));
}

#[test]
fn memoize() {
    let _foundry = factories();

    let value = memoized_value(|| Ok(std_class()));

    assert_eq!(invoke(&value), invoke(&value));
}

#[test]
fn can_handle_nested_lazy_values() {
    let _foundry = factories();

    let inner = LazyValue::new(Arc::new(|| {
        Ok(LazyValue::new(Arc::new(|| Ok(Value::from("foo")))))
    }));
    // LazyValue::new(LazyValue::new(LazyValue::new(...))): a lazy value is callable
    let middle = LazyValue::new(Arc::new(move || Ok(invoke(&inner))));
    let value = LazyValue::new(Arc::new(move || Ok(invoke(&middle))));

    assert_eq!(Value::from("foo"), invoke(&value));
}

#[test]
fn can_handle_array_with_lazy_values() {
    let _foundry = factories();

    let value = LazyValue::new(Arc::new(|| {
        let foo = || LazyValue::new(Arc::new(|| Ok(Value::from("foo"))));
        let mut array = php_array![5, foo(), 6];
        array.insert("foo", Value::Array(php_array!["bar" => 7, "baz" => foo()]));
        array.insert(3, Value::Array(php_array![8, foo()]));
        Ok(Value::Array(array))
    }));

    let mut expected = php_array![5, "foo", 6];
    expected.insert("foo", Value::Array(php_array!["bar" => 7, "baz" => "foo"]));
    expected.insert(3, Value::Array(php_array![8, "foo"]));
    assert_eq!(Value::Array(expected), invoke(&value));
}

#[test]
fn factory_memoize_returns_the_same_object() {
    let _foundry = factories();

    let value = new::<SimpleObjectFactory>().memoize();

    let object = invoke(&value);

    assert!(
        object
            .as_object()
            .is_some_and(|object| object.instance_of(SIMPLE_OBJECT))
    );
    assert_eq!(object, invoke(&value));
}

#[test]
fn factory_collection_memoize_returns_the_same_objects() {
    let _foundry = factories();

    let value = new::<SimpleObjectFactory>().many(2).unwrap().memoize();

    let objects = invoke(&value);

    let Value::Array(array) = &objects else {
        panic!("an array");
    };
    assert_eq!(2, array.len());
    assert!(array.values().all(|object| {
        object
            .as_object()
            .is_some_and(|object| object.instance_of(SIMPLE_OBJECT))
    }));
    assert_eq!(objects, invoke(&value));
}

#[test]
fn memoizing_a_factory_creates_a_new_object_on_each_use_and_is_deprecated() {
    let _foundry = factories();

    let ((), deprecations) = collect(|| {
        let value = memoized_value(|| Ok(new::<SimpleObjectFactory>().value()));

        assert_eq!(invoke(&value), invoke(&value));
    });

    assert!(
        deprecations
            .iter()
            .any(|deprecation| String::from_utf8_lossy(&deprecation.message)
                .contains("Passing a factory to memoize() is deprecated")),
        "{deprecations:?}"
    );
}

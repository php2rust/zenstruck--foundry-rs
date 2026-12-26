//! Upstream: zenstruck/foundry tests/Integration/ArrayFactoryTest.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by its factories (Arc)"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Value, php_array};
use php2rs_zenstruck_foundry::factory::{Attributes, Factory};
use php2rs_zenstruck_foundry::lazy_value::LazyValue;

use crate::fixture::factories::ArrayFactory;
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// `ArrayFactoryTest` (`use Factories;`).
fn test() -> KernelTest {
    KernelTest::new(
        "Zenstruck\\Foundry\\Tests\\Integration\\ArrayFactoryTest",
        Traits::Factories,
    )
}

#[test]
fn can_create_with_defaults() {
    let _test = test();

    assert_eq!(
        Value::Array(php_array![
            "router" => true,
            "default1" => "default value 1",
            "default2" => "default value 2",
            "fake" => "value",
        ]),
        ok(Factory::create_one(
            Arc::new(ArrayFactory::default()),
            Attributes::default()
        ))
    );
}

#[test]
fn can_create_with_overrides() {
    let _test = test();

    assert_eq!(
        Value::Array(php_array![
            "router" => true,
            "default1" => "default value 1",
            "default2" => "override value 2",
            "fake" => "value",
            "foo" => "baz",
        ]),
        ok(ok(Factory::new(
            Arc::new(ArrayFactory::default()),
            Attributes::Array(php_array!["foo" => "bar"])
        ))
        .with(Attributes::callable(|_| {
            Ok(php_array!["foo" => LazyValue::new(Arc::new(|| Ok(Value::from("baz"))))])
        }))
        .create(Attributes::Array(
            php_array!["default2" => "override value 2"]
        )))
    );
}

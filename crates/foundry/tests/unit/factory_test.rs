//! Upstream: zenstruck/foundry tests/Unit/FactoryTest.php

use std::sync::{Arc, Once};

use php2rs_compatibility_tools::value::{Value, php_array};
use php2rs_doctrine_orm::object::construct;
use php2rs_doctrine_persistence::php_reflection::{ClassInfo, PropertyInfo, register_class};
use php2rs_zenstruck_foundry::configuration::{Configuration, Instance};
use php2rs_zenstruck_foundry::factory::Attributes;
use php2rs_zenstruck_foundry::functions::{factory, faker};
use php2rs_zenstruck_foundry::object::instantiator::InstantiatorCallable;
use php2rs_zenstruck_foundry::test::unit_test_config::UnitTestConfig;

use crate::fixture::classes::{CATEGORY, GENERIC_ENTITY, OBJECT1};
use crate::fixture::factories::{CategoryFactory, ContactFactory, EmptyConstructorFactory};
use crate::fixture::{Booted, attributes, call, create_one, factories, new, object, prop, s, text};

/// `tearDown()`: neutralizes the custom configuration of a test.
struct TearDown;

impl Drop for TearDown {
    fn drop(&mut self) {
        UnitTestConfig::configure(None, None, true);
        Configuration::boot(Instance::Configuration(Arc::new(UnitTestConfig::build())));
    }
}

/// The `Factories` trait's `#[Before]` hook; `tearDown()` then its
/// `#[After]` hook when the pair drops (in this order).
fn set_up() -> (TearDown, Booted) {
    let booted = factories();
    (TearDown, booted)
}

#[test]
fn can_register_custom_faker() {
    let _test = set_up();

    let default_faker = faker().unwrap();

    UnitTestConfig::configure(
        None,
        Some(Arc::new(php2rs_fakerphp_faker::Factory::create())),
        true,
    );
    Configuration::boot(Instance::Configuration(Arc::new(UnitTestConfig::build())));

    assert!(!Arc::ptr_eq(&faker().unwrap(), &default_faker));
}

/// `new class { public mixed $value = null; }`.
const ANONYMOUS: &str = "class@anonymous\0tests/Unit/FactoryTest.php:64$0";

#[test]
fn can_use_arrays_for_attribute_values() {
    static ONCE: Once = Once::new();
    let _test = set_up();
    ONCE.call_once(|| {
        register_class(
            ClassInfo::anonymous(ANONYMOUS)
                .property(PropertyInfo::typed("value", "mixed", true).default_value(Value::Null)),
        );
    });

    let created = factory(ANONYMOUS, Attributes::default())
        .unwrap()
        .create_object(attributes(
            php_array!["value" => php_array!["foo" => "bar"]],
        ))
        .unwrap();

    assert_eq!(
        Value::Array(php_array!["foo" => "bar"]),
        prop(&created, "value")
    );
}

#[test]
fn can_register_default_instantiator() {
    let _test = set_up();

    UnitTestConfig::configure(
        Some(InstantiatorCallable::callable(|_, _| {
            construct(OBJECT1, &[s("different prop1"), s("different prop2")])
        })),
        None,
        true,
    );
    Configuration::boot(Instance::Configuration(Arc::new(UnitTestConfig::build())));

    let object = factory(OBJECT1, attributes(php_array!["prop1" => "prop1"]))
        .unwrap()
        .create_object(Attributes::default())
        .unwrap();

    assert_eq!(
        "different prop1-constructor",
        text(&call(&object, "getProp1", &[]))
    );
    assert_eq!(
        "different prop2-constructor",
        text(&call(&object, "getProp2", &[]))
    );
}

#[test]
fn instantiating_with_factory_attribute_instantiates_the_factory() {
    let _test = set_up();

    let created = create_one::<ContactFactory>(attributes(php_array![
        "category" => new::<CategoryFactory>().value(),
    ]));

    assert!(object(&call(&created, "getCategory", &[])).instance_of(CATEGORY));
}

#[test]
fn can_use_factory_with_empty_constructor() {
    let _test = set_up();

    let generic_entity = create_one::<EmptyConstructorFactory>(Attributes::default());

    assert!(generic_entity.instance_of(GENERIC_ENTITY));
}

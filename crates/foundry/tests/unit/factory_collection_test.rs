//! Upstream: zenstruck/foundry tests/Unit/FactoryCollectionTest.php

use std::sync::{Arc, Once};

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_doctrine_orm::object::construct;
use php2rs_doctrine_persistence::php_reflection::{ClassInfo, PropertyInfo, register_class};
use php2rs_zenstruck_foundry::factory::{
    Attributes, Factory, FactoryDefinition, FactoryKind, FactoryMethod,
};
use php2rs_zenstruck_foundry::factory_collection::StateAttributes;
use php2rs_zenstruck_foundry::object::instantiator::Parameter;
use rstest::rstest;

use crate::fixture::{assert_throws, factories, new, object, prop};

/// `Zenstruck\Foundry\Tests\Unit\SomeObject`.
const SOME_OBJECT: &str = "Zenstruck\\Foundry\\Tests\\Unit\\SomeObject";

/// `Zenstruck\Foundry\Tests\Unit\SomeFactory`.
const SOME_FACTORY: &str = "Zenstruck\\Foundry\\Tests\\Unit\\SomeFactory";

/// `final class SomeObject { public int $param = 0; }`.
fn register() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        register_class(
            ClassInfo::class(SOME_OBJECT)
                .property(PropertyInfo::typed("param", "int", false).default_value(Value::Int(0))),
        );
    });
}

/// `final class SomeFactory extends ObjectFactory`.
#[derive(Debug, Default)]
struct SomeFactory;

/// `$this->with(['param' => $value])`.
fn with_param(factory: &Factory, value: Value) -> Value {
    factory
        .with(Attributes::Array(php_array!["param" => value]))
        .value()
}

const fn int(value: Option<&Value>) -> i64 {
    match value {
        Some(Value::Int(int)) => *int,
        _ => 0,
    }
}

impl FactoryDefinition for SomeFactory {
    fn factory_class(&self) -> &str {
        SOME_FACTORY
    }

    fn kind(&self) -> FactoryKind {
        FactoryKind::Object
    }

    fn class(&self) -> &str {
        SOME_OBJECT
    }

    fn defaults(&self) -> Result<Attributes, Thrown> {
        Ok(Attributes::default())
    }

    fn methods(&self) -> Vec<FactoryMethod> {
        vec![
            FactoryMethod::new(
                "stateMethod",
                vec![Parameter::required("value")],
                |factory, arguments| Ok(with_param(factory, arguments[0].clone())),
            ),
            FactoryMethod::new(
                "stateMethodWithTwoParameters",
                vec![Parameter::required("value1"), Parameter::required("value2")],
                |factory, arguments| {
                    Ok(with_param(
                        factory,
                        Value::Int(int(arguments.get(1)) - int(arguments.first())),
                    ))
                },
            ),
            FactoryMethod::new("stateMethodNoParameter", Vec::new(), |factory, _| {
                Ok(with_param(factory, Value::Int(42)))
            }),
            FactoryMethod::new("notStateMethod", Vec::new(), |_, _| {
                construct(SOME_OBJECT, &[]).map(Value::Object)
            }),
        ]
    }
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "applyStateMethod()'s optional argument"
)]
fn attributes(
    attributes: impl Fn(i64) -> Result<PhpArray, Thrown> + Send + Sync + 'static,
) -> Option<StateAttributes> {
    Some(Arc::new(attributes))
}

#[test]
fn throws_when_method_does_not_exist() {
    let _foundry = factories();
    register();

    assert_throws(
        new::<SomeFactory>()
            .many(1)
            .unwrap()
            .apply_state_method("nonExistentMethod", attributes(|_| Ok(PhpArray::new()))),
        "InvalidArgumentException",
        "State method \"nonExistentMethod\" does not exist",
    );
}

#[test]
fn throws_when_method_is_static() {
    let _foundry = factories();
    register();

    assert_throws(
        new::<SomeFactory>()
            .many(1)
            .unwrap()
            .apply_state_method("class", attributes(|_| Ok(PhpArray::new()))),
        "InvalidArgumentException",
        "is static and cannot be used as a state method",
    );
}

#[rstest]
#[case(php_array![])]
#[case(php_array!["a", "b"])]
fn throws_when_parameter_number_do_not_match(#[case] parameters_returned: PhpArray) {
    let _foundry = factories();
    register();

    assert_throws(
        new::<SomeFactory>()
            .many(1)
            .unwrap()
            .apply_state_method(
                "stateMethod",
                attributes(move |_| Ok(parameters_returned.clone())),
            )
            .unwrap()
            .all(),
        "InvalidArgumentException",
        "Invalid number of parameters for state method",
    );
}

#[test]
fn throws_when_does_not_return_static() {
    let _foundry = factories();
    register();

    assert_throws(
        new::<SomeFactory>()
            .many(1)
            .unwrap()
            .apply_state_method("notStateMethod", attributes(|_| Ok(PhpArray::new())))
            .unwrap()
            .all(),
        "InvalidArgumentException",
        &format!("does not return a \"{SOME_FACTORY}\""),
    );
}

#[test]
fn can_call_state_method_without_parameter() {
    let _foundry = factories();
    register();

    let objects = new::<SomeFactory>()
        .many(2)
        .unwrap()
        .apply_state_method("stateMethodNoParameter", None)
        .unwrap()
        .create(Attributes::default())
        .unwrap();

    assert_eq!(Value::Int(42), prop(&object(&objects[0]), "param"));
    assert_eq!(Value::Int(42), prop(&object(&objects[1]), "param"));
}

#[test]
fn can_call_state_method_with_parameter() {
    let _foundry = factories();
    register();

    let objects = new::<SomeFactory>()
        .many(2)
        .unwrap()
        .apply_state_method("stateMethod", attributes(|i| Ok(php_array![i])))
        .unwrap()
        .create(Attributes::default())
        .unwrap();

    assert_eq!(Value::Int(1), prop(&object(&objects[0]), "param"));
    assert_eq!(Value::Int(2), prop(&object(&objects[1]), "param"));
}

#[test]
fn can_call_state_method_with_named_parameter() {
    let _foundry = factories();
    register();

    let objects = new::<SomeFactory>()
        .many(2)
        .unwrap()
        .apply_state_method(
            "stateMethodWithTwoParameters",
            attributes(|i| Ok(php_array!["value2" => 42, "value1" => i])),
        )
        .unwrap()
        .create(Attributes::default())
        .unwrap();

    assert_eq!(Value::Int(41), prop(&object(&objects[0]), "param"));
    assert_eq!(Value::Int(40), prop(&object(&objects[1]), "param"));
}

#[test]
fn throws_when_called_with_not_existing_named_parameter() {
    let _foundry = factories();
    register();

    assert_throws(
        new::<SomeFactory>()
            .many(1)
            .unwrap()
            .apply_state_method(
                "stateMethodWithTwoParameters",
                attributes(|_| Ok(php_array!["foo" => 42, "bar" => 42])),
            )
            .unwrap()
            .create(Attributes::default()),
        "InvalidArgumentException",
        "Parameter(s) \"foo,bar\" don't exist for state method",
    );
}

//! Upstream: zenstruck/foundry tests/Unit/InstantiatorTest.php

use std::sync::Once;

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_doctrine_orm::object::{method, register_method};
use php2rs_doctrine_persistence::php_reflection::{
    ClassInfo, MethodInfo, PropertyInfo, register_class,
};
use php2rs_zenstruck_foundry::object::instantiator::{
    Instantiator, Parameter, register_constructor,
};

use crate::fixture::{call, entity, prop, register, s, text};

/// `Zenstruck\Foundry\Tests\Unit\VariadicInstantiatorDummy`.
const VARIADIC_INSTANTIATOR_DUMMY: &str =
    "Zenstruck\\Foundry\\Tests\\Unit\\VariadicInstantiatorDummy";

/// `class VariadicInstantiatorDummy`.
fn register_dummy() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        register_class(
            ClassInfo::class(VARIADIC_INSTANTIATOR_DUMMY)
                .property(PropertyInfo::typed("propA", "string", false).private())
                .property(PropertyInfo::typed("propB", "array", false).private())
                .method(MethodInfo::new("__construct").required_parameters(1)),
        );
        register_constructor(
            VARIADIC_INSTANTIATOR_DUMMY,
            vec![Parameter::required("propA"), Parameter::variadic("propB")],
        );
        register_method(
            VARIADIC_INSTANTIATOR_DUMMY,
            "__construct",
            method(|this, call| {
                let object = entity(this);
                object.set(
                    "propA",
                    s(&format!("constructor {}", text(&call.argument(0)))),
                );
                object.set(
                    "propB",
                    Value::Array(PhpArray::list(call.arguments.iter().skip(1).cloned())),
                );
                Ok(Value::Null)
            }),
        );
        register_method(
            VARIADIC_INSTANTIATOR_DUMMY,
            "getPropA",
            method(|this, _| Ok(prop(this, "propA"))),
        );
        register_method(
            VARIADIC_INSTANTIATOR_DUMMY,
            "getPropB",
            method(|this, _| Ok(prop(this, "propB"))),
        );
    });
}

#[test]
fn can_set_variadic_constructor_attributes() {
    register();
    register_dummy();

    let object = Instantiator::with_constructor()
        .invoke(
            &php_array![
                "propA" => "A",
                "propB" => php_array!["B", "C", "D"],
            ],
            VARIADIC_INSTANTIATOR_DUMMY,
        )
        .unwrap();

    assert_eq!(s("constructor A"), call(&object, "getPropA", &[]));
    assert_eq!(
        Value::Array(php_array!["B", "C", "D"]),
        call(&object, "getPropB", &[])
    );
}

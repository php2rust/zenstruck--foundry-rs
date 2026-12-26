//! `EmbeddableFactoryTestCase`, which each subclass runs on its persistence
//! layer ([`EmbeddableFactoryTestCase`]).
//!
//! Upstream: zenstruck/foundry tests/Integration/Persistence/EmbeddableFactoryTestCase.php

use php2rs_compatibility_tools::value::{Object, PhpArray, Value, php_array};
use php2rs_zenstruck_foundry::factory::{Attributes, Factory};
use php2rs_zenstruck_foundry::functions::factory;
use php2rs_zenstruck_foundry::persistence::functions::persistent_factory;

use super::generic_factory_test_case::ok;
use crate::fixture::classes::EMBEDDABLE;
use crate::fixture::documents::new_embeddable;
use crate::fixture::{call, object, s};
use crate::kernel::foundry_test::{KernelTest, Traits};

/// What a subclass of `EmbeddableFactoryTestCase` gives.
pub trait EmbeddableFactoryTestCase {
    /// The test class (`static::class`).
    const CLASS: &'static str;

    /// The class of `withEmbeddableFactory()`.
    const WITH_EMBEDDABLE: &'static str;
}

/// The running test (`use Factories, ResetDatabase;`).
pub fn test<C: EmbeddableFactoryTestCase>() -> KernelTest {
    KernelTest::new(C::CLASS, Traits::FactoriesAndResetDatabase)
}

/// `withEmbeddableFactory()`.
pub fn with_embeddable_factory<C: EmbeddableFactoryTestCase>() -> Factory {
    ok(persistent_factory(
        C::WITH_EMBEDDABLE,
        Attributes::default(),
    ))
}

/// `factory(Embeddable::class, ['prop1' => $prop1])`.
pub fn embeddable_factory(prop1: &str) -> Value {
    ok(factory(
        EMBEDDABLE,
        Attributes::Array(php_array!["prop1" => prop1]),
    ))
    .value()
}

/// `$object->getEmbeddable()->getProp1()`.
fn embeddable_prop1(entity: &Object) -> Value {
    call(
        &object(&call(entity, "getEmbeddable", &[])),
        "getProp1",
        &[],
    )
}

/// `embed_one()`.
pub fn embed_one<C: EmbeddableFactoryTestCase>() {
    let test = test::<C>();
    let factory = with_embeddable_factory::<C>();
    let entity = ok(factory.create_object(Attributes::Array(php_array![
        "embeddable" => embeddable_factory("value1"),
    ])));

    assert_eq!(s("value1"), embeddable_prop1(&entity));
    ok(ok(Factory::repository(factory.definition()))
        .assert()
        .count(1, &PhpArray::new()));

    test.ensure_kernel_shutdown();

    let entity = ok(Factory::first(factory.definition(), "id"));

    assert_eq!(s("value1"), embeddable_prop1(&entity));
    drop(test);
}

/// `can_find_using_embeddable_object()`.
pub fn can_find_using_embeddable_object<C: EmbeddableFactoryTestCase>() {
    let _test = test::<C>();
    let factory = with_embeddable_factory::<C>();
    let embeddable_factory_value = embeddable_factory("value1");
    ok(factory.create_object(Attributes::Array(php_array![
        "embeddable" => embeddable_factory_value.clone(),
    ])));

    let entity = ok(Factory::find(
        factory.definition(),
        &Value::Array(php_array!["embeddable" => embeddable_factory_value]),
    ));

    assert_eq!(s("value1"), embeddable_prop1(&entity));

    assert_eq!(
        0,
        ok(Factory::count(
            factory.definition(),
            &php_array!["embeddable" => embeddable_factory("value2")],
        ))
    );
}

/// `can_use_embeddable_as_factory_parameter()`.
pub fn can_use_embeddable_as_factory_parameter<C: EmbeddableFactoryTestCase>() {
    let _test = test::<C>();
    let factory = with_embeddable_factory::<C>();
    let embeddable = new_embeddable("value1");
    ok(factory.create_object(Attributes::Array(php_array![
        "embeddable" => embeddable.clone(),
    ])));

    let entity = ok(Factory::find(
        factory.definition(),
        &Value::Array(php_array!["embeddable" => embeddable.clone()]),
    ));

    // `assertEquals()`: the same class and property values
    let found = call(&entity, "getEmbeddable", &[]);
    assert_eq!(object_class(&embeddable), object_class(&found));
    assert_eq!(
        call(&object(&embeddable), "getProp1", &[]),
        call(&object(&found), "getProp1", &[])
    );
}

/// The class of an object value.
fn object_class(value: &Value) -> String {
    object(value).class().to_owned()
}

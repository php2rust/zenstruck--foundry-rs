//! Upstream: zenstruck/foundry tests/Integration/ORM/EmbeddableEntityFactoryTest.php
//! Upstream: zenstruck/foundry tests/Integration/Persistence/EmbeddableFactoryTestCase.php

use php2rs_compatibility_tools::value::{Object, PhpArray, Value, php_array};
use php2rs_doctrine_orm::object::construct;
use php2rs_zenstruck_foundry::factory::{Attributes, Factory};
use php2rs_zenstruck_foundry::functions::factory;
use php2rs_zenstruck_foundry::persistence::functions::persistent_factory;

use crate::fixture::classes::{EMBEDDABLE, WITH_EMBEDDABLE_ENTITY};
use crate::fixture::{call, object, s};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// `EmbeddableEntityFactoryTest` (`use Factories, ResetDatabase;` of
/// `EmbeddableFactoryTestCase`, `use RequiresORM;`).
fn test() -> KernelTest {
    KernelTest::new(
        "Zenstruck\\Foundry\\Tests\\Integration\\ORM\\EmbeddableEntityFactoryTest",
        Traits::FactoriesAndResetDatabase,
    )
}

/// `withEmbeddableFactory()`.
fn with_embeddable_factory() -> Factory {
    ok(persistent_factory(
        WITH_EMBEDDABLE_ENTITY,
        Attributes::default(),
    ))
}

/// `factory(Embeddable::class, ['prop1' => $prop1])`.
fn embeddable_factory(prop1: &str) -> Value {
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

#[test]
fn embed_one() {
    let test = test();
    let factory = with_embeddable_factory();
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

#[test]
fn can_find_using_embeddable_object() {
    let _test = test();
    let factory = with_embeddable_factory();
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

#[test]
fn can_use_embeddable_as_factory_parameter() {
    let _test = test();
    let factory = with_embeddable_factory();
    let embeddable = Value::Object(ok(construct(EMBEDDABLE, &[s("value1")])));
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

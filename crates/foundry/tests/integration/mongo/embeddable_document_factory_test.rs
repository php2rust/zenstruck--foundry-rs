//! Upstream: zenstruck/foundry tests/Integration/Mongo/EmbeddableDocumentFactoryTest.php
//! Upstream: zenstruck/foundry tests/Integration/Persistence/EmbeddableFactoryTestCase.php

use foundry::factory::{Attributes, Factory};
use foundry::functions::factory;
use foundry::persistence::functions::{persist, persistent_factory, repository};
use php_value::{Object, PhpArray, Value, php_array};
use php2rust_doctrine_orm::object::construct;

use crate::fixture::classes::EMBEDDABLE;
use crate::fixture::documents::WITH_EMBEDDABLE_DOCUMENT;
use crate::fixture::{call, object, s};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, TestClass, Traits};
use crate::requires_mongo;

/// `EmbeddableDocumentFactoryTest` (`use Factories, ResetDatabase;` of
/// `EmbeddableFactoryTestCase`, `use RequiresMongo;`).
fn test() -> KernelTest {
    KernelTest::start(&TestClass::with_mongo(
        "Zenstruck\\Foundry\\Tests\\Integration\\Mongo\\EmbeddableDocumentFactoryTest",
        Traits::FactoriesAndResetDatabase,
    ))
}

/// `withEmbeddableFactory()`.
fn with_embeddable_factory() -> Factory {
    ok(persistent_factory(
        WITH_EMBEDDABLE_DOCUMENT,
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
fn embeddable_prop1(document: &Object) -> Value {
    call(
        &object(&call(document, "getEmbeddable", &[])),
        "getProp1",
        &[],
    )
}

#[test]
fn embed_one() {
    requires_mongo!();
    let test = test();
    let factory = with_embeddable_factory();
    let document = ok(factory.create_object(Attributes::Array(php_array![
        "embeddable" => embeddable_factory("value1"),
    ])));

    assert_eq!(s("value1"), embeddable_prop1(&document));
    ok(ok(Factory::repository(factory.definition()))
        .assert()
        .count(1, &PhpArray::new()));

    test.ensure_kernel_shutdown();

    let document = ok(Factory::first(factory.definition(), "id"));

    assert_eq!(s("value1"), embeddable_prop1(&document));
    drop(test);
}

#[test]
fn can_find_using_embeddable_object() {
    requires_mongo!();
    let _test = test();
    let factory = with_embeddable_factory();
    let embeddable_factory_value = embeddable_factory("value1");
    ok(factory.create_object(Attributes::Array(php_array![
        "embeddable" => embeddable_factory_value.clone(),
    ])));

    let document = ok(Factory::find(
        factory.definition(),
        &Value::Array(php_array!["embeddable" => embeddable_factory_value]),
    ));

    assert_eq!(s("value1"), embeddable_prop1(&document));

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
    requires_mongo!();
    let _test = test();
    let factory = with_embeddable_factory();
    let embeddable = Value::Object(ok(construct(EMBEDDABLE, &[s("value1")])));
    ok(factory.create_object(Attributes::Array(php_array![
        "embeddable" => embeddable.clone(),
    ])));

    let document = ok(Factory::find(
        factory.definition(),
        &Value::Array(php_array!["embeddable" => embeddable.clone()]),
    ));

    // `assertEquals()`: the same class and property values
    let found = call(&document, "getEmbeddable", &[]);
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

/// The elements of `$document->getEmbeddables()`, checked to be two with
/// `value1` and `value2`.
#[track_caller]
fn assert_two_embeddables(document: &Object) {
    let embeddables = object(&call(document, "getEmbeddables", &[]));
    assert_eq!(
        2,
        ok(embeddables.php_count().expect("a Countable collection"))
    );
    for (index, expected) in ["value1", "value2"].into_iter().enumerate() {
        let index = Value::Int(i64::try_from(index).expect("an index"));
        let embeddable = ok(embeddables
            .offset_get(&index)
            .expect("an ArrayAccess collection"));
        assert_eq!(s(expected), call(&object(&embeddable), "getProp1", &[]));
    }
}

#[test]
fn embed_many() {
    requires_mongo!();
    let test = test();
    let numbered = ok(factory(
        EMBEDDABLE,
        Attributes::callable(|i| Ok(php_array!["prop1" => format!("value{i}")])),
    ));
    let document = ok(persist(
        WITH_EMBEDDABLE_DOCUMENT,
        Attributes::Array(php_array![
            "embeddable" => embeddable_factory("value1"),
            "embeddables" => ok(numbered.many(2)).value(),
        ]),
    ));

    assert_two_embeddables(&document);
    ok(repository(WITH_EMBEDDABLE_DOCUMENT)
        .assert()
        .count(1, &PhpArray::new()));

    test.ensure_kernel_shutdown();

    let document = ok(Factory::first(with_embeddable_factory().definition(), "id"));

    assert_two_embeddables(&document);
    drop(test);
}

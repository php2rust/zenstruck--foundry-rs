//! Upstream: zenstruck/foundry tests/Integration/Mongo/EmbeddableDocumentFactoryTest.php

use php2rs_compatibility_tools::value::{Object, PhpArray, php_array};
use php2rs_zenstruck_foundry::factory::{Attributes, Factory};
use php2rs_zenstruck_foundry::functions::factory;
use php2rs_zenstruck_foundry::persistence::functions::{persist, repository};

use crate::fixture::classes::EMBEDDABLE;
use crate::fixture::documents::{WITH_EMBEDDABLE_DOCUMENT, collection_values};
use crate::fixture::{call, object, s};
use crate::integration::persistence::embeddable_factory_test_case::{
    self as case, EmbeddableFactoryTestCase,
};
use crate::integration::persistence::generic_factory_test_case::ok;

/// `EmbeddableDocumentFactoryTest`.
struct EmbeddableDocumentFactoryTest;

impl EmbeddableFactoryTestCase for EmbeddableDocumentFactoryTest {
    const CLASS: &'static str =
        "Zenstruck\\Foundry\\Tests\\Integration\\Mongo\\EmbeddableDocumentFactoryTest";

    const WITH_EMBEDDABLE: &'static str = WITH_EMBEDDABLE_DOCUMENT;
}

#[test]
fn embed_one() {
    case::embed_one::<EmbeddableDocumentFactoryTest>();
}

#[test]
fn can_find_using_embeddable_object() {
    case::can_find_using_embeddable_object::<EmbeddableDocumentFactoryTest>();
}

#[test]
fn can_use_embeddable_as_factory_parameter() {
    case::can_use_embeddable_as_factory_parameter::<EmbeddableDocumentFactoryTest>();
}

/// `$document->getEmbeddables()` has `value1` and `value2`.
#[track_caller]
fn assert_embeddables(document: &Object) {
    let embeddables = collection_values(&call(document, "getEmbeddables", &[]));
    assert_eq!(2, embeddables.len());
    for (embeddable, expected) in embeddables.iter().zip(["value1", "value2"]) {
        assert_eq!(s(expected), call(&object(embeddable), "getProp1", &[]));
    }
}

#[test]
fn embed_many() {
    let test = case::test::<EmbeddableDocumentFactoryTest>();
    let many = ok(ok(factory(
        EMBEDDABLE,
        Attributes::callable(|i| Ok(php_array!["prop1" => format!("value{i}")])),
    ))
    .many(2));
    let document = ok(persist(
        WITH_EMBEDDABLE_DOCUMENT,
        Attributes::Array(php_array![
            "embeddable" => case::embeddable_factory("value1"),
            "embeddables" => many.value(),
        ]),
    ));

    assert_embeddables(&document);
    ok(ok(repository(WITH_EMBEDDABLE_DOCUMENT))
        .assert()
        .count(1, &PhpArray::new()));

    test.ensure_kernel_shutdown();

    let factory = case::with_embeddable_factory::<EmbeddableDocumentFactoryTest>();
    let document = ok(Factory::first(factory.definition(), "id"));

    assert_embeddables(&document);
    drop(test);
}

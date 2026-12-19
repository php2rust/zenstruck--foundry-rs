//! Upstream: zenstruck/foundry tests/Integration/Mongo/GenericDocumentRepositoryDecoratorTest.php
//! Upstream: zenstruck/foundry tests/Integration/Persistence/GenericRepositoryDecoratorTestCase.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by its factories (Arc)"
)]

use std::sync::Arc;

use foundry::factory::{Attributes, Factory};
use foundry::persistence::functions::repository;
use php_value::value::same_object;
use php_value::{Object, PhpArray, Value};

use crate::fixture::documents::{GENERIC_DOCUMENT, GenericDocumentFactory};
use crate::fixture::objects;
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, TestClass, Traits};
use crate::requires_mongo;

/// `GenericDocumentRepositoryDecoratorTest` (`use Factories, ResetDatabase;`
/// of `GenericRepositoryDecoratorTestCase`, `use RequiresMongo;`).
const CLASS: &str =
    "Zenstruck\\Foundry\\Tests\\Integration\\Mongo\\GenericDocumentRepositoryDecoratorTest";

fn test() -> KernelTest {
    KernelTest::start(&TestClass::with_mongo(
        CLASS,
        Traits::FactoriesAndResetDatabase,
    ))
}

/// `$this->factory()`.
fn factory() -> Factory {
    ok(Factory::new(
        Arc::new(GenericDocumentFactory),
        Attributes::default(),
    ))
}

/// `$this->factory()->many($count)->create()`.
fn create_many(count: usize) -> Vec<Object> {
    objects(&ok(ok(factory().many(count)).create(Attributes::default())))
}

#[test]
fn repository_proxy_is_countable_and_iterable() {
    requires_mongo!();
    let _test = test();

    create_many(4);

    let repository = repository(GENERIC_DOCUMENT);
    assert_eq!(4, ok(repository.count(&PhpArray::new())));
    assert_eq!(4, ok(repository.get_iterator()).len());
}

#[test]
fn can_fetch_objects() {
    requires_mongo!();
    let _test = test();

    create_many(2);

    let repository = repository(GENERIC_DOCUMENT);

    let found = ok(repository.find_all());
    assert_eq!(2, found.len());
    assert!(found[0].instance_of(GENERIC_DOCUMENT));

    let found = ok(repository.find_by(&PhpArray::new(), None, None, None));
    assert_eq!(2, found.len());
    assert!(found[0].instance_of(GENERIC_DOCUMENT));
}

#[test]
fn can_call_find_with_empty_array() {
    requires_mongo!();
    let _test = test();

    let object = ok(factory().create_object(Attributes::default()));

    let repository = repository(GENERIC_DOCUMENT);
    let found = ok(repository.find(&Value::from(PhpArray::new()))).expect("an object");
    assert!(same_object(&object, &found));
}

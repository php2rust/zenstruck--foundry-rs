//! Upstream: zenstruck/foundry tests/Integration/ORM/GenericEntityRepositoryDecoratorTest.php
//! Upstream: zenstruck/foundry tests/Integration/Persistence/GenericRepositoryDecoratorTestCase.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by its factories (Arc)"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::value::same_object;
use php2rs_compatibility_tools::value::{Object, PhpArray, Value, php_array};
use php2rs_zenstruck_foundry::factory::{Attributes, Factory};
use php2rs_zenstruck_foundry::factory_collection::Sequence;
use php2rs_zenstruck_foundry::persistence::functions::repository;

use crate::fixture::classes::GENERIC_ENTITY;
use crate::fixture::factories::GenericEntityFactory;
use crate::fixture::objects;
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// `GenericEntityRepositoryDecoratorTest` (`use Factories, ResetDatabase;`
/// of `GenericRepositoryDecoratorTestCase`, `use RequiresORM;`).
const CLASS: &str =
    "Zenstruck\\Foundry\\Tests\\Integration\\ORM\\GenericEntityRepositoryDecoratorTest";

fn test() -> KernelTest {
    KernelTest::new(CLASS, Traits::FactoriesAndResetDatabase)
}

/// `$this->factory()`.
fn factory() -> Factory {
    ok(Factory::new(
        Arc::new(GenericEntityFactory),
        Attributes::default(),
    ))
}

/// `$this->factory()->many($count)->create()`.
fn create_many(count: usize) -> Vec<Object> {
    objects(&ok(ok(factory().many(count)).create(Attributes::default())))
}

#[test]
fn repository_proxy_is_countable_and_iterable() {
    let _test = test();

    create_many(4);

    let repository = ok(repository(GENERIC_ENTITY));
    assert_eq!(4, ok(repository.count(&PhpArray::new())));
    assert_eq!(4, ok(repository.get_iterator()).len());
}

#[test]
fn can_fetch_objects() {
    let _test = test();

    create_many(2);

    let repository = ok(repository(GENERIC_ENTITY));

    let found = ok(repository.find_all());
    assert_eq!(2, found.len());
    assert!(found[0].instance_of(GENERIC_ENTITY));

    let found = ok(repository.find_by(&PhpArray::new(), None, None, None));
    assert_eq!(2, found.len());
    assert!(found[0].instance_of(GENERIC_ENTITY));
}

#[test]
fn can_call_find_with_empty_array() {
    let _test = test();

    let object = ok(factory().create_object(Attributes::default()));

    let repository = ok(repository(GENERIC_ENTITY));
    let found = ok(repository.find(&Value::from(PhpArray::new()))).expect("an object");
    assert!(same_object(&object, &found));
}

#[test]
fn can_call_find_by_with_multiple_values() {
    let _test = test();

    let created = objects(&ok(ok(factory().sequence(Sequence::array(php_array![
        php_array!["prop1" => "foo"],
        php_array!["prop1" => "bar"],
    ])))
    .create(Attributes::default())));
    let (object1, object2) = (&created[0], &created[1]);

    let repository = ok(repository(GENERIC_ENTITY));
    let foo = ok(repository.find(&Value::from(php_array!["prop1" => "foo"]))).expect("foo");
    assert!(same_object(object1, &foo));
    let bar = ok(repository.find(&Value::from(php_array!["prop1" => "bar"]))).expect("bar");
    assert!(same_object(object2, &bar));

    let by = ok(repository.find_by(
        &php_array!["prop1" => php_array!["foo", "bar"]],
        None,
        None,
        None,
    ));
    assert_eq!(2, by.len());
    assert!(same_object(object1, &by[0]));
    assert!(same_object(object2, &by[1]));
}

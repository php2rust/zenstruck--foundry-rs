//! Upstream: zenstruck/foundry tests/Integration/ORM/GenericEntityRepositoryDecoratorTest.php

use php2rs_compatibility_tools::value::value::same_object;
use php2rs_compatibility_tools::value::{Value, php_array};
use php2rs_zenstruck_foundry::factory::{Attributes, Factory};
use php2rs_zenstruck_foundry::factory_collection::Sequence;
use php2rs_zenstruck_foundry::persistence::functions::repository;

use crate::fixture::classes::GENERIC_ENTITY;
use crate::fixture::factories::GenericEntityFactory;
use crate::fixture::{new, objects};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::integration::persistence::generic_repository_decorator_test_case::{
    self as case, GenericRepositoryDecoratorTestCase,
};

/// `GenericEntityRepositoryDecoratorTest`.
struct GenericEntityRepositoryDecoratorTest;

impl GenericRepositoryDecoratorTestCase for GenericEntityRepositoryDecoratorTest {
    const CLASS: &'static str =
        "Zenstruck\\Foundry\\Tests\\Integration\\ORM\\GenericEntityRepositoryDecoratorTest";

    const MODEL_CLASS: &'static str = GENERIC_ENTITY;

    fn factory() -> Factory {
        new::<GenericEntityFactory>()
    }
}

#[test]
fn repository_proxy_is_countable_and_iterable() {
    case::repository_proxy_is_countable_and_iterable::<GenericEntityRepositoryDecoratorTest>();
}

#[test]
fn can_fetch_objects() {
    case::can_fetch_objects::<GenericEntityRepositoryDecoratorTest>();
}

#[test]
fn can_call_find_with_empty_array() {
    case::can_call_find_with_empty_array::<GenericEntityRepositoryDecoratorTest>();
}

#[test]
fn can_call_find_by_with_multiple_values() {
    let _test = case::test::<GenericEntityRepositoryDecoratorTest>();

    let created = objects(&ok(ok(new::<GenericEntityFactory>().sequence(
        Sequence::array(php_array![
            php_array!["prop1" => "foo"],
            php_array!["prop1" => "bar"],
        ]),
    ))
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

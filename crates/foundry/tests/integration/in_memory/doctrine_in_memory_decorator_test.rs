//! Upstream: zenstruck/foundry tests/Integration/InMemory/DoctrineInMemoryDecoratorTest.php

use std::sync::Arc;

use foundry::factory::{Attributes, Factory};
use foundry::functions::faker;
use foundry::persistence::functions::persistent_factory;
use foundry::phpunit::Attribute;
use php_value::{Object, PhpArray, Value, php_array};
use php2rust_doctrine_orm::object::construct;

use super::{assert_same_objects, create_many, repository};
use crate::fixture::classes::{EMBEDDABLE, WITH_EMBEDDABLE_ENTITY};
use crate::fixture::factories::{CategoryFactory, ContactFactory, GenericEntityFactory};
use crate::fixture::{call, create_one, s};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, TestClass};

/// `#[AsInMemoryTest] DoctrineInMemoryDecoratorTest`.
fn test() -> KernelTest {
    KernelTest::start(&TestClass::with_extension(
        "Zenstruck\\Foundry\\Tests\\Integration\\InMemory\\DoctrineInMemoryDecoratorTest",
        vec![Attribute::AsInMemoryTest],
    ))
}

/// `$item->getPropInteger()`.
fn integers(found: &[Object]) -> Vec<i64> {
    found
        .iter()
        .map(|item| match call(item, "getPropInteger", &[]) {
            Value::Int(integer) => integer,
            other => panic!("an int, {} given", other.debug_type()),
        })
        .collect()
}

/// `static fn() => ['prop1' => 'foo', 'propInteger' =>
/// faker()->numberBetween()]`.
fn random_integers() -> Attributes {
    Attributes::Callable(Arc::new(|_| {
        Ok(php_array![
            "prop1" => "foo",
            "propInteger" => faker()?.number_between(0, i64::from(i32::MAX)),
        ])
    }))
}

/// `static fn(int $i) => ['prop1' => 'foo', 'propInteger' => $i]`.
fn indexes() -> Attributes {
    Attributes::Callable(Arc::new(|i| {
        Ok(php_array!["prop1" => "foo", "propInteger" => i])
    }))
}

/// `GenericEntityFactory::repository()->findBy(['prop1' => 'foo'],
/// ['propInteger' => $direction], $limit, $offset)`.
fn find_foo_by_integer(direction: &str, limit: Option<i64>, offset: Option<i64>) -> Vec<Object> {
    ok(repository::<GenericEntityFactory>().find_by(
        &php_array!["prop1" => "foo"],
        Some(&php_array!["propInteger" => direction]),
        limit,
        offset,
    ))
}

#[test]
fn it_can_find_by_one_param() {
    let _test = test();
    create_many::<GenericEntityFactory>(2, php_array!["prop1" => "foo"]);
    let expected = create_many::<GenericEntityFactory>(2, php_array!["prop1" => "bar"]);

    let found = ok(repository::<GenericEntityFactory>().find_by(
        &php_array!["prop1" => "bar"],
        None,
        None,
        None,
    ));
    assert_same_objects(&expected, &found);
}

#[test]
fn it_can_find_by_two_params() {
    let _test = test();
    create_many::<GenericEntityFactory>(2, php_array!["prop1" => "foo", "propInteger" => 1]);
    let expected =
        create_many::<GenericEntityFactory>(2, php_array!["prop1" => "bar", "propInteger" => 2]);

    let found = ok(repository::<GenericEntityFactory>().find_by(
        &php_array!["prop1" => "bar", "propInteger" => 2],
        None,
        None,
        None,
    ));
    assert_same_objects(&expected, &found);
}

#[test]
fn it_can_limit_find_by_results() {
    let _test = test();
    create_many::<GenericEntityFactory>(5, php_array!["prop1" => "bar"]);
    create_many::<GenericEntityFactory>(5, php_array!["prop1" => "foo"]);

    let found = ok(repository::<GenericEntityFactory>().find_by(
        &php_array!["prop1" => "foo"],
        None,
        Some(2),
        None,
    ));
    assert_eq!(2, found.len());
    for item in &found {
        assert_eq!(s("foo"), call(item, "getProp1", &[]));
    }
}

#[test]
fn it_can_order_find_by_results() {
    let _test = test();
    create_many::<GenericEntityFactory>(10, random_integers());

    let found = find_foo_by_integer("asc", None, None);
    assert_eq!(10, found.len());

    let integers = integers(&found);
    assert!(integers.is_sorted(), "{integers:?}");
}

#[test]
fn it_can_order_desc_find_by_results() {
    let _test = test();
    create_many::<GenericEntityFactory>(10, random_integers());

    let found = find_foo_by_integer("desc", None, None);
    assert_eq!(10, found.len());

    let integers = integers(&found);
    assert!(integers.is_sorted_by(|a, b| a >= b), "{integers:?}");
}

#[test]
fn it_can_use_offset() {
    let _test = test();
    create_many::<GenericEntityFactory>(4, indexes());

    let found = find_foo_by_integer("asc", None, Some(1));

    assert_eq!(vec![2, 3, 4], integers(&found));
}

#[test]
fn it_can_use_limit_and_offset() {
    let _test = test();
    create_many::<GenericEntityFactory>(4, indexes());

    let found = find_foo_by_integer("asc", Some(2), Some(1));

    assert_eq!(vec![2, 3], integers(&found));
}

#[test]
fn it_can_find_one_by() {
    let _test = test();
    create_many::<GenericEntityFactory>(2, php_array!["prop1" => "foo"]);
    let expected = create_many::<GenericEntityFactory>(2, php_array!["prop1" => "bar"]);

    let found = ok(repository::<GenericEntityFactory>().find_one_by(&php_array!["prop1" => "bar"]))
        .expect("an object");
    assert_same_objects(&expected[..1], &[found]);
}

#[test]
fn it_can_find_by_entity() {
    let _test = test();
    create_many::<ContactFactory>(
        2,
        Attributes::Callable(Arc::new(|_| {
            let category = create_one::<CategoryFactory>(PhpArray::new());
            Ok(php_array!["category" => Value::Object(category)])
        })),
    );

    let category = Value::Object(create_one::<CategoryFactory>(PhpArray::new()));
    let contacts = create_many::<ContactFactory>(2, php_array!["category" => category.clone()]);

    let contacts_found = ok(repository::<ContactFactory>().find_by(
        &php_array!["category" => category],
        None,
        None,
        None,
    ));
    assert_same_objects(&contacts, &contacts_found);
}

#[test]
fn it_can_find_by_embeddable() {
    let _test = test();
    let factory = ok(persistent_factory(
        WITH_EMBEDDABLE_ENTITY,
        Attributes::default(),
    ));
    let embeddable = |prop1: &str| Value::Object(ok(construct(EMBEDDABLE, &[s(prop1)])));
    ok(factory.create_object(Attributes::Array(
        php_array!["embeddable" => embeddable("foo")],
    )));
    let e = embeddable("bar");
    let o = ok(factory.create_object(Attributes::Array(php_array!["embeddable" => e.clone()])));

    ok(ok(Factory::assert(factory.definition())).count(2, &PhpArray::new()));
    let found = ok(ok(Factory::repository(factory.definition())).find_by(
        &php_array!["embeddable" => e],
        None,
        None,
        None,
    ));
    assert_same_objects(&[o], &found);
}

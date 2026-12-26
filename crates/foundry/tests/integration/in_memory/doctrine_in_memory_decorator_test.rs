//! Upstream: zenstruck/foundry tests/Integration/InMemory/DoctrineInMemoryDecoratorTest.php

use php2rs_compatibility_tools::value::{Object, PhpArray, Value, php_array};
use php2rs_zenstruck_foundry::factory::{Attributes, Factory, FactoryDefinition};
use php2rs_zenstruck_foundry::functions;
use php2rs_zenstruck_foundry::functions::faker;
use php2rs_zenstruck_foundry::persistence::functions::persistent_factory;
use php2rs_zenstruck_foundry::persistence::repository_decorator::RepositoryDecorator;

use super::{assert_same_objects, repository};
use crate::fixture::classes::{EMBEDDABLE, WITH_EMBEDDABLE_ENTITY};
use crate::fixture::factories::{CategoryFactory, ContactFactory, GenericEntityFactory};
use crate::fixture::{assert_throws, call, create_one, new, objects, s};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, TestClass, Traits};

/// `#[AsInMemoryTest]`.
fn test() -> KernelTest {
    KernelTest::start(&TestClass {
        in_memory: true,
        ..TestClass::new(
            "Zenstruck\\Foundry\\Tests\\Integration\\InMemory\\DoctrineInMemoryDecoratorTest",
            Traits::Extension,
        )
    })
}

/// `$factory::createMany($count, $attributes)`.
fn create_many<D: FactoryDefinition + Default>(
    count: usize,
    attributes: impl Into<Attributes>,
) -> Vec<Object> {
    objects(&ok(ok(new::<D>().many(count)).create(attributes.into())))
}

/// `$repository->findBy($criteria, $orderBy, $limit, $offset)`.
fn find_by(
    repository: &RepositoryDecorator,
    criteria: &PhpArray,
    order_by: Option<&str>,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Vec<Object> {
    let order_by = order_by.map(|direction| php_array!["propInteger" => direction]);
    ok(repository.find_by(criteria, order_by.as_ref(), limit, offset))
}

/// `$item->getPropInteger()` of each item.
fn integers(items: &[Object]) -> Vec<i64> {
    items
        .iter()
        .map(|item| match call(item, "getPropInteger", &[]) {
            Value::Int(integer) => integer,
            other => panic!("{other:?} is not an integer"),
        })
        .collect()
}

/// Ten entities whose `propInteger` is `faker()->numberBetween()`.
fn create_random_integers() {
    create_many::<GenericEntityFactory>(
        10,
        Attributes::callable(|_| {
            Ok(
                php_array!["prop1" => "foo", "propInteger" => faker()?.number_between(0, 2_147_483_647)],
            )
        }),
    );
}

/// Four entities whose `propInteger` is the index.
fn create_index_integers() {
    create_many::<GenericEntityFactory>(
        4,
        Attributes::callable(|i| Ok(php_array!["prop1" => "foo", "propInteger" => i])),
    );
}

#[test]
fn it_can_find_by_one_param() {
    let _test = test();
    create_many::<GenericEntityFactory>(2, php_array!["prop1" => "foo"]);
    let expected = create_many::<GenericEntityFactory>(2, php_array!["prop1" => "bar"]);

    let found = find_by(
        &repository::<GenericEntityFactory>(),
        &php_array!["prop1" => "bar"],
        None,
        None,
        None,
    );

    assert_same_objects(&expected, &found);
}

#[test]
fn it_can_find_by_two_params() {
    let _test = test();
    create_many::<GenericEntityFactory>(2, php_array!["prop1" => "foo", "propInteger" => 1]);
    let expected =
        create_many::<GenericEntityFactory>(2, php_array!["prop1" => "bar", "propInteger" => 2]);

    let found = find_by(
        &repository::<GenericEntityFactory>(),
        &php_array!["prop1" => "bar", "propInteger" => 2],
        None,
        None,
        None,
    );

    assert_same_objects(&expected, &found);
}

#[test]
fn it_can_limit_find_by_results() {
    let _test = test();
    create_many::<GenericEntityFactory>(5, php_array!["prop1" => "bar"]);
    create_many::<GenericEntityFactory>(5, php_array!["prop1" => "foo"]);

    let found = find_by(
        &repository::<GenericEntityFactory>(),
        &php_array!["prop1" => "foo"],
        None,
        Some(2),
        None,
    );

    assert_eq!(2, found.len());
    for item in &found {
        assert_eq!(s("foo"), call(item, "getProp1", &[]));
    }
}

#[test]
fn it_can_order_find_by_results() {
    let _test = test();
    create_random_integers();

    let found = find_by(
        &repository::<GenericEntityFactory>(),
        &php_array!["prop1" => "foo"],
        Some("asc"),
        None,
        None,
    );

    assert_eq!(10, found.len());
    let integers = integers(&found);
    let mut sorted = integers.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, integers);
}

#[test]
fn it_can_order_desc_find_by_results() {
    let _test = test();
    create_random_integers();

    let found = find_by(
        &repository::<GenericEntityFactory>(),
        &php_array!["prop1" => "foo"],
        Some("desc"),
        None,
        None,
    );

    assert_eq!(10, found.len());
    let integers = integers(&found);
    let mut sorted = integers.clone();
    sorted.sort_unstable();
    sorted.reverse();
    assert_eq!(sorted, integers);
}

#[test]
fn it_can_use_offset() {
    let _test = test();
    create_index_integers();

    let found = find_by(
        &repository::<GenericEntityFactory>(),
        &php_array!["prop1" => "foo"],
        Some("asc"),
        None,
        Some(1),
    );

    assert_eq!(vec![2, 3, 4], integers(&found));
}

#[test]
fn it_can_use_limit_and_offset() {
    let _test = test();
    create_index_integers();

    let found = find_by(
        &repository::<GenericEntityFactory>(),
        &php_array!["prop1" => "foo"],
        Some("asc"),
        Some(2),
        Some(1),
    );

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
        Attributes::callable(|_| {
            Ok(
                php_array!["category" => Value::Object(create_one::<CategoryFactory>(PhpArray::new()))],
            )
        }),
    );

    let category = Value::Object(create_one::<CategoryFactory>(PhpArray::new()));
    let contacts = create_many::<ContactFactory>(2, php_array!["category" => category.clone()]);

    let found = find_by(
        &repository::<ContactFactory>(),
        &php_array!["category" => category],
        None,
        None,
        None,
    );

    assert_same_objects(&contacts, &found);
}

#[test]
fn it_can_find_by_embeddable() {
    let _test = test();
    let factory = ok(persistent_factory(
        WITH_EMBEDDABLE_ENTITY,
        Attributes::default(),
    ));
    let embeddable = |prop1: &str| {
        Value::Object(ok(functions::object(
            EMBEDDABLE,
            Attributes::Array(php_array!["prop1" => prop1]),
        )))
    };
    ok(factory.create_object(Attributes::Array(
        php_array!["embeddable" => embeddable("foo")],
    )));
    let e = embeddable("bar");
    let o = ok(factory.create_object(Attributes::Array(php_array!["embeddable" => e.clone()])));

    ok(ok(Factory::assert(factory.definition())).count(2, &PhpArray::new()));

    let found = find_by(
        &ok(Factory::repository(factory.definition())),
        &php_array!["embeddable" => e],
        None,
        None,
        None,
    );

    assert_same_objects(&[o], &found);
}

/// Not upstream's: what the adapter does not support.
#[test]
fn it_throws_for_what_it_does_not_support() {
    let _test = test();
    create_many::<GenericEntityFactory>(2, php_array!["prop1" => "foo"]);
    let repository = repository::<GenericEntityFactory>();

    assert_throws(
        repository.find(&Value::Int(1)),
        "BadMethodCallException",
        "find() is not supported in in-memory repositories. Use findBy() instead.",
    );
    assert_throws(
        repository.find_by(
            &PhpArray::new(),
            Some(&php_array!["prop1" => "asc", "propInteger" => "asc"]),
            None,
            None,
        ),
        "InvalidArgumentException",
        "Order by multiple fields is not supported.",
    );
}

/// Not upstream's: `array_slice()` counts a negative number from the end.
#[test]
fn a_negative_offset_or_limit_counts_from_the_end() {
    let _test = test();
    create_index_integers();
    let repository = repository::<GenericEntityFactory>();
    let found = |limit, offset| {
        integers(&find_by(
            &repository,
            &PhpArray::new(),
            Some("ASC"),
            limit,
            offset,
        ))
    };

    assert_eq!(vec![3, 4], found(None, Some(-2)));
    assert_eq!(vec![1, 2, 3], found(Some(-1), None));
    assert_eq!(vec![1, 2, 3, 4], found(None, Some(-9)));
    assert_eq!(found(Some(-9), None), [] as [i64; 0]);
    assert_eq!(found(Some(0), None), [] as [i64; 0]);
    assert_eq!(found(None, Some(9)), [] as [i64; 0]);
}

//! `DataProviderWithPersistentFactoryTestCase` (`#[ResetDatabase]`): the
//! data providers that use a persistent factory, which each subclass runs
//! on its persistence layer ([`DataProviderWithPersistentFactoryTestCase`]).
//!
//! Upstream: zenstruck/foundry tests/Integration/DataProvider/DataProviderWithPersistentFactoryTestCase.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory hook is shared by its factories (Arc)"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::value::same_object;
use php2rs_compatibility_tools::value::{Object, PhpArray, Value, php_array};
use php2rs_zenstruck_foundry::factory::{Attributes, Factory};
use php2rs_zenstruck_foundry::factory_collection::{Iterable, Sequence};

use crate::fixture::factories::Object1Factory;
use crate::fixture::{call, create_one, object, objects, prop, s, text, try_call};
use crate::integration::persistence::auto_refresh_test_case::assert_persisted;
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, TestClass, Traits};
use crate::kernel::{USE_PHP_84_LAZY_OBJECTS, lock_globals};

/// `'value set in data provider'`.
const VALUE: &str = "value set in data provider";

/// What a subclass gives.
pub trait DataProviderWithPersistentFactoryTestCase {
    /// The test class (`static::class`).
    const CLASS: &'static str;

    /// `factory()`.
    fn factory() -> Factory;

    /// `objectWithReadonlyFactory()`.
    fn object_with_readonly_factory() -> Factory;
}

/// The class, with
/// `#[RequiresEnvironmentVariable('USE_PHP_84_LAZY_OBJECTS', '1')]`.
fn class<C: DataProviderWithPersistentFactoryTestCase>() -> TestClass {
    let class = TestClass::new(C::CLASS, Traits::ExtensionAndResetDatabase);
    lock_globals(&class.globals)
        .env
        .insert(USE_PHP_84_LAZY_OBJECTS, Value::from("1"));
    class
}

/// The attributes `['prop1' => 'value set in data provider']`.
fn value() -> PhpArray {
    php_array!["prop1" => VALUE]
}

/// `$object->getProp1()`.
#[track_caller]
fn prop1(object: &Object) -> String {
    text(&call(object, "getProp1", &[]))
}

/// `$factory->create($attributes)`.
fn create(factory: &Factory, attributes: PhpArray) -> Object {
    ok(factory.create_object(Attributes::Array(attributes)))
}

/// `$factory::createOne($attributes)`.
fn create_one_of(factory: &Factory, attributes: PhpArray) -> Object {
    object(&ok(Factory::create_one(
        Arc::clone(factory.definition()),
        Attributes::Array(attributes),
    )))
}

/// `static::factory()::assert()->count($count)`.
#[track_caller]
fn assert_count(factory: &Factory, count: i64) {
    ok(ok(Factory::assert(factory.definition())).count(count, &PhpArray::new()));
}

/// Runs `test` with each data set of `provider`, the data provider of the
/// test `method`.
#[track_caller]
fn with_data_sets<C: DataProviderWithPersistentFactoryTestCase>(
    method: &str,
    provider: fn() -> Vec<Vec<Object>>,
    test: impl Fn(&[Object]),
) {
    let class = class::<C>();
    let count = class.data_provider(method, provider).len();
    for index in 0..count {
        let data_set = class.data_provider(method, provider).swap_remove(index);
        let provided_data = PhpArray::list(data_set.iter().cloned().map(Value::Object));
        let _test = KernelTest::with_provided_data(&class, &Value::Array(provided_data));
        test(&data_set);
    }
}

/// `createOneObjectInDataProvider()`.
fn create_one_object_in_data_provider<C: DataProviderWithPersistentFactoryTestCase>()
-> Vec<Vec<Object>> {
    vec![
        vec![create_one_of(&C::factory(), value())],
        vec![create(&C::factory(), value())],
    ]
}

/// `assert_it_can_create_one_object_in_data_provider()`, as the test
/// `method`.
pub fn can_create_one_object<C: DataProviderWithPersistentFactoryTestCase>(method: &str) {
    with_data_sets::<C>(
        method,
        create_one_object_in_data_provider::<C>,
        |provided| {
            assert_count(&C::factory(), 1);

            assert_eq!(VALUE, prop1(&provided[0]));

            assert_persisted(&provided[0]);
        },
    );
}

/// `assert_it_provided_instance_is_the_same_than_returned_by_repository()`.
pub fn is_the_same_than_returned_by_repository<C: DataProviderWithPersistentFactoryTestCase>() {
    with_data_sets::<C>(
        "assert_it_provided_instance_is_the_same_than_returned_by_repository",
        create_one_object_in_data_provider::<C>,
        |provided| {
            assert_count(&C::factory(), 1);

            let first = ok(ok(Factory::repository(C::factory().definition())).first_or_fail("id"));
            assert!(same_object(&first, &provided[0]));
        },
    );
}

/// `createMultipleObjectsInDataProvider()`.
fn create_multiple_objects_in_data_provider<C: DataProviderWithPersistentFactoryTestCase>()
-> Vec<Vec<Object>> {
    let factory = C::factory();
    let definition = || Arc::clone(factory.definition());
    let sequence = || {
        Sequence::Iterable(Iterable::Array(PhpArray::list([
            Value::Array(php_array!["prop1" => "prop 1"]),
            Value::Array(php_array!["prop1" => "prop 2"]),
        ])))
    };
    let indexed = || {
        Attributes::callable(|index| Ok(php_array!["prop1" => format!("prop {index}").as_str()]))
    };
    [
        ok(Factory::create_sequence(definition(), sequence())),
        ok(ok(factory.sequence(sequence())).create(Attributes::default())),
        ok(Factory::create_many(definition(), 2, indexed())),
        ok(ok(factory.many(2)).create(indexed())),
    ]
    .iter()
    .map(|provided| objects(provided))
    .collect()
}

/// `assert_it_can_create_multiple_objects_in_data_provider()`.
pub fn can_create_multiple_objects<C: DataProviderWithPersistentFactoryTestCase>() {
    with_data_sets::<C>(
        "assert_it_can_create_multiple_objects_in_data_provider",
        create_multiple_objects_in_data_provider::<C>,
        |provided| {
            assert_count(&C::factory(), 2);

            assert_eq!("prop 1", prop1(&provided[0]));
            assert_eq!("prop 2", prop1(&provided[1]));
        },
    );
}

/// `assert_it_can_use_data_provider_returning_array()`.
pub fn can_use_data_provider_returning_array<C: DataProviderWithPersistentFactoryTestCase>() {
    with_data_sets::<C>(
        "assert_it_can_use_data_provider_returning_array",
        create_one_object_in_data_provider::<C>,
        |provided| {
            assert_count(&C::factory(), 1);

            assert_eq!(VALUE, prop1(&provided[0]));
        },
    );
}

/// `multipleDataProviders1()` or `multipleDataProviders2()`: `COUNT`
/// objects.
fn multiple_data_providers<C: DataProviderWithPersistentFactoryTestCase, const COUNT: usize>()
-> Vec<Vec<Object>> {
    vec![objects(&ok(Factory::create_many(
        Arc::clone(C::factory().definition()),
        COUNT,
        Attributes::Array(value()),
    )))]
}

/// `assert_it_can_use_multiple_data_providers()`.
pub fn can_use_multiple_data_providers<C: DataProviderWithPersistentFactoryTestCase>() {
    let assert = |provided: &[Object], expected_count: i64| {
        assert_count(&C::factory(), expected_count);

        for provided_datum in provided {
            assert_eq!(VALUE, prop1(provided_datum));
        }
    };
    let method = "assert_it_can_use_multiple_data_providers";
    with_data_sets::<C>(method, multiple_data_providers::<C, 1>, |provided| {
        assert(provided, 1);
    });
    with_data_sets::<C>(method, multiple_data_providers::<C, 2>, |provided| {
        assert(provided, 2);
    });
}

/// `assert_using_getter_on_persisted_object_created_in_a_data_provider_throws()`.
pub fn using_getter_on_persisted_object_throws<C: DataProviderWithPersistentFactoryTestCase>() {
    let e = class::<C>().data_provider(
        "assert_using_getter_on_persisted_object_created_in_a_data_provider_throws",
        || {
            try_call(
                &create_one_of(&C::factory(), PhpArray::new()),
                "getProp1",
                &[],
            )
        },
    );

    let e = e.expect_err("an exception");
    assert_eq!("LogicException", e.class);
    assert!(
        e.message
            .to_string_lossy()
            .starts_with("Cannot access to a persisted object inside a data provider.")
    );
}

/// `assert_it_can_use_getter_on_non_persisted_object_created_in_data_provider()`.
pub fn can_use_getter_on_non_persisted_object<C: DataProviderWithPersistentFactoryTestCase>() {
    let provided_data = class::<C>().data_provider(
        "assert_it_can_use_getter_on_non_persisted_object_created_in_data_provider",
        || {
            let factory = C::factory().without_persisting();
            let many = ok(ok(factory.many(1)).create(Attributes::default()));
            [
                create_one::<Object1Factory>(PhpArray::new()),
                create(&factory, PhpArray::new()),
                object(&many[0]),
            ]
            .map(|object| prop1(&object))
        },
    );

    assert_eq!(
        ["router-constructor", "default1", "default1"],
        provided_data
    );
}

/// `createOneObjectInDataProviderWithAfterPersistCallback()`.
fn create_one_object_with_after_persist_callback<C: DataProviderWithPersistentFactoryTestCase>()
-> Vec<Vec<Object>> {
    let factory = C::factory().after_persist(
        Arc::new(|object, _, _| try_call(object, "setProp1", &[s("after persist callback")])),
        0,
    );
    vec![vec![create(&factory, PhpArray::new())]]
}

/// `assert_after_persist_callbacks_are_triggered()`.
pub fn after_persist_callbacks_are_triggered<C: DataProviderWithPersistentFactoryTestCase>() {
    with_data_sets::<C>(
        "assert_after_persist_callbacks_are_triggered",
        create_one_object_with_after_persist_callback::<C>,
        |provided| {
            assert_count(&C::factory(), 1);

            assert_eq!("after persist callback", prop1(&provided[0]));
        },
    );
}

/// `createObjectWithReadonlyProperties()`.
fn create_object_with_readonly_properties<C: DataProviderWithPersistentFactoryTestCase>()
-> Vec<Vec<Object>> {
    vec![vec![create(
        &C::object_with_readonly_factory(),
        PhpArray::new(),
    )]]
}

/// `assert_it_can_create_objects_with_readonly_properties()`.
pub fn can_create_objects_with_readonly_properties<C: DataProviderWithPersistentFactoryTestCase>() {
    with_data_sets::<C>(
        "assert_it_can_create_objects_with_readonly_properties",
        create_object_with_readonly_properties::<C>,
        |provided| {
            assert_count(&C::object_with_readonly_factory(), 1);

            assert_eq!(Value::Int(1), prop(&provided[0], "prop"));
        },
    );
}

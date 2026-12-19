//! `DataProviderWithPersistentFactoryTestCase`: the tests each subclass runs
//! on its persistence layer. `data_set` is an index in the data sets of the
//! test's provider.
//!
//! Upstream: zenstruck/foundry tests/Integration/DataProvider/DataProviderWithPersistentFactoryTestCase.php

use std::sync::Arc;

use foundry::factory::{Attributes, Factory, FactoryDefinition};
use foundry::factory_collection::Sequence;
use foundry::persistence::functions::assert_persisted;
use foundry::persistence::proxy_generator;
use php_value::{Object, PhpArray, Thrown, Value, php_array};

use crate::fixture::factories::Object1Factory;
use crate::fixture::{call, create_one, object, prop, s, try_call};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, ProvidedData, TestClass};

/// What a subclass gives.
pub(super) trait TestCase {
    /// The test class (`#[ResetDatabase]`, with the extension), with
    /// `USE_PHP_84_LAZY_OBJECTS=1`.
    fn test_class() -> TestClass;

    /// `factory()`.
    fn factory() -> Arc<dyn FactoryDefinition>;

    /// `objectWithReadonlyFactory()`.
    fn object_with_readonly_factory() -> Factory;
}

const PROP1: &str = "value set in data provider";

/// The test `method`, with a data set of `provider`.
fn test<C: TestCase, T: ProvidedData>(
    method: &str,
    data_set: usize,
    provider: impl FnOnce() -> Vec<T>,
) -> (KernelTest, T) {
    KernelTest::with_data(&C::test_class(), method, &[], data_set, provider)
}

/// `static::factory()`.
fn factory<C: TestCase>() -> Factory {
    ok(Factory::new(C::factory(), Attributes::default()))
}

/// `['prop1' => $prop1]`.
fn with_prop1(prop1: &str) -> Attributes {
    Attributes::Array(php_array!["prop1" => prop1])
}

/// `$object->getProp1()`.
fn get_prop1(object: &Object) -> Value {
    call(object, "getProp1", &[])
}

/// `$factory::assert()->count($count)`.
#[track_caller]
fn assert_count(factory: &Factory, count: i64) {
    ok(ok(Factory::assert(factory.definition())).count(count, &PhpArray::new()));
}

/// `createOneObjectInDataProvider()`, and `dataProviderRetuningArray()`.
fn create_one_object_in_data_provider<C: TestCase>() -> Vec<Vec<Value>> {
    vec![
        // 'createOne()'
        vec![ok(Factory::create_one(C::factory(), with_prop1(PROP1)))],
        // 'create()'
        vec![ok(factory::<C>().create(with_prop1(PROP1)))],
    ]
}

/// `assert_it_can_create_one_object_in_data_provider()`, and the tests
/// (`method`) that call it with the same data provider.
pub(super) fn assert_it_can_create_one_object_in_data_provider<C: TestCase>(
    method: &str,
    data_set: usize,
) {
    let (_test, data) = test::<C, _>(method, data_set, create_one_object_in_data_provider::<C>);
    let provided_data = object(&data[0]);

    assert_count(&factory::<C>(), 1);

    assert_eq!(s(PROP1), get_prop1(&provided_data));

    ok(assert_persisted(&provided_data, None));
}

/// `assert_it_provided_instance_is_the_same_than_returned_by_repository()`.
pub(super) fn assert_it_provided_instance_is_the_same_than_returned_by_repository<C: TestCase>(
    data_set: usize,
) {
    let (_test, data) = test::<C, _>(
        "assert_it_provided_instance_is_the_same_than_returned_by_repository",
        data_set,
        create_one_object_in_data_provider::<C>,
    );

    assert_count(&factory::<C>(), 1);

    let repository = ok(Factory::repository(&C::factory()));
    let first = Value::Object(ok(repository.first_or_fail("id")));
    ok(proxy_generator::unwrap(&first));
    ok(proxy_generator::unwrap(&data[0]));
    assert!(first.identical(&data[0]));
}

/// `assert_it_can_create_multiple_objects_in_data_provider()`.
pub(super) fn assert_it_can_create_multiple_objects_in_data_provider<C: TestCase>(
    data_set: usize,
) {
    let (_test, provided_data) = test::<C, _>(
        "assert_it_can_create_multiple_objects_in_data_provider",
        data_set,
        || {
            let sequence = || {
                Sequence::array(PhpArray::list(
                    ["prop 1", "prop 2"]
                        .map(|prop1| Value::Array(php_array!["prop1" => prop1]))
                        .to_vec(),
                ))
            };
            let indexed = || {
                Attributes::Callable(Arc::new(|i| {
                    Ok(php_array!["prop1" => format!("prop {i}")])
                }))
            };
            vec![
                // 'createSequence()'
                ok(Factory::create_sequence(C::factory(), sequence())),
                // 'sequence()->create()'
                ok(ok(factory::<C>().sequence(sequence())).create(Attributes::default())),
                // 'createMany()'
                ok(Factory::create_many(C::factory(), 2, indexed())),
                // 'many()->create()'
                ok(ok(factory::<C>().many(2)).create(indexed())),
            ]
        },
    );

    assert_count(&factory::<C>(), 2);

    assert_eq!(s("prop 1"), get_prop1(&object(&provided_data[0])));
    assert_eq!(s("prop 2"), get_prop1(&object(&provided_data[1])));
}

/// `assert_it_can_use_data_provider_returning_array()`.
pub(super) fn assert_it_can_use_data_provider_returning_array<C: TestCase>(data_set: usize) {
    let (_test, data) = test::<C, _>(
        "assert_it_can_use_data_provider_returning_array",
        data_set,
        create_one_object_in_data_provider::<C>,
    );

    assert_count(&factory::<C>(), 1);

    assert_eq!(s(PROP1), get_prop1(&object(&data[0])));
}

/// `assert_it_can_use_multiple_data_providers()`: the providers
/// `multipleDataProviders1()` and `multipleDataProviders2()` give one and
/// two objects.
pub(super) fn assert_it_can_use_multiple_data_providers<C: TestCase>(expected_count: u8) {
    let (_test, provided_data) =
        test::<C, _>("assert_it_can_use_multiple_data_providers", 0, || {
            vec![ok(Factory::create_many(
                C::factory(),
                usize::from(expected_count),
                with_prop1(PROP1),
            ))]
        });

    assert_count(&factory::<C>(), i64::from(expected_count));

    for provided_datum in &provided_data {
        assert_eq!(s(PROP1), get_prop1(&object(provided_datum)));
    }
}

/// `assert_using_getter_on_persisted_object_created_in_a_data_provider_throws()`.
pub(super) fn assert_using_getter_on_persisted_object_created_in_a_data_provider_throws<
    C: TestCase,
>() {
    let (_test, e) = test::<C, Option<Thrown>>(
        "assert_using_getter_on_persisted_object_created_in_a_data_provider_throws",
        0,
        || {
            let created = ok(Factory::create_one(C::factory(), Attributes::default()));
            vec![try_call(&object(&created), "getProp1", &[]).err()]
        },
    );
    let e = e.expect("an exception");

    assert_eq!("LogicException", e.class);
    assert!(
        e.message
            .to_string_lossy()
            .starts_with("Cannot access to a persisted object inside a data provider.")
    );
}

/// `assert_it_can_use_getter_on_non_persisted_object_created_in_data_provider()`.
pub(super) fn assert_it_can_use_getter_on_non_persisted_object_created_in_data_provider<
    C: TestCase,
>(
    data_set: usize,
) {
    let (_test, data) = test::<C, _>(
        "assert_it_can_use_getter_on_non_persisted_object_created_in_data_provider",
        data_set,
        || {
            let without_persisting = factory::<C>().without_persisting();
            let one = ok(without_persisting.create_object(Attributes::default()));
            let many = ok(ok(without_persisting.many(1)).create(Attributes::default()));
            vec![
                // 'object factory'
                vec![
                    get_prop1(&create_one::<Object1Factory>(PhpArray::new())),
                    s("router-constructor"),
                ],
                // 'persistent factory'
                vec![get_prop1(&one), s("default1")],
                // 'persistent factory using many'
                vec![get_prop1(&object(&many[0])), s("default1")],
            ]
        },
    );

    assert_eq!(data[1], data[0]);
}

/// `assert_after_persist_callbacks_are_triggered()`.
pub(super) fn assert_after_persist_callbacks_are_triggered<C: TestCase>() {
    let (_test, data) = test::<C, _>("assert_after_persist_callbacks_are_triggered", 0, || {
        let factory = factory::<C>().after_persist(
            Arc::new(|object, _, _| try_call(object, "setProp1", &[s("after persist callback")])),
            0,
        );
        vec![vec![ok(factory.create(Attributes::default()))]]
    });

    assert_count(&factory::<C>(), 1);

    assert_eq!(s("after persist callback"), get_prop1(&object(&data[0])));
}

/// `assert_it_can_create_objects_with_readonly_properties()`.
pub(super) fn assert_it_can_create_objects_with_readonly_properties<C: TestCase>() {
    let (_test, data) = test::<C, _>(
        "assert_it_can_create_objects_with_readonly_properties",
        0,
        || {
            let factory = C::object_with_readonly_factory();
            vec![vec![ok(factory.create(Attributes::default()))]]
        },
    );

    assert_count(&C::object_with_readonly_factory(), 1);

    assert_eq!(Value::Int(1), prop(&object(&data[0]), "prop"));
}

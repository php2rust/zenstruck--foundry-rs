//! Upstream: zenstruck/foundry tests/Integration/Faker/FakerSeedDoNotConflictWithDataProviderTest.php

use foundry::faker_adapter::FakerAdapter;
use foundry::phpunit::Attribute;
use php_value::{Object, PhpArray, Value, php_array};
use rstest::rstest;

use super::word;
use crate::fixture::factories::WithUniqueColumnFactory;
use crate::fixture::{call, create_one, object, s};
use crate::kernel::foundry_test::{KernelTest, TestClass};

/// The test `method` of `#[ResetDatabase]
/// FakerSeedDoNotConflictWithDataProviderTest`, with a data set of
/// `provider`.
fn test(
    method: &str,
    data_set: usize,
    provider: impl FnOnce() -> Vec<Vec<Value>>,
) -> (KernelTest, Vec<Value>) {
    KernelTest::with_data(
        &TestClass::with_extension(
            "Zenstruck\\Foundry\\Tests\\Integration\\Faker\\FakerSeedDoNotConflictWithDataProviderTest",
            vec![Attribute::ResetDatabase],
        ),
        method,
        &[],
        data_set,
        provider,
    )
}

/// `$withUniqueColumn->getUniqueCol()`.
fn unique_col(object: &Object) -> Value {
    call(object, "getUniqueCol", &[])
}

#[rstest]
#[case(0)]
#[case(1)]
fn no_conflict_with_data_providers(#[case] data_set: usize) {
    let (_test, data) = test("no_conflict_with_data_providers", data_set, || {
        let create = || {
            vec![Value::Object(create_one::<WithUniqueColumnFactory>(
                PhpArray::new(),
            ))]
        };
        vec![create(), create()]
    });

    assert_eq!(Some(1234), FakerAdapter::faker_seed());
    assert_ne!(
        unique_col(&object(&data[0])),
        unique_col(&create_one::<WithUniqueColumnFactory>(PhpArray::new())),
    );
}

#[rstest]
#[case(0)]
#[case(1)]
fn no_conflict_with_data_providers_using_faker(#[case] data_set: usize) {
    let (_test, data) = test(
        "no_conflict_with_data_providers_using_faker",
        data_set,
        || {
            let data_sets = ["sed", "et"].map(|expected| {
                let object =
                    create_one::<WithUniqueColumnFactory>(php_array!["uniqueCol" => word()]);
                vec![Value::Object(object), s(expected)]
            });

            assert_eq!(
                Some(1234),
                FakerAdapter::faker_seed(),
                "Faker seed should have been set even in data provider"
            );
            data_sets.into()
        },
    );

    assert_eq!(Some(1234), FakerAdapter::faker_seed());
    assert_eq!(data[1], unique_col(&object(&data[0])));
}

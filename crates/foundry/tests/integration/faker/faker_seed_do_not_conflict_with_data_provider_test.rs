//! Upstream: zenstruck/foundry tests/Integration/Faker/FakerSeedDoNotConflictWithDataProviderTest.php

use php2rs_compatibility_tools::value::{Object, PhpArray, Value, php_array};
use php2rs_zenstruck_foundry::faker_adapter::FakerAdapter;

use super::word;
use crate::fixture::factories::WithUniqueColumnFactory;
use crate::fixture::{call, create_one, text};
use crate::kernel::foundry_test::{KernelTest, TestClass, Traits};

/// `FakerSeedDoNotConflictWithDataProviderTest` (`#[ResetDatabase]`).
fn class() -> TestClass {
    TestClass::new(
        "Zenstruck\\Foundry\\Tests\\Integration\\Faker\\FakerSeedDoNotConflictWithDataProviderTest",
        Traits::ExtensionAndResetDatabase,
    )
}

/// `$object->getUniqueCol()`.
fn unique_col(object: &Object) -> String {
    text(&call(object, "getUniqueCol", &[]))
}

/// `WithUniqueColumnFactory::createOne($attributes)`.
fn with_unique_column(attributes: PhpArray) -> Object {
    create_one::<WithUniqueColumnFactory>(attributes)
}

#[test]
fn no_conflict_with_data_providers() {
    let class = class();
    let provided = class.data_provider("no_conflict_with_data_providers", || {
        [
            with_unique_column(PhpArray::new()),
            with_unique_column(PhpArray::new()),
        ]
    });

    for with_unique_column_from_data_provider in provided {
        let _test = KernelTest::with_provided_data(
            &class,
            &Value::Object(with_unique_column_from_data_provider.clone()),
        );
        assert_eq!(Some(1234), FakerAdapter::faker_seed());
        assert_ne!(
            unique_col(&with_unique_column_from_data_provider),
            unique_col(&with_unique_column(PhpArray::new())),
        );
    }
}

#[test]
fn no_conflict_with_data_providers_using_faker() {
    let class = class();
    let provided = class.data_provider("no_conflict_with_data_providers_using_faker", || {
        let provided = [("sed", word()), ("et", word())].map(|(expected, word)| {
            (
                with_unique_column(php_array!["uniqueCol" => word.as_str()]),
                expected,
            )
        });
        assert_eq!(
            Some(1234),
            FakerAdapter::faker_seed(),
            "Faker seed should have been set even in data provider"
        );
        provided
    });

    for (with_unique_column_from_data_provider, expected) in provided {
        let _test = KernelTest::with_provided_data(
            &class,
            &Value::Object(with_unique_column_from_data_provider.clone()),
        );
        assert_eq!(Some(1234), FakerAdapter::faker_seed());
        assert_eq!(expected, unique_col(&with_unique_column_from_data_provider));
    }
}

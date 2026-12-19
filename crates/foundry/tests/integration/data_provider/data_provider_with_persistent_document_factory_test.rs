//! Upstream: zenstruck/foundry tests/Integration/DataProvider/DataProviderWithPersistentDocumentFactoryTest.php

use std::sync::Arc;

use foundry::factory::{Attributes, Factory, FactoryDefinition};
use foundry::persistence::functions::persistent_factory;
use foundry::phpunit::Attribute;
use php_value::datetime::{DateTimeImmutable, date_default_timezone_get};
use php_value::{Value, php_array};
use php2rust_doctrine_orm::object::construct;
use rstest::rstest;

use super::data_provider_with_persistent_factory_test_case::{self as case, TestCase};
use crate::fixture::classes::EMBEDDABLE;
use crate::fixture::documents::{DOCUMENT_WITH_READONLY, GenericDocumentFactory};
use crate::fixture::s;
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::TestClass;
use crate::kernel::{globals_with_mongo, set_env};
use crate::requires_mongo;

/// `DataProviderWithPersistentDocumentFactoryTest`.
struct Test;

impl TestCase for Test {
    fn test_class() -> TestClass {
        let class = TestClass {
            globals: globals_with_mongo(),
            ..TestClass::with_extension(
                "Zenstruck\\Foundry\\Tests\\Integration\\DataProvider\\DataProviderWithPersistentDocumentFactoryTest",
                vec![Attribute::ResetDatabase],
            )
        };
        set_env(&class.globals, "USE_PHP_84_LAZY_OBJECTS", "1");
        class
    }

    fn factory() -> Arc<dyn FactoryDefinition> {
        Arc::new(GenericDocumentFactory)
    }

    fn object_with_readonly_factory() -> Factory {
        ok(persistent_factory(
            DOCUMENT_WITH_READONLY,
            Attributes::Array(php_array![
                "prop" => 1,
                "embedded" => Value::Object(ok(construct(EMBEDDABLE, &[s("value1")]))),
                "date" => DateTimeImmutable::now(date_default_timezone_get()).object(),
            ]),
        ))
    }
}

#[rstest]
#[case::create_one(0)]
#[case::create(1)]
fn assert_it_can_create_one_object_in_data_provider(#[case] data_set: usize) {
    requires_mongo!();
    case::assert_it_can_create_one_object_in_data_provider::<Test>(
        "assert_it_can_create_one_object_in_data_provider",
        data_set,
    );
}

#[rstest]
#[case::create_one(0)]
#[case::create(1)]
fn assert_multiple_tests_can_use_the_same_data_provider(#[case] data_set: usize) {
    requires_mongo!();
    case::assert_it_can_create_one_object_in_data_provider::<Test>(
        "assert_multiple_tests_can_use_the_same_data_provider",
        data_set,
    );
}

#[rstest]
#[case::create_one(0)]
#[case::create(1)]
fn assert_it_can_use_the_same_object_in_several_data_sets(#[case] data_set: usize) {
    requires_mongo!();
    case::assert_it_can_create_one_object_in_data_provider::<Test>(
        "assert_it_can_use_the_same_object_in_several_data_sets",
        data_set,
    );
}

#[rstest]
#[case::create_one(0)]
#[case::create(1)]
fn assert_it_provided_instance_is_the_same_than_returned_by_repository(#[case] data_set: usize) {
    requires_mongo!();
    case::assert_it_provided_instance_is_the_same_than_returned_by_repository::<Test>(data_set);
}

#[rstest]
#[case::create_sequence(0)]
#[case::sequence_create(1)]
#[case::create_many(2)]
#[case::many_create(3)]
fn assert_it_can_create_multiple_objects_in_data_provider(#[case] data_set: usize) {
    requires_mongo!();
    case::assert_it_can_create_multiple_objects_in_data_provider::<Test>(data_set);
}

#[rstest]
#[case::create_one(0)]
#[case::create(1)]
fn assert_it_can_use_data_provider_returning_array(#[case] data_set: usize) {
    requires_mongo!();
    case::assert_it_can_use_data_provider_returning_array::<Test>(data_set);
}

#[rstest]
#[case::multiple_data_providers_1(1)]
#[case::multiple_data_providers_2(2)]
fn assert_it_can_use_multiple_data_providers(#[case] expected_count: u8) {
    requires_mongo!();
    case::assert_it_can_use_multiple_data_providers::<Test>(expected_count);
}

#[test]
fn assert_using_getter_on_persisted_object_created_in_a_data_provider_throws() {
    requires_mongo!();
    case::assert_using_getter_on_persisted_object_created_in_a_data_provider_throws::<Test>();
}

#[rstest]
#[case::object_factory(0)]
#[case::persistent_factory(1)]
#[case::persistent_factory_using_many(2)]
fn assert_it_can_use_getter_on_non_persisted_object_created_in_data_provider(
    #[case] data_set: usize,
) {
    requires_mongo!();
    case::assert_it_can_use_getter_on_non_persisted_object_created_in_data_provider::<Test>(
        data_set,
    );
}

#[test]
fn assert_after_persist_callbacks_are_triggered() {
    requires_mongo!();
    case::assert_after_persist_callbacks_are_triggered::<Test>();
}

#[test]
fn assert_it_can_create_objects_with_readonly_properties() {
    requires_mongo!();
    case::assert_it_can_create_objects_with_readonly_properties::<Test>();
}

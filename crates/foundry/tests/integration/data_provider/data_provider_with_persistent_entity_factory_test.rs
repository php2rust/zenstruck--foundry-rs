//! Upstream: zenstruck/foundry tests/Integration/DataProvider/DataProviderWithPersistentEntityFactoryTest.php

use php2rs_compatibility_tools::value::datetime::{DateTimeImmutable, date_default_timezone_get};
use php2rs_compatibility_tools::value::{Value, php_array};
use php2rs_doctrine_orm::object::construct;
use php2rs_zenstruck_foundry::factory::Factory;

use super::data_provider_with_persistent_factory_test_case::{
    self as case, DataProviderWithPersistentFactoryTestCase,
};
use crate::fixture::classes::EMBEDDABLE;
use crate::fixture::edge_cases::edge_case;
use crate::fixture::factories::GenericEntityFactory;
use crate::fixture::{new, s};
use crate::integration::orm::edge_case::{factory, with};
use crate::integration::persistence::generic_factory_test_case::ok;

/// `DataProviderWithPersistentEntityFactoryTest`.
struct Case;

impl DataProviderWithPersistentFactoryTestCase for Case {
    const CLASS: &'static str = "Zenstruck\\Foundry\\Tests\\Integration\\DataProvider\\DataProviderWithPersistentEntityFactoryTest";

    fn factory() -> Factory {
        new::<GenericEntityFactory>()
    }

    fn object_with_readonly_factory() -> Factory {
        with(
            &factory(edge_case!("EntityWithReadonly\\EntityWithReadonly")),
            php_array![
                "prop" => 1,
                "embedded" => Value::Object(ok(construct(EMBEDDABLE, &[s("value1")]))),
                "date" => DateTimeImmutable::now(date_default_timezone_get()).object(),
            ],
        )
    }
}

#[test]
fn assert_it_can_create_one_object_in_data_provider() {
    case::can_create_one_object::<Case>("assert_it_can_create_one_object_in_data_provider");
}

#[test]
fn assert_it_provided_instance_is_the_same_than_returned_by_repository() {
    case::is_the_same_than_returned_by_repository::<Case>();
}

#[test]
fn assert_multiple_tests_can_use_the_same_data_provider() {
    case::can_create_one_object::<Case>("assert_multiple_tests_can_use_the_same_data_provider");
}

#[test]
fn assert_it_can_use_the_same_object_in_several_data_sets() {
    case::can_create_one_object::<Case>("assert_it_can_use_the_same_object_in_several_data_sets");
}

#[test]
fn assert_it_can_create_multiple_objects_in_data_provider() {
    case::can_create_multiple_objects::<Case>();
}

#[test]
fn assert_it_can_use_data_provider_returning_array() {
    case::can_use_data_provider_returning_array::<Case>();
}

#[test]
fn assert_it_can_use_multiple_data_providers() {
    case::can_use_multiple_data_providers::<Case>();
}

#[test]
fn assert_using_getter_on_persisted_object_created_in_a_data_provider_throws() {
    case::using_getter_on_persisted_object_throws::<Case>();
}

#[test]
fn assert_it_can_use_getter_on_non_persisted_object_created_in_data_provider() {
    case::can_use_getter_on_non_persisted_object::<Case>();
}

#[test]
fn assert_after_persist_callbacks_are_triggered() {
    case::after_persist_callbacks_are_triggered::<Case>();
}

#[test]
fn assert_it_can_create_objects_with_readonly_properties() {
    case::can_create_objects_with_readonly_properties::<Case>();
}

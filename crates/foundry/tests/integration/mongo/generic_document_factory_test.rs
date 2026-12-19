//! Upstream: zenstruck/foundry tests/Integration/Mongo/GenericDocumentFactoryTest.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by its factories (Arc)"
)]

use std::sync::Arc;

use foundry::factory::FactoryDefinition;

use crate::fixture::documents::{GENERIC_DOCUMENT, GenericDocumentFactory};
use crate::integration::persistence::generic_factory_test_case::{
    self as case, GenericFactoryTestCase,
};
use crate::kernel::foundry_test::{TestClass, Traits};
use crate::requires_mongo;

/// `GenericDocumentFactoryTest` (`use RequiresMongo;`).
struct GenericDocumentFactoryTest;

impl GenericFactoryTestCase for GenericDocumentFactoryTest {
    const CLASS: &'static str =
        "Zenstruck\\Foundry\\Tests\\Integration\\Mongo\\GenericDocumentFactoryTest";

    const MODEL_CLASS: &'static str = GENERIC_DOCUMENT;

    fn factory() -> Arc<dyn FactoryDefinition> {
        Arc::new(GenericDocumentFactory)
    }

    fn test_class() -> TestClass {
        TestClass::with_mongo(Self::CLASS, Traits::FactoriesAndResetDatabase)
    }
}

#[test]
fn can_create_and_update() {
    requires_mongo!();
    case::can_create_and_update::<GenericDocumentFactoryTest>();
}

#[test]
fn can_disable_auto_persist() {
    requires_mongo!();
    case::can_disable_auto_persist::<GenericDocumentFactoryTest>();
}

#[test]
fn can_refresh() {
    requires_mongo!();
    case::can_refresh::<GenericDocumentFactoryTest>();
}

#[test]
fn cannot_refresh_if_there_are_unsaved_changes() {
    requires_mongo!();
    case::cannot_refresh_if_there_are_unsaved_changes::<GenericDocumentFactoryTest>();
}

#[test]
fn can_delete() {
    requires_mongo!();
    case::can_delete::<GenericDocumentFactoryTest>();
}

#[test]
fn can_delete_a_detached_object() {
    requires_mongo!();
    case::can_delete_a_detached_object::<GenericDocumentFactoryTest>();
}

#[test]
fn repository_and_create_function() {
    requires_mongo!();
    case::repository_and_create_function::<GenericDocumentFactoryTest>();
}

#[test]
fn create_many() {
    requires_mongo!();
    case::create_many::<GenericDocumentFactoryTest>();
}

#[test]
fn find() {
    requires_mongo!();
    case::find::<GenericDocumentFactoryTest>();
}

#[test]
fn find_must_return_object() {
    requires_mongo!();
    case::find_must_return_object::<GenericDocumentFactoryTest>();
}

#[test]
fn find_by() {
    requires_mongo!();
    case::find_by::<GenericDocumentFactoryTest>();
}

#[test]
fn find_or_create() {
    requires_mongo!();
    case::find_or_create::<GenericDocumentFactoryTest>();
}

#[test]
fn random() {
    requires_mongo!();
    case::random::<GenericDocumentFactoryTest>();
}

#[test]
fn random_must_return_an_object() {
    requires_mongo!();
    case::random_must_return_an_object::<GenericDocumentFactoryTest>();
}

#[test]
fn random_or_create() {
    requires_mongo!();
    case::random_or_create::<GenericDocumentFactoryTest>();
}

#[test]
fn random_range_or_create_enough_object() {
    requires_mongo!();
    case::random_range_or_create_enough_object::<GenericDocumentFactoryTest>();
}

#[test]
fn random_range_or_create_not_enough_object() {
    requires_mongo!();
    case::random_range_or_create_not_enough_object::<GenericDocumentFactoryTest>();
}

#[test]
fn random_range_or_create_not_enough_object_with_criteria() {
    requires_mongo!();
    case::random_range_or_create_not_enough_object_with_criteria::<GenericDocumentFactoryTest>();
}

#[test]
fn random_range_or_create_no_object_with_criteria() {
    requires_mongo!();
    case::random_range_or_create_no_object_with_criteria::<GenericDocumentFactoryTest>();
}

#[test]
fn random_set() {
    requires_mongo!();
    case::random_set::<GenericDocumentFactoryTest>();
}

#[test]
fn random_set_requires_at_least_the_number_available() {
    requires_mongo!();
    case::random_set_requires_at_least_the_number_available::<GenericDocumentFactoryTest>();
}

#[test]
fn random_range() {
    requires_mongo!();
    case::random_range::<GenericDocumentFactoryTest>();
}

#[test]
fn random_range_requires_at_least_the_max_available() {
    requires_mongo!();
    case::random_range_requires_at_least_the_max_available::<GenericDocumentFactoryTest>();
}

#[test]
fn factory_count() {
    requires_mongo!();
    case::factory_count::<GenericDocumentFactoryTest>();
}

#[test]
fn truncate() {
    requires_mongo!();
    case::truncate::<GenericDocumentFactoryTest>();
}

#[test]
fn factory_all() {
    requires_mongo!();
    case::factory_all::<GenericDocumentFactoryTest>();
}

#[test]
fn repository_assertions() {
    requires_mongo!();
    case::repository_assertions::<GenericDocumentFactoryTest>();
}

#[test]
fn repository_is_lazy() {
    requires_mongo!();
    case::repository_is_lazy::<GenericDocumentFactoryTest>();
}

#[test]
fn flush_after() {
    requires_mongo!();
    case::flush_after_::<GenericDocumentFactoryTest>();
}

#[test]
fn can_disable_and_enable_persisting_globally() {
    requires_mongo!();
    case::can_disable_and_enable_persisting_globally::<GenericDocumentFactoryTest>();
}

#[test]
fn cannot_access_repository_method_when_persist_disabled() {
    requires_mongo!();
    case::cannot_access_repository_method_when_persist_disabled::<GenericDocumentFactoryTest>();
}

#[test]
fn can_persist_object_with_sequence() {
    requires_mongo!();
    case::can_persist_object_with_sequence::<GenericDocumentFactoryTest>();
}

#[test]
fn assert_persist_is_re_enabled_automatically() {
    requires_mongo!();
    case::assert_persist_is_re_enabled_automatically::<GenericDocumentFactoryTest>();
}

#[test]
fn assert_it_ca_create_object_with_dates() {
    requires_mongo!();
    case::assert_it_ca_create_object_with_dates::<GenericDocumentFactoryTest>();
}

#[test]
fn can_use_after_persist_with_attributes() {
    requires_mongo!();
    case::can_use_after_persist_with_attributes::<GenericDocumentFactoryTest>();
}

#[test]
fn it_actually_calls_post_persist_hook_after_persist_when_in_flush_after() {
    requires_mongo!();
    case::it_actually_calls_post_persist_hook_after_persist_when_in_flush_after::<
        GenericDocumentFactoryTest,
    >();
}

#[test]
fn it_actually_calls_post_persist_hook_after_persist_when_in_create_many() {
    requires_mongo!();
    case::it_actually_calls_post_persist_hook_after_persist_when_in_create_many::<
        GenericDocumentFactoryTest,
    >();
}

#[test]
fn can_use_priorities_in_hooks() {
    requires_mongo!();
    case::can_use_priorities_in_hooks::<GenericDocumentFactoryTest>();
}

#[test]
fn it_should_not_create_proxy_for_not_persistable_objects() {
    requires_mongo!();
    case::it_should_not_create_proxy_for_not_persistable_objects::<GenericDocumentFactoryTest>();
}

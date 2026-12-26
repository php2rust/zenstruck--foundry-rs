//! Upstream: zenstruck/foundry tests/Integration/Mongo/GenericDocumentFactoryTest.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by its factories (Arc)"
)]

use std::sync::Arc;

use php2rs_zenstruck_foundry::factory::FactoryDefinition;

use crate::fixture::documents::{GENERIC_DOCUMENT, GenericDocumentFactory};
use crate::integration::persistence::generic_factory_test_case::{
    self as case, GenericFactoryTestCase,
};

/// `GenericDocumentFactoryTest` (`use RequiresMongo;`).
struct GenericDocumentFactoryTest;

impl GenericFactoryTestCase for GenericDocumentFactoryTest {
    const CLASS: &'static str =
        "Zenstruck\\Foundry\\Tests\\Integration\\Mongo\\GenericDocumentFactoryTest";

    const MODEL_CLASS: &'static str = GENERIC_DOCUMENT;

    fn factory() -> Arc<dyn FactoryDefinition> {
        Arc::new(GenericDocumentFactory)
    }
}

#[test]
fn can_create_and_update() {
    case::can_create_and_update::<GenericDocumentFactoryTest>();
}

#[test]
fn can_disable_auto_persist() {
    case::can_disable_auto_persist::<GenericDocumentFactoryTest>();
}

#[test]
fn can_refresh() {
    case::can_refresh::<GenericDocumentFactoryTest>();
}

#[test]
fn cannot_refresh_if_there_are_unsaved_changes() {
    case::cannot_refresh_if_there_are_unsaved_changes::<GenericDocumentFactoryTest>();
}

#[test]
fn can_delete() {
    case::can_delete::<GenericDocumentFactoryTest>();
}

#[test]
fn can_delete_a_detached_object() {
    case::can_delete_a_detached_object::<GenericDocumentFactoryTest>();
}

#[test]
fn repository_and_create_function() {
    case::repository_and_create_function::<GenericDocumentFactoryTest>();
}

#[test]
fn create_many() {
    case::create_many::<GenericDocumentFactoryTest>();
}

#[test]
fn find() {
    case::find::<GenericDocumentFactoryTest>();
}

#[test]
fn find_must_return_object() {
    case::find_must_return_object::<GenericDocumentFactoryTest>();
}

#[test]
fn find_by() {
    case::find_by::<GenericDocumentFactoryTest>();
}

#[test]
fn find_or_create() {
    case::find_or_create::<GenericDocumentFactoryTest>();
}

#[test]
fn random() {
    case::random::<GenericDocumentFactoryTest>();
}

#[test]
fn random_must_return_an_object() {
    case::random_must_return_an_object::<GenericDocumentFactoryTest>();
}

#[test]
fn random_or_create() {
    case::random_or_create::<GenericDocumentFactoryTest>();
}

#[test]
fn random_range_or_create_enough_object() {
    case::random_range_or_create_enough_object::<GenericDocumentFactoryTest>();
}

#[test]
fn random_range_or_create_not_enough_object() {
    case::random_range_or_create_not_enough_object::<GenericDocumentFactoryTest>();
}

#[test]
fn random_range_or_create_not_enough_object_with_criteria() {
    case::random_range_or_create_not_enough_object_with_criteria::<GenericDocumentFactoryTest>();
}

#[test]
fn random_range_or_create_no_object_with_criteria() {
    case::random_range_or_create_no_object_with_criteria::<GenericDocumentFactoryTest>();
}

#[test]
fn random_set() {
    case::random_set::<GenericDocumentFactoryTest>();
}

#[test]
fn random_set_requires_at_least_the_number_available() {
    case::random_set_requires_at_least_the_number_available::<GenericDocumentFactoryTest>();
}

#[test]
fn random_range() {
    case::random_range::<GenericDocumentFactoryTest>();
}

#[test]
fn random_range_requires_at_least_the_max_available() {
    case::random_range_requires_at_least_the_max_available::<GenericDocumentFactoryTest>();
}

#[test]
fn factory_count() {
    case::factory_count::<GenericDocumentFactoryTest>();
}

#[test]
fn truncate() {
    case::truncate::<GenericDocumentFactoryTest>();
}

#[test]
fn factory_all() {
    case::factory_all::<GenericDocumentFactoryTest>();
}

#[test]
fn repository_assertions() {
    case::repository_assertions::<GenericDocumentFactoryTest>();
}

#[test]
fn repository_is_lazy() {
    case::repository_is_lazy::<GenericDocumentFactoryTest>();
}

#[test]
fn flush_after() {
    case::flush_after_::<GenericDocumentFactoryTest>();
}

#[test]
fn can_disable_and_enable_persisting_globally() {
    case::can_disable_and_enable_persisting_globally::<GenericDocumentFactoryTest>();
}

#[test]
fn cannot_access_repository_method_when_persist_disabled() {
    case::cannot_access_repository_method_when_persist_disabled::<GenericDocumentFactoryTest>();
}

#[test]
fn can_persist_object_with_sequence() {
    case::can_persist_object_with_sequence::<GenericDocumentFactoryTest>();
}

#[test]
fn assert_persist_is_re_enabled_automatically() {
    case::assert_persist_is_re_enabled_automatically::<GenericDocumentFactoryTest>();
}

#[test]
fn assert_it_ca_create_object_with_dates() {
    case::assert_it_ca_create_object_with_dates::<GenericDocumentFactoryTest>();
}

#[test]
fn can_use_after_persist_with_attributes() {
    case::can_use_after_persist_with_attributes::<GenericDocumentFactoryTest>();
}

#[test]
fn it_actually_calls_post_persist_hook_after_persist_when_in_flush_after() {
    case::it_actually_calls_post_persist_hook_after_persist_when_in_flush_after::<
        GenericDocumentFactoryTest,
    >();
}

#[test]
fn it_actually_calls_post_persist_hook_after_persist_when_in_create_many() {
    case::it_actually_calls_post_persist_hook_after_persist_when_in_create_many::<
        GenericDocumentFactoryTest,
    >();
}

#[test]
fn can_use_priorities_in_hooks() {
    case::can_use_priorities_in_hooks::<GenericDocumentFactoryTest>();
}

#[test]
fn it_should_not_create_proxy_for_not_persistable_objects() {
    case::it_should_not_create_proxy_for_not_persistable_objects::<GenericDocumentFactoryTest>();
}

//! Upstream: zenstruck/foundry tests/Integration/ORM/GenericEntityFactoryTest.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by its factories (Arc)"
)]

use std::sync::Arc;

use foundry::factory::FactoryDefinition;

use crate::fixture::classes::GENERIC_ENTITY;
use crate::fixture::factories::GenericEntityFactory;
use crate::integration::persistence::generic_factory_test_case::{self as case, GenericFactoryTestCase};

/// `GenericEntityFactoryTest` (`use RequiresORM;`: `DATABASE_URL` is set).
struct GenericEntityFactoryTest;

impl GenericFactoryTestCase for GenericEntityFactoryTest {
    const CLASS: &'static str = "Zenstruck\\Foundry\\Tests\\Integration\\ORM\\GenericEntityFactoryTest";

    const MODEL_CLASS: &'static str = GENERIC_ENTITY;

    fn factory() -> Arc<dyn FactoryDefinition> {
        Arc::new(GenericEntityFactory)
    }
}

#[test]
fn test() {
    case::test::<GenericEntityFactoryTest>();
}

#[test]
fn can_create_and_update() {
    case::can_create_and_update::<GenericEntityFactoryTest>();
}

#[test]
fn can_disable_auto_persist() {
    case::can_disable_auto_persist::<GenericEntityFactoryTest>();
}

#[test]
fn can_refresh() {
    case::can_refresh::<GenericEntityFactoryTest>();
}

#[test]
fn cannot_refresh_if_there_are_unsaved_changes() {
    case::cannot_refresh_if_there_are_unsaved_changes::<GenericEntityFactoryTest>();
}

#[test]
fn can_delete() {
    case::can_delete::<GenericEntityFactoryTest>();
}

#[test]
fn can_delete_a_detached_object() {
    case::can_delete_a_detached_object::<GenericEntityFactoryTest>();
}

#[test]
fn repository_and_create_function() {
    case::repository_and_create_function::<GenericEntityFactoryTest>();
}

#[test]
fn create_many() {
    case::create_many::<GenericEntityFactoryTest>();
}

#[test]
fn find() {
    case::find::<GenericEntityFactoryTest>();
}

#[test]
fn find_must_return_object() {
    case::find_must_return_object::<GenericEntityFactoryTest>();
}

#[test]
fn find_by() {
    case::find_by::<GenericEntityFactoryTest>();
}

#[test]
fn find_or_create() {
    case::find_or_create::<GenericEntityFactoryTest>();
}

#[test]
fn random() {
    case::random::<GenericEntityFactoryTest>();
}

#[test]
fn random_must_return_an_object() {
    case::random_must_return_an_object::<GenericEntityFactoryTest>();
}

#[test]
fn random_or_create() {
    case::random_or_create::<GenericEntityFactoryTest>();
}

#[test]
fn random_range_or_create_enough_object() {
    case::random_range_or_create_enough_object::<GenericEntityFactoryTest>();
}

#[test]
fn random_range_or_create_not_enough_object() {
    case::random_range_or_create_not_enough_object::<GenericEntityFactoryTest>();
}

#[test]
fn random_range_or_create_not_enough_object_with_criteria() {
    case::random_range_or_create_not_enough_object_with_criteria::<GenericEntityFactoryTest>();
}

#[test]
fn random_range_or_create_no_object_with_criteria() {
    case::random_range_or_create_no_object_with_criteria::<GenericEntityFactoryTest>();
}

#[test]
fn random_set() {
    case::random_set::<GenericEntityFactoryTest>();
}

#[test]
fn random_set_requires_at_least_the_number_available() {
    case::random_set_requires_at_least_the_number_available::<GenericEntityFactoryTest>();
}

#[test]
fn random_range() {
    case::random_range::<GenericEntityFactoryTest>();
}

#[test]
fn random_range_requires_at_least_the_max_available() {
    case::random_range_requires_at_least_the_max_available::<GenericEntityFactoryTest>();
}

#[test]
fn factory_count() {
    case::factory_count::<GenericEntityFactoryTest>();
}

#[test]
fn truncate() {
    case::truncate::<GenericEntityFactoryTest>();
}

#[test]
fn factory_all() {
    case::factory_all::<GenericEntityFactoryTest>();
}

#[test]
fn repository_assertions() {
    case::repository_assertions::<GenericEntityFactoryTest>();
}

#[test]
fn repository_is_lazy() {
    case::repository_is_lazy::<GenericEntityFactoryTest>();
}

#[test]
fn flush_after() {
    case::flush_after_::<GenericEntityFactoryTest>();
}

#[test]
fn can_disable_and_enable_persisting_globally() {
    case::can_disable_and_enable_persisting_globally::<GenericEntityFactoryTest>();
}

#[test]
fn cannot_access_repository_method_when_persist_disabled() {
    case::cannot_access_repository_method_when_persist_disabled::<GenericEntityFactoryTest>();
}

#[test]
fn can_persist_object_with_sequence() {
    case::can_persist_object_with_sequence::<GenericEntityFactoryTest>();
}

#[test]
fn assert_persist_is_re_enabled_automatically() {
    case::assert_persist_is_re_enabled_automatically::<GenericEntityFactoryTest>();
}

#[test]
fn assert_it_ca_create_object_with_dates() {
    case::assert_it_ca_create_object_with_dates::<GenericEntityFactoryTest>();
}

#[test]
fn can_use_after_persist_with_attributes() {
    case::can_use_after_persist_with_attributes::<GenericEntityFactoryTest>();
}

#[test]
fn it_actually_calls_post_persist_hook_after_persist_when_in_flush_after() {
    case::it_actually_calls_post_persist_hook_after_persist_when_in_flush_after::<GenericEntityFactoryTest>();
}

#[test]
fn it_actually_calls_post_persist_hook_after_persist_when_in_create_many() {
    case::it_actually_calls_post_persist_hook_after_persist_when_in_create_many::<GenericEntityFactoryTest>();
}

#[test]
fn can_use_priorities_in_hooks() {
    case::can_use_priorities_in_hooks::<GenericEntityFactoryTest>();
}

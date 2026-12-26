//! Upstream: zenstruck/foundry tests/Integration/Mongo/AutoRefreshTest.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by its factories (Arc)"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Value, php_array};
use php2rs_zenstruck_foundry::factory::{Attributes, Factory, FactoryDefinition};
use php2rs_zenstruck_foundry::persistence::functions::persistent_factory;
use rstest::rstest;

use crate::fixture::documents::{
    DOCUMENT_WITH_ONLY_PRIVATE_PROPERTIES, DOCUMENT_WITH_READONLY, GENERIC_DOCUMENT,
    GenericDocumentFactory, document_manager,
};
use crate::integration::persistence::auto_refresh_test_case::{
    self as case, AutoRefreshTestCase, RepositoryMethod,
};
use crate::integration::persistence::generic_factory_test_case::ok;

/// `AutoRefreshTest`.
struct AutoRefreshTest;

impl AutoRefreshTestCase for AutoRefreshTest {
    const CLASS: &'static str = "Zenstruck\\Foundry\\Tests\\Integration\\Mongo\\AutoRefreshTest";

    const DBMS: &'static str = "mongo";

    fn factory() -> Arc<dyn FactoryDefinition> {
        Arc::new(GenericDocumentFactory)
    }

    fn factory_with_only_private_properties() -> Factory {
        ok(persistent_factory(
            DOCUMENT_WITH_ONLY_PRIVATE_PROPERTIES,
            Attributes::default(),
        ))
    }

    fn object_with_readonly_factory() -> Factory {
        ok(persistent_factory(
            DOCUMENT_WITH_READONLY,
            Attributes::default(),
        ))
    }

    fn update_object(id: &Value) {
        ok(
            ok(document_manager().get_document_collection(GENERIC_DOCUMENT)).update_one(
                &Value::Array(php_array!["_id" => id.clone()]),
                &Value::Array(php_array!["$set" => php_array!["prop1" => "foo"]]),
                &PhpArray::new(),
            ),
        );
    }

    fn clear() {
        ok(document_manager().clear());
    }

    fn flush() {
        ok(document_manager().flush());
    }

    fn contains(object: &Object) -> bool {
        document_manager().contains(object)
    }
}

#[rstest]
#[case::through_doctrine_then_clear(false, true)]
#[case::through_doctrine(false, false)]
#[case::in_the_database_then_clear(true, true)]
#[case::in_the_database(true, false)]
fn deleting_an_object_does_not_create_a_refresh_error(
    #[case] delete_directly_in_db: bool,
    #[case] clear_om: bool,
) {
    case::deleting_an_object_does_not_create_a_refresh_error::<AutoRefreshTest>(
        delete_directly_in_db,
        clear_om,
    );
}

#[rstest]
#[case::first(RepositoryMethod::First)]
#[case::last(RepositoryMethod::Last)]
#[case::find(RepositoryMethod::Find)]
#[case::find_one_by(RepositoryMethod::FindOneBy)]
#[case::find_by(RepositoryMethod::FindBy)]
#[case::find_all(RepositoryMethod::FindAll)]
fn it_can_refresh_objects_fetched_from_repository_decorator(#[case] method: RepositoryMethod) {
    case::it_can_refresh_objects_fetched_from_repository_decorator::<AutoRefreshTest>(method);
}

#[test]
fn it_can_refresh_after_services_reset() {
    case::it_can_refresh_after_services_reset::<AutoRefreshTest>();
}

#[test]
fn it_can_refresh_after_kernel_shutdown() {
    case::it_can_refresh_after_kernel_shutdown::<AutoRefreshTest>();
}

#[test]
fn it_can_refresh_many_objects() {
    case::it_can_refresh_many_objects::<AutoRefreshTest>();
}

#[test]
fn it_can_refresh_after_update_with_browser() {
    case::it_can_refresh_after_update_with_browser::<AutoRefreshTest>();
}

#[test]
fn it_can_refresh_twice_using_http_client() {
    case::it_can_refresh_twice_using_http_client::<AutoRefreshTest>();
}

#[test]
fn tracker_is_empty_after_test() {
    case::tracker_is_empty_after_test::<AutoRefreshTest>();
}

#[test]
fn it_can_refresh_the_objects_after_kernel_shutdown() {
    case::it_can_refresh_the_objects_after_kernel_shutdown::<AutoRefreshTest>();
}

#[test]
fn it_can_refresh_readonly_object() {
    case::it_can_refresh_readonly_object::<AutoRefreshTest>();
}

#[test]
fn deleting_an_object_declaring_only_private_properties_does_not_create_a_refresh_error() {
    case::deleting_an_object_declaring_only_private_properties_does_not_create_a_refresh_error::<
        AutoRefreshTest,
    >();
}

#[test]
fn it_can_refresh_the_same_object_multiple_times() {
    case::it_can_refresh_the_same_object_multiple_times::<AutoRefreshTest>();
}

#[test]
fn it_refreshes_a_detached_object_when_tracked_again() {
    case::it_refreshes_a_detached_object_when_tracked_again::<AutoRefreshTest>();
}

#[test]
fn it_can_refresh_after_command_terminated() {
    case::it_can_refresh_after_command_terminated::<AutoRefreshTest>();
}

#[test]
fn it_can_refresh_all_objects() {
    case::it_can_refresh_all_objects::<AutoRefreshTest>();
}

#[test]
fn it_can_refresh_all_objects_in_flush_after() {
    case::it_can_refresh_all_objects_in_flush_after::<AutoRefreshTest>();
}

#[test]
fn it_can_refresh_object_fetched_using_find_and_an_id() {
    case::it_can_refresh_object_fetched_using_find_and_an_id::<AutoRefreshTest>();
}

#[test]
fn it_can_refresh_lazy_object() {
    case::it_can_refresh_lazy_object::<AutoRefreshTest>();
}

#[test]
fn it_can_disable_autorefresh() {
    case::it_can_disable_autorefresh::<AutoRefreshTest>();
}

#[test]
fn it_can_enable_autorefresh_when_disabled_globally() {
    case::it_can_enable_autorefresh_when_disabled_globally::<AutoRefreshTest>();
}

#[test]
fn repository_method_returns_up_to_date_objects() {
    case::repository_method_returns_up_to_date_objects::<AutoRefreshTest>();
}

#[test]
fn can_flush_when_persisted_objects_are_ghost_objects() {
    case::can_flush_when_persisted_objects_are_ghost_objects::<AutoRefreshTest>();
}

#[test]
fn saving_another_object_does_not_alter_ghost_objects() {
    case::saving_another_object_does_not_alter_ghost_objects::<AutoRefreshTest>();
}

#[test]
fn saving_another_object_does_not_alter_ghost_objects_after_refresh_all() {
    case::saving_another_object_does_not_alter_ghost_objects_after_refresh_all::<AutoRefreshTest>();
}

#[test]
fn repository_method_returns_up_to_date_objects_with_readonly_props() {
    case::repository_method_returns_up_to_date_objects_with_readonly_props::<AutoRefreshTest>();
}

#[test]
fn can_shutdown_kernel_and_still_access_the_object() {
    case::can_shutdown_kernel_and_still_access_the_object::<AutoRefreshTest>();
}

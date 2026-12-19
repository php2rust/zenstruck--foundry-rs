//! Upstream: zenstruck/foundry tests/Integration/Mongo/AutoRefreshTest.php

#![expect(
    clippy::disallowed_types,
    reason = "factory definitions and managers are shared (Arc)"
)]

use std::sync::Arc;

use foundry::factory::{Attributes, Factory, FactoryDefinition};
use foundry::persistence::functions::persistent_factory;
use php_value::{PhpArray, Value, php_array};
use php2rust_doctrine_persistence::object_manager::ObjectManager;
use rstest::rstest;

use super::document_manager;
use crate::fixture::documents::{
    DOCUMENT_WITH_ONLY_PRIVATE_PROPERTIES, DOCUMENT_WITH_READONLY, GENERIC_DOCUMENT,
    GenericDocumentFactory,
};
use crate::integration::persistence::auto_refresh_test_case::{
    self as case, AutoRefreshTestCase, ENVIRONMENT, RepositoryMethod,
};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, TestClass, Traits};
use crate::kernel::set_env;
use crate::requires_mongo;

/// `AutoRefreshTest`.
struct AutoRefreshTest;

impl AutoRefreshTestCase for AutoRefreshTest {
    const DBMS: &'static str = "mongo";

    fn test_class() -> TestClass {
        let class = TestClass {
            environment: Some(ENVIRONMENT),
            ..TestClass::with_mongo(
                "Zenstruck\\Foundry\\Tests\\Integration\\Mongo\\AutoRefreshTest",
                Traits::FactoriesAndResetDatabase,
            )
        };
        set_env(&class.globals, "USE_PHP_84_LAZY_OBJECTS", "1");
        class
    }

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

    fn update_object(test: &KernelTest, object_id: &Value) {
        let filter = Value::Array(php_array!["_id" => object_id.clone()]);
        let update = Value::Array(php_array!["$set" => php_array!["prop1" => "foo"]]);
        let collection = ok(document_manager(test).get_document_collection(GENERIC_DOCUMENT));
        ok(collection.update_one(&filter, &update, &PhpArray::new()));
    }

    fn object_manager(test: &KernelTest) -> Arc<dyn ObjectManager> {
        document_manager(test)
    }
}

#[test]
fn it_can_refresh_after_services_reset() {
    requires_mongo!();
    case::it_can_refresh_after_services_reset::<AutoRefreshTest>();
}

#[test]
fn it_can_refresh_after_kernel_shutdown() {
    requires_mongo!();
    case::it_can_refresh_after_kernel_shutdown::<AutoRefreshTest>();
}

#[test]
fn it_can_refresh_many_objects() {
    requires_mongo!();
    case::it_can_refresh_many_objects::<AutoRefreshTest>();
}

#[test]
fn it_can_refresh_after_update_with_browser() {
    requires_mongo!();
    case::it_can_refresh_after_update_with_browser::<AutoRefreshTest>();
}

#[test]
fn it_can_refresh_twice_using_http_client() {
    requires_mongo!();
    case::it_can_refresh_twice_using_http_client::<AutoRefreshTest>();
}

#[test]
fn tracker_is_empty_after_test() {
    requires_mongo!();
    case::tracker_is_empty_after_test::<AutoRefreshTest>();
}

#[test]
fn it_can_refresh_the_objects_after_kernel_shutdown() {
    requires_mongo!();
    case::it_can_refresh_the_objects_after_kernel_shutdown::<AutoRefreshTest>();
}

#[test]
fn it_can_refresh_readonly_object() {
    requires_mongo!();
    case::it_can_refresh_readonly_object::<AutoRefreshTest>();
}

#[rstest]
#[case::removed_and_cleared(false, true)]
#[case::removed(false, false)]
#[case::deleted_in_db_and_cleared(true, true)]
#[case::deleted_in_db(true, false)]
fn deleting_an_object_does_not_create_a_refresh_error(
    #[case] delete_directly_in_db: bool,
    #[case] clear_om: bool,
) {
    requires_mongo!();
    case::deleting_an_object_does_not_create_a_refresh_error::<AutoRefreshTest>(
        delete_directly_in_db,
        clear_om,
    );
}

#[test]
fn deleting_an_object_declaring_only_private_properties_does_not_create_a_refresh_error() {
    requires_mongo!();
    case::deleting_an_object_declaring_only_private_properties_does_not_create_a_refresh_error::<AutoRefreshTest>();
}

#[test]
fn it_can_refresh_the_same_object_multiple_times() {
    requires_mongo!();
    case::it_can_refresh_the_same_object_multiple_times::<AutoRefreshTest>();
}

#[test]
fn it_refreshes_a_detached_object_when_tracked_again() {
    requires_mongo!();
    case::it_refreshes_a_detached_object_when_tracked_again::<AutoRefreshTest>();
}

#[test]
fn it_can_refresh_after_command_terminated() {
    requires_mongo!();
    case::it_can_refresh_after_command_terminated::<AutoRefreshTest>();
}

#[test]
fn it_can_refresh_all_objects() {
    requires_mongo!();
    case::it_can_refresh_all_objects::<AutoRefreshTest>();
}

#[test]
fn it_can_refresh_all_objects_in_flush_after() {
    requires_mongo!();
    case::it_can_refresh_all_objects_in_flush_after::<AutoRefreshTest>();
}

#[rstest]
#[case::first(case::first)]
#[case::last(case::last)]
#[case::find(case::find)]
#[case::find_one_by(case::find_one_by)]
#[case::find_by(case::find_by)]
#[case::find_all(case::find_all)]
fn it_can_refresh_objects_fetched_from_repository_decorator(#[case] method: RepositoryMethod) {
    requires_mongo!();
    case::it_can_refresh_objects_fetched_from_repository_decorator::<AutoRefreshTest>(method);
}

#[test]
fn it_can_refresh_object_fetched_using_find_and_an_id() {
    requires_mongo!();
    case::it_can_refresh_object_fetched_using_find_and_an_id::<AutoRefreshTest>();
}

#[test]
fn it_can_refresh_lazy_object() {
    requires_mongo!();
    case::it_can_refresh_lazy_object::<AutoRefreshTest>();
}

#[test]
fn it_can_disable_autorefresh() {
    requires_mongo!();
    case::it_can_disable_autorefresh::<AutoRefreshTest>();
}

#[test]
fn it_can_enable_autorefresh_when_disabled_globally() {
    requires_mongo!();
    case::it_can_enable_autorefresh_when_disabled_globally::<AutoRefreshTest>();
}

#[test]
fn repository_method_returns_up_to_date_objects() {
    requires_mongo!();
    case::repository_method_returns_up_to_date_objects::<AutoRefreshTest>();
}

#[test]
fn can_flush_when_persisted_objects_are_ghost_objects() {
    requires_mongo!();
    case::can_flush_when_persisted_objects_are_ghost_objects::<AutoRefreshTest>();
}

#[test]
fn saving_another_object_does_not_alter_ghost_objects() {
    requires_mongo!();
    case::saving_another_object_does_not_alter_ghost_objects::<AutoRefreshTest>();
}

#[test]
fn saving_another_object_does_not_alter_ghost_objects_after_refresh_all() {
    requires_mongo!();
    case::saving_another_object_does_not_alter_ghost_objects_after_refresh_all::<AutoRefreshTest>();
}

#[test]
fn repository_method_returns_up_to_date_objects_with_readonly_props() {
    requires_mongo!();
    case::repository_method_returns_up_to_date_objects_with_readonly_props::<AutoRefreshTest>();
}

#[test]
fn can_shutdown_kernel_and_still_access_the_object() {
    requires_mongo!();
    case::can_shutdown_kernel_and_still_access_the_object::<AutoRefreshTest>();
}

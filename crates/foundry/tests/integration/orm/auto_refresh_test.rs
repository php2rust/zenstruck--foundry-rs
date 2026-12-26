//! Upstream: zenstruck/foundry tests/Integration/ORM/AutoRefreshTest.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by its factories (Arc)"
)]

use std::collections::BTreeMap;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Value, php_array};
use php2rs_doctrine_orm::exception::from_dbal;
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_zenstruck_foundry::factory::{Attributes, Factory, FactoryDefinition};
use php2rs_zenstruck_foundry::persistence::functions::{delete, refresh_all};
use php2rs_zenstruck_foundry::persistence::persisted_objects_tracker::PersistedObjectsTracker;
use rstest::rstest;
use symfony_browser_kit::abstract_browser::RequestOptions;
use symfony_framework_bundle::kernel_browser::KernelBrowserMethods as _;
use symfony_framework_bundle::test::web_test_assertions::assert_response_is_successful;

use super::edge_case::{
    assert_collection_count, assert_count, assert_same, create, entity_manager, factory,
};
use crate::fixture::classes::ENTITY_WITH_ONLY_PRIVATE_PROPERTIES;
use crate::fixture::edge_cases::edge_case;
use crate::fixture::factories::{
    AddressFactory, CategoryFactory, ContactFactory, GenericEntityFactory,
};
use crate::fixture::{
    call, create_one, entity as entity_object, new, new_with, object, objects, prop, s, text,
};
use crate::integration::persistence::auto_refresh_test_case::{
    self as case, AutoRefreshTestCase, RepositoryMethod, assert_not_persisted, assert_persisted,
    is_ghost, tracker,
};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::KernelTest;

/// `AutoRefreshTest` (`use ChangesEntityRelationshipCascadePersist;`, which
/// gives no data sets in the recorded environment).
struct AutoRefreshTest;

/// `$this->objectManager()->getConnection()->executeQuery($sql, [$id])`.
fn execute(sql: &str, id: Value) {
    let em = entity_manager();
    ok(run_now(async {
        em.get_connection()
            .execute_statement(sql, &PhpArray::list([id]), &BTreeMap::new())
            .await
            .map_err(|e| from_dbal(&e))
    }));
}

impl AutoRefreshTestCase for AutoRefreshTest {
    const CLASS: &'static str = "Zenstruck\\Foundry\\Tests\\Integration\\ORM\\AutoRefreshTest";

    const DBMS: &'static str = "orm";

    fn factory() -> Arc<dyn FactoryDefinition> {
        Arc::new(GenericEntityFactory)
    }

    fn factory_with_only_private_properties() -> Factory {
        factory(ENTITY_WITH_ONLY_PRIVATE_PROPERTIES)
    }

    fn object_with_readonly_factory() -> Factory {
        factory(edge_case!("EntityWithReadonly\\EntityWithReadonly"))
    }

    fn update_object(id: &Value) {
        execute(
            "UPDATE generic_entity SET prop1 = 'foo' WHERE id = ?",
            id.clone(),
        );
    }

    fn clear() {
        ok(entity_manager().clear());
    }

    fn flush() {
        ok(run_now(entity_manager().flush()));
    }

    fn contains(object: &Object) -> bool {
        ok(entity_manager().contains(object))
    }
}

/// The running test.
fn test() -> KernelTest {
    case::test::<AutoRefreshTest>()
}

/// The object `$object->$getter()` returns.
fn get(from: &Object, getter: &str) -> Object {
    object(&call(from, getter, &[]))
}

#[test]
fn tracker_keeps_reference_only_for_objects_in_current_scope() {
    let test = test();
    let generic_entity = {
        let created = ok(ok(new::<GenericEntityFactory>().many(2)).create(Attributes::default()));
        objects(&created).swap_remove(0)
    };
    ok(ok(new::<ContactFactory>().many(2)).create(Attributes::default()));

    // 8 = 2 GenericEntity + 2 Contact + 2 Address + 2 Category
    assert_eq!(8, PersistedObjectsTracker::count_objects());

    test.ensure_kernel_shutdown();

    // kernel shutdown cleared the EM: the generic entity still referenced in
    // current scope is kept, and the 6 objects that hold each other, which
    // PHP's cycle collector frees and Rust does not
    assert_eq!(1 + 6, PersistedObjectsTracker::count_objects());

    // refreshing again won't clear the tracked object because a reference still exists in current scope
    ok(tracker().refresh());
    assert_eq!(1 + 6, PersistedObjectsTracker::count_objects());

    drop(generic_entity);

    // unsetting the generic entity will remove it from the tracker as well
    assert_eq!(6, PersistedObjectsTracker::count_objects());
}

#[test]
fn it_can_refresh_objects_with_relationships() {
    let _test = test();
    refresh_objects_with_relationships();
}

fn refresh_objects_with_relationships() {
    let contact = create_one::<ContactFactory>(php_array![
        "address" => new_with::<AddressFactory>(php_array!["city" => "city"]).value(),
        "category" => new_with::<CategoryFactory>(php_array!["name" => "name"]).value(),
        "name" => "name",
    ]);

    let address = get(&contact, "getAddress");
    let category = get(&contact, "getCategory");

    ok(refresh_all());

    assert!(is_ghost(&contact));
    assert!(is_ghost(&address));
    assert!(is_ghost(&category));

    assert_same(&address, &call(&contact, "getAddress", &[]));
    assert_same(&category, &call(&contact, "getCategory", &[]));

    assert_eq!(s("name"), call(&category, "getName", &[]));
    assert_eq!(s("city"), call(&address, "getCity", &[]));
}

#[test]
fn assert_test_starts_with_a_non_booted_kernel() {
    // the test it depends on
    drop({
        let test = test();
        refresh_objects_with_relationships();
        test
    });

    assert_eq!(0, PersistedObjectsTracker::count_objects());
    let test = test();
    assert!(!test.case.booted());

    // ensure we can get a client without the error:
    // Booting the kernel before calling "WebTestCase::createClient()" is not supported
    test.create_client();
}

#[test]
fn it_can_refresh_with_doctrine_proxies() {
    let test = test();
    let contact = create_one::<ContactFactory>(PhpArray::new());

    let address = get(&contact, "getAddress");
    let category = get(&contact, "getCategory");

    execute(
        "UPDATE address SET city = 'foo' WHERE id = ?",
        prop(&address, "id"),
    );
    execute(
        "UPDATE category SET name = 'foo' WHERE id = ?",
        prop(&category, "id"),
    );

    test.ensure_kernel_shutdown();

    assert!(is_ghost(&contact));
    assert!(is_ghost(&address));
    assert!(is_ghost(&category));

    let new_address = get(&contact, "getAddress");
    let new_category = get(&contact, "getCategory");
    assert!(!Value::Object(address.clone()).identical(&Value::Object(new_address.clone())));
    assert!(!Value::Object(category.clone()).identical(&Value::Object(new_category.clone())));

    assert_eq!(
        call(&address, "getCity", &[]),
        call(&new_address, "getCity", &[])
    );
    assert_eq!(
        call(&category, "getName", &[]),
        call(&new_category, "getName", &[])
    );

    assert_eq!(s("foo"), call(&address, "getCity", &[]));
    assert_eq!(s("foo"), call(&category, "getName", &[]));
}

#[test]
fn it_can_refresh_entity_which_removes_its_id_in_clone() {
    let test = test();
    let entity = create(
        &factory(edge_case!("EntityWithCloneMethod")),
        PhpArray::new(),
    );
    let id = prop(&entity, "id");

    execute(
        "UPDATE entity_with_clone_method SET prop = 'foo' WHERE id = ?",
        id.clone(),
    );

    test.ensure_kernel_shutdown();

    assert!(is_ghost(&entity));

    assert_eq!(s("foo"), prop(&entity, "prop"));
    assert_eq!(id, prop(&entity, "id"));
}

#[test]
fn it_keeps_unmapped_property_value_after_refresh() {
    let test = test();
    let entity = create(
        &factory(edge_case!("EntityWithUnmappedProperty")),
        PhpArray::new(),
    );
    entity_object(&entity).set("unmapped", s("changed"));

    execute(
        "UPDATE entity_with_unmapped_property SET prop = 'foo' WHERE id = ?",
        prop(&entity, "id"),
    );

    test.ensure_kernel_shutdown();

    assert!(is_ghost(&entity));

    assert_eq!(s("foo"), prop(&entity, "prop"));
    assert_eq!(s("changed"), prop(&entity, "unmapped"));
}

#[test]
fn it_can_refresh_readonly_relationship_after_clear() {
    let _test = test();
    let entity = create(
        &factory(edge_case!(
            "EntityWithReadonly\\EntityWithReadonlyRelationship"
        )),
        php_array!["relation" => new::<GenericEntityFactory>().value()],
    );

    AutoRefreshTest::clear();
    ok(refresh_all());

    assert!(is_ghost(&entity));
    assert!(AutoRefreshTest::contains(&object(&prop(
        &entity, "relation"
    ))));
}

#[test]
fn it_can_refresh_one_to_many() {
    let test = test();
    let client = test.create_client();
    client.with_mut(|browser| browser.catch_exceptions(false));

    let category = create_one::<CategoryFactory>(PhpArray::new());
    assert_collection_count(0, &call(&category, "getContacts", &[]));
    let id = text(&prop(&category, "id"));

    assert!(!is_ghost(&category));

    assert_count(&new::<ContactFactory>(), 0);
    client.with_mut(|browser| {
        browser
            .xml_http_request(
                "POST",
                &format!("/orm/contacts?category_id={id}"),
                RequestOptions::default(),
            )
            .expect("xmlHttpRequest()");
    });
    assert_response_is_successful("", None).expect("a successful response");
    assert_count(&new::<ContactFactory>(), 1);

    assert!(is_ghost(&category));
    assert_collection_count(1, &call(&category, "getContacts", &[]));
}

#[test]
fn it_can_refresh_entity_with_derived_identity() {
    let test = test();
    let owning_side_factory = factory(edge_case!("DerivedIdentity\\OwningSide"));
    let inverse_side_factory = factory(edge_case!("DerivedIdentity\\InverseSide"));

    let inverse_side = create(
        &inverse_side_factory,
        php_array!["owningSide" => owning_side_factory.value()],
    );

    assert_count(&owning_side_factory, 1);
    assert_count(&inverse_side_factory, 1);

    test.ensure_kernel_shutdown();
    assert!(is_ghost(&inverse_side));

    assert_eq!(s("created"), call(&inverse_side, "getStatus", &[]));
}

#[test]
fn it_can_delete_uninitialized_entity_with_cascade_persist() {
    let _test = test();
    let entity = create(
        &factory(edge_case!("ManyToOneWithCascade\\OwningSide")),
        PhpArray::new(),
    );

    assert_persisted(&entity);

    ok(refresh_all());

    ok(delete(&entity));

    assert_not_persisted(&entity);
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

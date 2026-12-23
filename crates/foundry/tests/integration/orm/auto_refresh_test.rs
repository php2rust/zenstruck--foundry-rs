//! `#[UsingRelationships]` changes nothing here: phpunit.xml.dist does not
//! register the extension whose parser turns it into data sets.
//!
//! Upstream: zenstruck/foundry tests/Integration/ORM/AutoRefreshTest.php

#![expect(
    clippy::disallowed_types,
    reason = "factory definitions and managers are shared (Arc)"
)]

use std::sync::Arc;

use foundry::factory::{Attributes, Factory, FactoryDefinition};
use foundry::persistence::functions::{
    assert_not_persisted, assert_persisted, delete, persistent_factory, refresh_all,
};
use foundry::persistence::persisted_objects_tracker::PersistedObjectsTracker;
use php_value::{Object, PhpArray, Value, php_array};
use php2rust_doctrine_dbal::ParameterTypes;
use php2rust_doctrine_orm::exception::from_dbal;
use php2rust_doctrine_orm::run_now::run_now;
use php2rust_doctrine_persistence::ObjectManager;
use rstest::rstest;

use super::edge_case::{assert_collection_count, assert_count, assert_same, create, factory};
use crate::fixture::classes::ENTITY_WITH_ONLY_PRIVATE_PROPERTIES;
use crate::fixture::edge_cases::{
    ENTITY_WITH_CLONE_METHOD, ENTITY_WITH_READONLY, ENTITY_WITH_READONLY_RELATIONSHIP,
    ENTITY_WITH_UNMAPPED_PROPERTY, edge_case,
};
use crate::fixture::factories::{
    AddressFactory, CategoryFactory, ContactFactory, GenericEntityFactory,
};
use crate::fixture::{
    call, create_one, new, new_with, object as to_object, objects, prop, s, set_prop, text,
};
use crate::integration::persistence::auto_refresh_test_case::{
    self as case, AutoRefreshTestCase, ENVIRONMENT, RepositoryMethod, assert_lazy, assert_not_lazy,
};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::browser::{
    assert_response_is_successful, do_not_catch_exceptions, xml_http_request,
};
use crate::kernel::foundry_test::{KernelTest, TestClass, Traits};
use crate::kernel::{app, set_env};

/// `AutoRefreshTest`.
struct AutoRefreshTest;

impl AutoRefreshTestCase for AutoRefreshTest {
    const DBMS: &'static str = "orm";

    fn test_class() -> TestClass {
        let class = TestClass {
            environment: Some(ENVIRONMENT),
            ..TestClass::new(
                "Zenstruck\\Foundry\\Tests\\Integration\\ORM\\AutoRefreshTest",
                Traits::FactoriesAndResetDatabase,
            )
        };
        set_env(&class.globals, "USE_PHP_84_LAZY_OBJECTS", "1");
        class
    }

    fn factory() -> Arc<dyn FactoryDefinition> {
        Arc::new(GenericEntityFactory)
    }

    fn factory_with_only_private_properties() -> Factory {
        ok(persistent_factory(
            ENTITY_WITH_ONLY_PRIVATE_PROPERTIES,
            Attributes::default(),
        ))
    }

    fn object_with_readonly_factory() -> Factory {
        ok(persistent_factory(
            ENTITY_WITH_READONLY,
            Attributes::default(),
        ))
    }

    fn update_object(test: &KernelTest, object_id: &Value) {
        update(
            test,
            "UPDATE generic_entity SET prop1 = 'foo' WHERE id = ?",
            object_id,
        );
    }

    fn object_manager(test: &KernelTest) -> Arc<dyn ObjectManager> {
        ok(app::orm_object_manager(&test.get(app::ENTITY_MANAGER)))
    }
}

/// The running test.
fn test() -> KernelTest {
    KernelTest::start(&AutoRefreshTest::test_class())
}

/// `$this->objectManager()->getConnection()->executeQuery($sql, [$id])`.
fn update(test: &KernelTest, sql: &str, id: &Value) {
    let entity_manager = ok(app::entity_manager(&test.get(app::ENTITY_MANAGER)));
    let parameters = PhpArray::list([id.clone()]);
    ok(run_now(async {
        entity_manager
            .get_connection()
            .execute_query(sql, &parameters, &ParameterTypes::new())
            .await
            .map(drop)
            .map_err(|e| from_dbal(&e))
    }));
}

/// `$factory::new()->many(2)->create()`.
fn create_two<D: FactoryDefinition + Default>() -> Vec<Object> {
    let factories = ok(new::<D>().many(2));
    objects(&ok(factories.create(Attributes::default())))
}

/// `$object->$getter()`, an object.
fn get(object: &Object, getter: &str) -> Object {
    to_object(&call(object, getter, &[]))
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

#[rstest]
#[case::removed_and_cleared(false, true)]
#[case::removed(false, false)]
#[case::deleted_in_db_and_cleared(true, true)]
#[case::deleted_in_db(true, false)]
fn deleting_an_object_does_not_create_a_refresh_error(
    #[case] delete_directly_in_db: bool,
    #[case] clear_om: bool,
) {
    case::deleting_an_object_does_not_create_a_refresh_error::<AutoRefreshTest>(
        delete_directly_in_db,
        clear_om,
    );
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

#[rstest]
#[case::first(case::first)]
#[case::last(case::last)]
#[case::find(case::find)]
#[case::find_one_by(case::find_one_by)]
#[case::find_by(case::find_by)]
#[case::find_all(case::find_all)]
fn it_can_refresh_objects_fetched_from_repository_decorator(#[case] method: RepositoryMethod) {
    case::it_can_refresh_objects_fetched_from_repository_decorator::<AutoRefreshTest>(method);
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

/// Pending: upstream frees the contacts, addresses and categories with
/// `gc_collect_cycles()` after the kernel's shutdown (they reference each
/// other, and each lazy ghost keeps a snapshot of its state); there is no
/// cycle collector here, and 7 objects stay tracked instead of 1.
#[test]
#[ignore = "needs gc_collect_cycles() (compatibility-tools has no cycle collector)"]
fn tracker_keeps_reference_only_for_objects_in_current_scope() {
    let test = test();
    let generic_entity = create_two::<GenericEntityFactory>().swap_remove(0);
    drop(create_two::<ContactFactory>());

    // 8 = 2 GenericEntity + 2 Contact + 2 Address + 2 Category
    assert_eq!(8, PersistedObjectsTracker::count_objects());

    test.ensure_kernel_shutdown();

    // symfony/http-kernel >= 6.4.48/7.4.21 already collects cycles on shutdown
    // \gc_collect_cycles(): no counterpart

    // kernel shutdown cleared the EM: only the generic entity still referenced in current scope is kept
    assert_eq!(1, PersistedObjectsTracker::count_objects());

    // refreshing again won't clear the tracked object because a reference still exists in current scope
    ok(PersistedObjectsTracker::refresh());
    assert_eq!(1, PersistedObjectsTracker::count_objects());

    drop(generic_entity);

    // unsetting the generic entity will remove it from the tracker as well
    assert_eq!(0, PersistedObjectsTracker::count_objects());
    drop(test);
}

#[test]
fn it_can_refresh_objects_with_relationships() {
    let _test = test();
    let contact = create_one::<ContactFactory>(php_array![
        "address" => new_with::<AddressFactory>(php_array!["city" => "city"]).value(),
        "category" => new_with::<CategoryFactory>(php_array!["name" => "name"]).value(),
        "name" => "name",
    ]);

    let address = get(&contact, "getAddress");
    let category = get(&contact, "getCategory");

    ok(refresh_all());

    assert_lazy(&contact);
    assert_lazy(&address);
    assert_lazy(&category);

    assert_same(&address, &call(&contact, "getAddress", &[]));
    assert_same(&category, &call(&contact, "getCategory", &[]));

    assert_eq!(
        s("name"),
        call(&get(&contact, "getCategory"), "getName", &[])
    );
    assert_eq!(
        s("city"),
        call(&get(&contact, "getAddress"), "getCity", &[])
    );
}

/// The previous test creates entities with circular dependencies, so the
/// `PersistedObjectsTracker` still has references to them.
#[test]
fn assert_test_starts_with_a_non_booted_kernel() {
    // #[Depends('it_can_refresh_objects_with_relationships')]
    it_can_refresh_objects_with_relationships();

    let test = test();
    assert_eq!(0, PersistedObjectsTracker::count_objects());

    assert!(!test.case.booted());

    // ensure we can get a client without the error:
    // Booting the kernel before calling "WebTestCase::createClient()" is not supported
    test.create_client();
}

#[test]
fn it_can_refresh_with_doctrine_proxies() {
    let test = test();
    let contact = create_one::<ContactFactory>(Attributes::default());

    let address = get(&contact, "getAddress");
    let category = get(&contact, "getCategory");

    update(
        &test,
        "UPDATE address SET city = 'foo' WHERE id = ?",
        &prop(&address, "id"),
    );
    update(
        &test,
        "UPDATE category SET name = 'foo' WHERE id = ?",
        &prop(&category, "id"),
    );

    test.ensure_kernel_shutdown();

    assert_lazy(&contact);
    assert_lazy(&address);
    assert_lazy(&category);

    let contact_address = call(&contact, "getAddress", &[]);
    let contact_category = call(&contact, "getCategory", &[]);
    assert!(!contact_address.identical(&Value::Object(address.clone())));
    assert!(!contact_category.identical(&Value::Object(category.clone())));

    let city = call(&address, "getCity", &[]);
    let name = call(&category, "getName", &[]);
    assert_eq!(city, call(&to_object(&contact_address), "getCity", &[]));
    assert_eq!(name, call(&to_object(&contact_category), "getName", &[]));

    assert_eq!(s("foo"), city);
    assert_eq!(s("foo"), name);
    drop(test);
}

#[test]
fn it_can_refresh_entity_which_removes_its_id_in_clone() {
    let test = test();
    let entity = create(&factory(ENTITY_WITH_CLONE_METHOD), PhpArray::new());
    let entity_id = prop(&entity, "id");

    update(
        &test,
        "UPDATE entity_with_clone_method SET prop = 'foo' WHERE id = ?",
        &entity_id,
    );

    test.ensure_kernel_shutdown();

    assert_lazy(&entity);

    assert_eq!(s("foo"), prop(&entity, "prop"));
    assert_eq!(entity_id, prop(&entity, "id"));
    drop(test);
}

#[test]
fn it_keeps_unmapped_property_value_after_refresh() {
    let test = test();
    let entity = create(&factory(ENTITY_WITH_UNMAPPED_PROPERTY), PhpArray::new());
    set_prop(&entity, "unmapped", s("changed"));

    update(
        &test,
        "UPDATE entity_with_unmapped_property SET prop = 'foo' WHERE id = ?",
        &prop(&entity, "id"),
    );

    test.ensure_kernel_shutdown();

    assert_lazy(&entity);

    assert_eq!(s("foo"), prop(&entity, "prop"));
    assert_eq!(s("changed"), prop(&entity, "unmapped"));
    drop(test);
}

#[test]
fn it_can_refresh_readonly_relationship_after_clear() {
    let test = test();
    let entity = create(
        &factory(ENTITY_WITH_READONLY_RELATIONSHIP),
        php_array!["relation" => new::<GenericEntityFactory>().value()],
    );

    let object_manager = AutoRefreshTest::object_manager(&test);
    ok(object_manager.clear());
    ok(refresh_all());

    assert_lazy(&entity);
    assert!(object_manager.contains(&to_object(&prop(&entity, "relation"))));
    drop(test);
}

#[test]
fn it_can_refresh_one_to_many() {
    let test = test();
    let client = test.create_client();
    do_not_catch_exceptions(&client);

    let category = create_one::<CategoryFactory>(Attributes::default());
    assert_collection_count(0, &call(&category, "getContacts", &[]));
    let id = text(&prop(&category, "id"));

    assert_not_lazy(&category);

    let contact_factory = new::<ContactFactory>();
    assert_count(&contact_factory, 0);
    xml_http_request(&client, "POST", &format!("/orm/contacts?category_id={id}"));
    assert_response_is_successful();
    assert_count(&contact_factory, 1);

    assert_lazy(&category);
    assert_collection_count(1, &call(&category, "getContacts", &[]));
    drop(test);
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
    assert_lazy(&inverse_side);

    call(&inverse_side, "getStatus", &[]);
    drop(test);
}

#[test]
fn it_can_delete_uninitialized_entity_with_cascade_persist() {
    let _test = test();
    let entity = create(
        &factory(edge_case!("ManyToOneWithCascade\\OwningSide")),
        PhpArray::new(),
    );

    ok(assert_persisted(&entity, None));

    ok(refresh_all());

    ok(delete(&entity));

    ok(assert_not_persisted(&entity, None));
}

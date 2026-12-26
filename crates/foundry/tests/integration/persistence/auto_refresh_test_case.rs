//! `AutoRefreshTestCase`: the auto-refresh of the objects of a factory of
//! `GenericModel` objects, which each subclass runs on its persistence
//! layer ([`AutoRefreshTestCase`]).
//!
//! Upstream: zenstruck/foundry tests/Integration/Persistence/AutoRefreshTestCase.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by its factories (Arc)"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::datetime::{DateTimeImmutable, date_default_timezone_get};
use php2rs_compatibility_tools::value::value::same_object;
use php2rs_compatibility_tools::value::{Object, PhpArray, Value, php_array};
use php2rs_doctrine_mongodb_odm::object::DocumentObject;
use php2rs_zenstruck_foundry::configuration::Configuration;
use php2rs_zenstruck_foundry::factory::{Attributes, Factory, FactoryDefinition};
use php2rs_zenstruck_foundry::functions::{factory as object_factory, object as create_object};
use php2rs_zenstruck_foundry::persistence::functions::{
    delete, flush_after, refresh, refresh_all, repository,
};
use php2rs_zenstruck_foundry::persistence::persisted_objects_tracker::PersistedObjectsTracker;
use symfony_browser_kit::abstract_browser::RequestOptions;
use symfony_console::application::Application as BaseApplication;
use symfony_console::exception::ConsoleError;
use symfony_console::tester::command_tester::{CommandTester, ExecuteOptions};
use symfony_framework_bundle::console::application::Application;
use symfony_framework_bundle::test::SharedClient;
use symfony_framework_bundle::test::web_test_assertions::assert_response_is_successful;

use super::generic_factory_test_case::ok;
use crate::fixture::classes::EMBEDDABLE;
use crate::fixture::{call, entity, objects, prop, text};
use crate::kernel::foundry_test::{KernelTest, TestClass, Traits, thrown};
use crate::kernel::{USE_PHP_84_LAZY_OBJECTS, lock_globals};

/// The environment `createKernel()` boots the kernel in.
const ENVIRONMENT: &str = "enable_auto_refresh_with_lazy_objects";

/// What a subclass of `AutoRefreshTestCase` gives.
pub trait AutoRefreshTestCase {
    /// The test class (`static::class`).
    const CLASS: &'static str;

    /// `dbms()`.
    const DBMS: &'static str;

    /// `factory()`.
    fn factory() -> Arc<dyn FactoryDefinition>;

    /// `factoryWithOnlyPrivateProperties()`.
    fn factory_with_only_private_properties() -> Factory;

    /// `objectWithReadonlyFactory()`.
    fn object_with_readonly_factory() -> Factory;

    /// `updateObject($objectId)`.
    fn update_object(id: &Value);

    /// `$this->objectManager()->clear()`.
    fn clear();

    /// `$this->objectManager()->flush()`.
    fn flush();

    /// `$this->objectManager()->contains($object)`.
    fn contains(object: &Object) -> bool;
}

/// The running test (`use Factories, ResetDatabase;`,
/// `#[RequiresEnvironmentVariable('USE_PHP_84_LAZY_OBJECTS', '1')]`).
pub fn test<C: AutoRefreshTestCase>() -> KernelTest {
    let class = TestClass {
        environment: Some(ENVIRONMENT),
        ..TestClass::new(C::CLASS, Traits::FactoriesAndResetDatabase)
    };
    lock_globals(&class.globals)
        .env
        .insert(USE_PHP_84_LAZY_OBJECTS, Value::from("1"));
    KernelTest::start(&class)
}

/// `(new \ReflectionClass($object))->isUninitializedLazyObject($object)`.
pub fn is_ghost(object: &Object) -> bool {
    DocumentObject::of(&**object).map_or_else(
        || entity(object).is_uninitialized_lazy_object(),
        DocumentObject::is_uninitialized_lazy_object,
    )
}

/// `$object->getProp1()`.
#[track_caller]
fn prop1(object: &Object) -> String {
    text(&call(object, "getProp1", &[]))
}

/// `$this->factory()`.
fn factory<C: AutoRefreshTestCase>() -> Factory {
    ok(Factory::new(C::factory(), Attributes::default()))
}

/// `$this->factory()->create()`.
fn create<C: AutoRefreshTestCase>() -> Object {
    ok(factory::<C>().create_object(Attributes::default()))
}

/// `$this->factory()->many(2)->create()`.
fn create_two<C: AutoRefreshTestCase>() -> [Object; 2] {
    two(&ok(ok(factory::<C>().many(2)).create(Attributes::default())))
}

/// Two objects.
fn two(values: &[Value]) -> [Object; 2] {
    objects(values).try_into().expect("two objects")
}

/// `self::getContainer()->get('services_resetter')->reset()`.
fn reset_services(test: &KernelTest) {
    let resetter = test.get("services_resetter");
    resetter
        .as_object()
        .expect("services_resetter")
        .call_method("reset", &[])
        .expect("reset()")
        .unwrap_or_else(|e| panic!("{}: {}", e.class, e.message.to_string_lossy()));
}

/// `$client->request($method, $uri)` and `assertResponseIsSuccessful()`.
#[track_caller]
pub fn request(client: &SharedClient, method: &str, uri: &str) {
    client.with_mut(|browser| {
        browser
            .request(method, uri, RequestOptions::default())
            .expect("request()");
    });
    assert_response_is_successful("", None).expect("a successful response");
}

/// `assert_persisted($object)`.
#[track_caller]
pub fn assert_persisted(object: &Object) {
    let configuration = ok(Configuration::instance());
    assert!(ok(ok(configuration.persistence()).is_persisted(object)));
}

/// `assert_not_persisted($object)`.
#[track_caller]
pub fn assert_not_persisted(object: &Object) {
    let configuration = ok(Configuration::instance());
    assert!(!ok(ok(configuration.persistence()).is_persisted(object)));
}

/// `Configuration::instance()->persistedObjectsTracker`.
pub fn tracker() -> PersistedObjectsTracker {
    ok(Configuration::instance())
        .persisted_objects_tracker()
        .expect("a tracker")
}

/// `$this->factory()::repository()`'s class.
fn class<C: AutoRefreshTestCase>() -> String {
    C::factory().class().to_owned()
}

/// `it_can_refresh_after_services_reset()`.
pub fn it_can_refresh_after_services_reset<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let object = create::<C>();
    let id = prop(&object, "id");

    reset_services(&test);
    assert!(is_ghost(&object));

    C::update_object(&id);

    assert_eq!("foo", prop1(&object));

    // service reset did clear the EM, thus the object is not managed anymore
    assert!(!C::contains(&object));
}

/// `it_can_refresh_after_kernel_shutdown()`.
pub fn it_can_refresh_after_kernel_shutdown<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let object = create::<C>();
    let id = prop(&object, "id");

    test.ensure_kernel_shutdown();
    assert!(is_ghost(&object));

    C::update_object(&id);

    assert_eq!("foo", prop1(&object));

    // service reset did clear the EM, thus the object is not managed anymore
    assert!(!C::contains(&object));
    assert_eq!(id, prop(&object, "id"));
}

/// `it_can_refresh_many_objects()`.
pub fn it_can_refresh_many_objects<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let created = create_two::<C>();
    let ids = created.each_ref().map(|object| prop(object, "id"));

    reset_services(&test);
    assert!(created.iter().all(is_ghost));

    ids.iter().for_each(C::update_object);

    for (object, id) in created.iter().zip(&ids) {
        assert_eq!("foo", prop1(object));
        assert_eq!(*id, prop(object, "id"));
    }
}

/// `it_can_refresh_after_update_with_browser()`.
pub fn it_can_refresh_after_update_with_browser<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let client = test.create_client();

    let object = create::<C>();
    let id = prop(&object, "id");

    assert_eq!("default1", prop1(&object));
    assert!(!is_ghost(&object));

    request(
        &client,
        "GET",
        &format!("/{}/update/{}", C::DBMS, text(&id)),
    );

    assert!(C::contains(&object));

    assert!(is_ghost(&object));
    assert_persisted(&object);
    assert_eq!("foo", prop1(&object));
    assert!(!is_ghost(&object));

    assert_eq!(id, prop(&object, "id"));
}

/// `it_can_refresh_twice_using_http_client()`, then
/// `tracker_is_empty_after_test()`, which depends on it.
pub fn it_can_refresh_twice_using_http_client<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let client = test.create_client();

    let object = create::<C>();
    assert_eq!("default1", prop1(&object));

    for value in ["foo", "bar"] {
        let id = text(&prop(&object, "id"));
        request(&client, "GET", &format!("/{}/update/{id}/{value}", C::DBMS));
        assert_eq!(value, prop1(&object));
    }
}

/// `tracker_is_empty_after_test()`.
pub fn tracker_is_empty_after_test<C: AutoRefreshTestCase>() {
    it_can_refresh_twice_using_http_client::<C>();

    assert_eq!(0, PersistedObjectsTracker::count_objects());
}

/// `it_can_refresh_the_objects_after_kernel_shutdown()`.
pub fn it_can_refresh_the_objects_after_kernel_shutdown<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let object = create::<C>();
    assert_eq!("default1", prop1(&object));

    test.ensure_kernel_shutdown();
    let client = test.create_client();

    let id = text(&prop(&object, "id"));
    request(&client, "GET", &format!("/{}/update/{id}/foo", C::DBMS));
    assert_eq!("foo", prop1(&object));
}

/// `new \DateTimeImmutable()`.
fn now() -> Value {
    DateTimeImmutable::now(date_default_timezone_get()).object()
}

/// `it_can_refresh_readonly_object()`.
pub fn it_can_refresh_readonly_object<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let embedded = ok(create_object(
        EMBEDDABLE,
        Attributes::Array(php_array!["prop1" => "value1"]),
    ));
    let object = ok(
        C::object_with_readonly_factory().create_object(Attributes::Array(php_array![
            "prop" => 1,
            "embedded" => Value::Object(embedded),
            "date" => now(),
        ])),
    );
    let id = prop(&object, "id");

    reset_services(&test);
    assert!(is_ghost(&object));

    C::update_object(&id);

    assert_eq!(Value::from(1), prop(&object, "prop"));
}

/// `deleting_an_object_does_not_create_a_refresh_error()`.
#[expect(clippy::fn_params_excessive_bools, reason = "upstream's data sets")]
pub fn deleting_an_object_does_not_create_a_refresh_error<C: AutoRefreshTestCase>(
    delete_directly_in_db: bool,
    clear_om: bool,
) {
    let test = test::<C>();
    let client = test.create_client();

    let object = create::<C>();
    let value = prop1(&object);
    assert_persisted(&object);

    assert_eq!("default1", prop1(&object));
    assert!(!is_ghost(&object));

    let id = text(&prop(&object, "id"));
    let path = if delete_directly_in_db {
        format!("/{}/db/delete/{id}", C::DBMS)
    } else {
        format!("/{}/delete/{id}", C::DBMS)
    };
    request(&client, "DELETE", &path);

    if clear_om {
        C::clear();
    }

    assert!(is_ghost(&object));
    assert_eq!(value, prop1(&object));
    assert_not_persisted(&object);
}

/// `deleting_an_object_declaring_only_private_properties_does_not_create_a_refresh_error()`.
pub fn deleting_an_object_declaring_only_private_properties_does_not_create_a_refresh_error<
    C: AutoRefreshTestCase,
>() {
    let test = test::<C>();
    test.create_client();

    let object = ok(C::factory_with_only_private_properties().create_object(Attributes::default()));
    let value = prop1(&object);
    assert_persisted(&object);

    ok(delete(&object));

    ok(tracker().refresh());

    assert!(is_ghost(&object));
    assert_eq!(value, prop1(&object));
    assert_not_persisted(&object);
}

/// `it_can_refresh_the_same_object_multiple_times()`.
pub fn it_can_refresh_the_same_object_multiple_times<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let client = test.create_client();

    let object = create::<C>();

    let id = text(&prop(&object, "id"));
    request(&client, "GET", &format!("/{}/update/{id}", C::DBMS));

    for _ in 0..3 {
        ok(tracker().refresh());
    }

    assert!(is_ghost(&object));
    assert_eq!("foo", prop1(&object));
    assert!(!is_ghost(&object));
}

/// `it_refreshes_a_detached_object_when_tracked_again()`.
pub fn it_refreshes_a_detached_object_when_tracked_again<C: AutoRefreshTestCase>() {
    let _test = test::<C>();
    let object = create::<C>();

    C::update_object(&prop(&object, "id"));
    C::clear(); // $object is now detached and stale

    // ie: what RepositoryDecorator does with the objects it returns
    ok(tracker().add([&object]));

    assert_eq!("foo", prop1(&object));
}

/// `it_can_refresh_after_command_terminated()`.
pub fn it_can_refresh_after_command_terminated<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let object = create::<C>();
    assert_eq!("default1", prop1(&object));

    let kernel = test.case.kernel().expect("a kernel");
    let mut application: BaseApplication =
        ok(Application::new(kernel).map_err(ConsoleError::into_thrown)).into();
    let command = ok(application
        .find("foundry:test:update-generic-model")
        .map_err(ConsoleError::into_thrown));
    let mut command_tester = CommandTester::new(command);
    ok(command_tester
        .execute(
            php_array!["dbms" => C::DBMS, "id" => prop(&object, "id")],
            ExecuteOptions::default(),
        )
        .map_err(ConsoleError::into_thrown));

    assert!(!is_ghost(&object));
    assert_eq!("foo", prop1(&object));
}

/// `refresh_all()`, then both objects updated in the database.
fn assert_refresh_all_refreshes<C: AutoRefreshTestCase>(created: &[Object; 2]) {
    let ids = created.each_ref().map(|object| prop(object, "id"));

    ok(refresh_all());

    ids.iter().for_each(C::update_object);

    for object in created {
        assert_eq!("foo", prop1(object));
    }
}

/// `it_can_refresh_all_objects()`.
pub fn it_can_refresh_all_objects<C: AutoRefreshTestCase>() {
    let _test = test::<C>();
    assert_refresh_all_refreshes::<C>(&create_two::<C>());
}

/// `it_can_refresh_all_objects_in_flush_after()`.
pub fn it_can_refresh_all_objects_in_flush_after<C: AutoRefreshTestCase>() {
    let _test = test::<C>();
    let created = ok(flush_after(|| Ok(create_two::<C>())));
    assert_refresh_all_refreshes::<C>(&created);
}

/// The data sets of `provideRepositoryMethod()`.
#[derive(Debug, Clone, Copy)]
pub enum RepositoryMethod {
    /// `first(sortBy: 'id')`.
    First,
    /// `last(sortBy: 'id')`.
    Last,
    /// `find(id: ['prop1' => 'default1'])`.
    Find,
    /// `findOneBy(criteria: ['prop1' => 'default1'])`.
    FindOneBy,
    /// `findBy(criteria: ['prop1' => 'default1'])`.
    FindBy,
    /// `findAll()`.
    FindAll,
}

/// `it_can_refresh_objects_fetched_from_repository_decorator()`.
pub fn it_can_refresh_objects_fetched_from_repository_decorator<C: AutoRefreshTestCase>(
    method: RepositoryMethod,
) {
    let _test = test::<C>();
    create_two::<C>();

    tracker();
    PersistedObjectsTracker::reset();

    let repository = ok(repository(&class::<C>()));
    let criteria = php_array!["prop1" => "default1"];
    let one = |object: Option<Object>| object.into_iter().collect::<Vec<_>>();
    let found = match method {
        RepositoryMethod::First => one(ok(repository.first("id"))),
        RepositoryMethod::Last => one(ok(repository.last("id"))),
        RepositoryMethod::Find => one(ok(repository.find(&Value::Array(criteria)))),
        RepositoryMethod::FindOneBy => one(ok(repository.find_one_by(&criteria))),
        RepositoryMethod::FindBy => ok(repository.find_by(&criteria, None, None, None)),
        RepositoryMethod::FindAll => ok(repository.find_all()),
    };
    assert!(!found.is_empty());
    assert!(found.iter().all(|object| object.class() == class::<C>()));

    for object in &found {
        C::update_object(&prop(object, "id"));
    }

    ok(refresh_all());

    for object in &found {
        assert_eq!("foo", prop1(object));
    }
}

/// `it_can_refresh_object_fetched_using_find_and_an_id()`.
pub fn it_can_refresh_object_fetched_using_find_and_an_id<C: AutoRefreshTestCase>() {
    let _test = test::<C>();
    let id = prop(&create::<C>(), "id");

    tracker();
    PersistedObjectsTracker::reset();

    let repository = ok(repository(&class::<C>()));
    assert!(ok(repository.find(&Value::from(99999))).is_none());

    let object = ok(repository.find(&id)).expect("an object");

    C::update_object(&id);

    ok(refresh_all());

    assert_eq!("foo", prop1(&object));
}

/// `it_can_refresh_lazy_object()`.
pub fn it_can_refresh_lazy_object<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let object = create::<C>();
    let id = prop(&object, "id");

    reset_services(&test);
    assert!(is_ghost(&object));

    C::update_object(&id);

    ok(refresh(&object));
    assert!(!is_ghost(&object));

    assert_eq!("foo", prop1(&object));
}

/// `it_can_disable_autorefresh()`.
pub fn it_can_disable_autorefresh<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let object = ok(factory::<C>()
        .without_autorefresh()
        .create_object(Attributes::default()));
    let id = prop(&object, "id");

    reset_services(&test);
    assert!(!is_ghost(&object));

    C::update_object(&id);

    assert_eq!("default1", prop1(&object));
}

/// `it_can_enable_autorefresh_when_disabled_globally()`.
pub fn it_can_enable_autorefresh_when_disabled_globally<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    // `['disable_auto_refresh' => true]`: the parent's kernel
    test.case
        .boot_kernel(&php_array!["environment" => "test"])
        .map_err(|e| thrown(&e))
        .map_or_else(|e| panic!("{}", e.message.to_string_lossy()), drop);

    let object = ok(factory::<C>()
        .with_autorefresh()
        .create_object(Attributes::default()));
    let id = prop(&object, "id");

    reset_services(&test);
    assert!(is_ghost(&object));

    C::update_object(&id);

    assert_eq!("foo", prop1(&object));
}

/// `repository_method_returns_up_to_date_objects()`.
pub fn repository_method_returns_up_to_date_objects<C: AutoRefreshTestCase>() {
    let _test = test::<C>();
    let created = create_two::<C>();

    assert_eq!(2, PersistedObjectsTracker::count_objects());

    for object in &created {
        C::update_object(&prop(object, "id"));
    }

    let found = ok(Factory::all(&C::factory()));

    assert_eq!(2, PersistedObjectsTracker::count_objects());

    assert_eq!(2, found.len());
    for (object, new_object) in created.iter().zip(&found) {
        assert!(same_object(object, new_object));
        assert_eq!("foo", prop1(new_object));
        assert_eq!("foo", prop1(object));
    }
}

/// `can_flush_when_persisted_objects_are_ghost_objects()`.
pub fn can_flush_when_persisted_objects_are_ghost_objects<C: AutoRefreshTestCase>() {
    let _test = test::<C>();
    create::<C>();
    PersistedObjectsTracker::reset();

    let repository = ok(repository(&class::<C>()));
    ok(repository.first("id"));
    ok(repository.first("id"));

    C::flush();
}

/// Another object is saved while `object` is a ghost that is still
/// managed.
fn assert_saving_does_not_alter<C: AutoRefreshTestCase>(object: &Object, id: &Value) {
    assert!(is_ghost(object));
    assert!(C::contains(object));

    // saving another object triggers a flush while the ghost is uninitialized
    create::<C>();

    ok(
        ok(Factory::assert(&C::factory())).exists(&Value::from(php_array![
            "id" => id.clone(),
            "prop1" => "default1",
        ])),
    );
    assert_eq!("default1", prop1(object));
}

/// `saving_another_object_does_not_alter_ghost_objects()`.
pub fn saving_another_object_does_not_alter_ghost_objects<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let client = test.create_client();

    let object = create::<C>();
    let id = prop(&object, "id");

    // kernel.terminate resets tracked objects as lazy ghosts, but they are still managed
    request(&client, "GET", "/hello-world");
    assert_saving_does_not_alter::<C>(&object, &id);
}

/// `saving_another_object_does_not_alter_ghost_objects_after_refresh_all()`.
pub fn saving_another_object_does_not_alter_ghost_objects_after_refresh_all<
    C: AutoRefreshTestCase,
>() {
    let _test = test::<C>();
    let object = create::<C>();
    let id = prop(&object, "id");

    ok(refresh_all());

    assert_saving_does_not_alter::<C>(&object, &id);
}

/// `repository_method_returns_up_to_date_objects_with_readonly_props()`.
pub fn repository_method_returns_up_to_date_objects_with_readonly_props<C: AutoRefreshTestCase>() {
    let _test = test::<C>();
    let embedded = ok(object_factory(
        EMBEDDABLE,
        Attributes::Array(php_array!["prop1" => "value1"]),
    ));
    let factory = C::object_with_readonly_factory();
    let created = two(&ok(ok(factory.many(2)).create(Attributes::Array(
        php_array![
            "prop" => 1,
            "embedded" => embedded.value(),
            "date" => now(),
        ],
    ))));

    assert_eq!(2, PersistedObjectsTracker::count_objects());

    let found = ok(Factory::all(factory.definition()));

    assert_eq!(2, PersistedObjectsTracker::count_objects());

    assert_eq!(2, found.len());
    for (object, new_object) in created.iter().zip(&found) {
        assert!(same_object(object, new_object));
    }
}

/// `can_shutdown_kernel_and_still_access_the_object()`.
pub fn can_shutdown_kernel_and_still_access_the_object<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let client = test.create_client();

    let attributes: PhpArray = php_array!["prop1" => "foo"];
    let object = ok(factory::<C>().create_object(Attributes::Array(attributes)));

    test.ensure_kernel_shutdown();

    client.with_mut(|browser| {
        browser
            .request("GET", "/hello-world", RequestOptions::default())
            .expect("request()");
    });

    assert_eq!("foo", prop1(&object));
}

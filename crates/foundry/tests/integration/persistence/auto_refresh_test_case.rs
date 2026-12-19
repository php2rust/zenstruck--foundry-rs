//! `AutoRefreshTestCase`: the tests of the objects that refresh
//! themselves, which each subclass runs on its persistence layer
//! ([`AutoRefreshTestCase`]).
//!
//! Upstream: zenstruck/foundry tests/Integration/Persistence/AutoRefreshTestCase.php

#![expect(
    clippy::disallowed_types,
    reason = "factory definitions and managers are shared (Arc)"
)]

use std::slice;
use std::sync::Arc;

use foundry::factory::{Attributes, Factory, FactoryDefinition};
use foundry::functions::factory as anonymous_factory;
use foundry::persistence::functions::{
    assert_not_persisted, assert_persisted, delete, flush_after, refresh, refresh_all,
};
use foundry::persistence::persisted_objects_tracker::PersistedObjectsTracker;
use foundry::persistence::repository_decorator::RepositoryDecorator;
use php_value::datetime::{DateTimeImmutable, date_default_timezone_get};
use php_value::value::same_object;
use php_value::{Object, PhpArray, Thrown, Value, php_array};
use php2rust_doctrine_orm::object::construct;
use php2rust_doctrine_persistence::ObjectManager;
use symfony_console::application::Application as BaseApplication;
use symfony_console::exception::ConsoleError;
use symfony_console::tester::command_tester::{CommandTester, ExecuteOptions};
use symfony_framework_bundle::console::application::Application;

use super::generic_factory_test_case::ok;
use crate::fixture::classes::{EMBEDDABLE, GENERIC_MODEL};
use crate::fixture::{
    call, is_uninitialized_lazy_object, object as to_object, objects, prop, s, text,
};
use crate::kernel::browser::{assert_response_is_successful, get_successfully, request};
use crate::kernel::foundry_test::{KernelTest, TestClass};

/// What a subclass of `AutoRefreshTestCase` gives.
pub trait AutoRefreshTestCase {
    /// The test class (`use Factories, ResetDatabase;`), whose
    /// `createKernel()` creates the kernel in the environment
    /// [`ENVIRONMENT`], with `USE_PHP_84_LAZY_OBJECTS=1`.
    fn test_class() -> TestClass;

    /// `factory()`.
    fn factory() -> Arc<dyn FactoryDefinition>;

    /// `factoryWithOnlyPrivateProperties()`.
    fn factory_with_only_private_properties() -> Factory;

    /// `objectWithReadonlyFactory()`.
    fn object_with_readonly_factory() -> Factory;

    /// `dbms()`.
    const DBMS: &'static str;

    /// `updateObject($objectId)`.
    fn update_object(test: &KernelTest, object_id: &Value);

    /// `objectManager()`.
    fn object_manager(test: &KernelTest) -> Arc<dyn ObjectManager>;
}

/// The environment of `AutoRefreshTestCase::createKernel()`.
pub const ENVIRONMENT: &str = "enable_auto_refresh_with_lazy_objects";

/// The running test.
fn test<C: AutoRefreshTestCase>() -> KernelTest {
    KernelTest::start(&C::test_class())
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
fn create_two<C: AutoRefreshTestCase>() -> Result<[Object; 2], Thrown> {
    let created = factory::<C>().many(2)?.create(Attributes::default())?;
    Ok(objects(&created).try_into().expect("two objects"))
}

/// `$object->id`.
fn id(object: &Object) -> Value {
    prop(object, "id")
}

/// `self::assertSame($prop1, $object->getProp1())`.
#[track_caller]
fn assert_prop1(prop1: &str, object: &Object) {
    assert_eq!(s(prop1), call(object, "getProp1", &[]));
}

/// `self::assertTrue((new
/// \ReflectionClass($object))->isUninitializedLazyObject($object))`.
#[track_caller]
pub fn assert_lazy(object: &Object) {
    assert!(is_uninitialized_lazy_object(object));
}

/// The same, with `assertFalse()`.
#[track_caller]
pub fn assert_not_lazy(object: &Object) {
    assert!(!is_uninitialized_lazy_object(object));
}

/// `self::getContainer()->get('services_resetter')->reset()`.
fn reset_services(test: &KernelTest) {
    let resetter = to_object(&test.get("services_resetter"));
    ok(resetter.call_method("reset", &[]).expect("reset()"));
}

/// `$this->factory()::assert()->exists($criteria)`.
fn assert_exists<C: AutoRefreshTestCase>(criteria: PhpArray) {
    ok(ok(Factory::assert(&C::factory())).exists(&Value::Array(criteria)));
}

/// `$this->factory()::repository()`.
fn repository<C: AutoRefreshTestCase>() -> RepositoryDecorator {
    ok(Factory::repository(&C::factory()))
}

/// `it_can_refresh_after_services_reset()`.
pub fn it_can_refresh_after_services_reset<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let object = create::<C>();
    let object_id = id(&object);

    reset_services(&test);
    assert_lazy(&object);

    C::update_object(&test, &object_id);

    assert_prop1("foo", &object);

    // service reset did clear the EM, thus the object is not managed anymore
    assert!(!C::object_manager(&test).contains(&object));
}

/// `it_can_refresh_after_kernel_shutdown()`.
pub fn it_can_refresh_after_kernel_shutdown<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let object = create::<C>();
    let object_id = id(&object);

    test.ensure_kernel_shutdown();
    assert_lazy(&object);

    C::update_object(&test, &object_id);

    assert_prop1("foo", &object);

    // service reset did clear the EM, thus the object is not managed anymore
    assert!(!C::object_manager(&test).contains(&object));
    assert_eq!(object_id, id(&object));
    drop(test);
}

/// `it_can_refresh_many_objects()`.
pub fn it_can_refresh_many_objects<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let created = ok(create_two::<C>());
    let ids = created.each_ref().map(id);

    reset_services(&test);
    for object in &created {
        assert_lazy(object);
    }

    for object_id in &ids {
        C::update_object(&test, object_id);
    }

    for object in &created {
        assert_prop1("foo", object);
    }

    assert_eq!(ids, created.each_ref().map(id));
}

/// `it_can_refresh_after_update_with_browser()`.
pub fn it_can_refresh_after_update_with_browser<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let client = test.create_client();

    let object = create::<C>();
    let object_id = id(&object);

    assert_prop1("default1", &object);
    assert_not_lazy(&object);

    get_successfully(
        &client,
        &format!("/{}/update/{}", C::DBMS, text(&object_id)),
    );

    assert!(C::object_manager(&test).contains(&object));

    assert_lazy(&object);
    ok(assert_persisted(&object, None));
    assert_prop1("foo", &object);
    assert_not_lazy(&object);

    assert_eq!(object_id, id(&object));
    drop(test);
}

/// `it_can_refresh_twice_using_http_client()`.
pub fn it_can_refresh_twice_using_http_client<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let client = test.create_client();

    let object = create::<C>();
    assert_prop1("default1", &object);

    for prop1 in ["foo", "bar"] {
        let object_id = text(&id(&object));
        get_successfully(&client, &format!("/{}/update/{object_id}/{prop1}", C::DBMS));
        assert_prop1(prop1, &object);
    }
    drop(test);
}

/// `tracker_is_empty_after_test()`, which depends on
/// `it_can_refresh_twice_using_http_client()`.
pub fn tracker_is_empty_after_test<C: AutoRefreshTestCase>() {
    it_can_refresh_twice_using_http_client::<C>();

    let _test = test::<C>();
    assert_eq!(0, PersistedObjectsTracker::count_objects());
}

/// `it_can_refresh_the_objects_after_kernel_shutdown()`.
pub fn it_can_refresh_the_objects_after_kernel_shutdown<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let object = create::<C>();
    assert_prop1("default1", &object);

    test.ensure_kernel_shutdown();
    let client = test.create_client();

    let object_id = text(&id(&object));
    get_successfully(&client, &format!("/{}/update/{object_id}/foo", C::DBMS));
    assert_prop1("foo", &object);
    drop(test);
}

/// `new \DateTimeImmutable()`.
fn now() -> Value {
    DateTimeImmutable::now(date_default_timezone_get()).object()
}

/// `it_can_refresh_readonly_object()`.
pub fn it_can_refresh_readonly_object<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let embedded = ok(construct(EMBEDDABLE, &[s("value1")]));
    let object = ok(
        C::object_with_readonly_factory().create_object(Attributes::Array(php_array![
            "prop" => 1,
            "embedded" => Value::Object(embedded),
            "date" => now(),
        ])),
    );
    let object_id = id(&object);

    reset_services(&test);
    assert_lazy(&object);

    C::update_object(&test, &object_id);

    assert_eq!(Value::Int(1), prop(&object, "prop"));
}

/// `deleting_an_object_does_not_create_a_refresh_error($deleteDirectlyInDb,
/// $clearOM)`.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "the arguments of upstream's data provider"
)]
pub fn deleting_an_object_does_not_create_a_refresh_error<C: AutoRefreshTestCase>(
    delete_directly_in_db: bool,
    clear_om: bool,
) {
    let test = test::<C>();
    let client = test.create_client();

    let object = create::<C>();
    let prop1 = call(&object, "getProp1", &[]);
    ok(assert_persisted(&object, None));

    assert_prop1("default1", &object);
    assert_not_lazy(&object);

    let dbms = C::DBMS;
    let object_id = text(&id(&object));
    request(
        &client,
        "DELETE",
        &if delete_directly_in_db {
            format!("/{dbms}/db/delete/{object_id}")
        } else {
            format!("/{dbms}/delete/{object_id}")
        },
    );
    assert_response_is_successful();

    if clear_om {
        ok(C::object_manager(&test).clear());
    }

    assert_lazy(&object);
    assert_eq!(prop1, call(&object, "getProp1", &[]));
    ok(assert_not_persisted(&object, None));
    drop(test);
}

/// `deleting_an_object_declaring_only_private_properties_does_not_create_a_refresh_error()`.
pub fn deleting_an_object_declaring_only_private_properties_does_not_create_a_refresh_error<
    C: AutoRefreshTestCase,
>() {
    let test = test::<C>();
    test.create_client();

    let object = ok(C::factory_with_only_private_properties().create_object(Attributes::default()));
    let prop1 = call(&object, "getProp1", &[]);
    ok(assert_persisted(&object, None));

    ok(delete(&object));

    ok(PersistedObjectsTracker::refresh());

    assert_lazy(&object);
    assert_eq!(prop1, call(&object, "getProp1", &[]));
    ok(assert_not_persisted(&object, None));
    drop(test);
}

/// `it_can_refresh_the_same_object_multiple_times()`.
pub fn it_can_refresh_the_same_object_multiple_times<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let client = test.create_client();

    let object = create::<C>();

    get_successfully(
        &client,
        &format!("/{}/update/{}", C::DBMS, text(&id(&object))),
    );

    for _ in 0..3 {
        ok(PersistedObjectsTracker::refresh());
    }

    assert_lazy(&object);
    assert_prop1("foo", &object);
    assert_not_lazy(&object);
    drop(test);
}

/// `it_refreshes_a_detached_object_when_tracked_again()`.
pub fn it_refreshes_a_detached_object_when_tracked_again<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let object = create::<C>();

    C::update_object(&test, &id(&object));
    ok(C::object_manager(&test).clear()); // $object is now detached and stale

    // ie: what RepositoryDecorator does with the objects it returns
    ok(PersistedObjectsTracker::add(slice::from_ref(&object)));

    assert_prop1("foo", &object);
}

/// `it_can_refresh_after_command_terminated()`.
pub fn it_can_refresh_after_command_terminated<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let object = create::<C>();
    assert_prop1("default1", &object);

    let kernel = test.case.kernel().expect("self::$kernel");
    let mut application: BaseApplication =
        ok(Application::new(kernel).map_err(ConsoleError::into_thrown)).into();
    let mut command_tester = ok(application
        .find("foundry:test:update-generic-model")
        .map(CommandTester::new)
        .map_err(ConsoleError::into_thrown));
    ok(command_tester
        .execute(
            php_array!["dbms" => C::DBMS, "id" => id(&object)],
            ExecuteOptions::default(),
        )
        .map_err(ConsoleError::into_thrown));

    assert_not_lazy(&object);
    assert_prop1("foo", &object);
    drop(test);
}

/// The rest of `it_can_refresh_all_objects()` and
/// `it_can_refresh_all_objects_in_flush_after()`.
fn refresh_all_objects<C: AutoRefreshTestCase>(test: &KernelTest, created: &[Object; 2]) {
    let ids = created.each_ref().map(id);

    ok(refresh_all());

    for object_id in &ids {
        C::update_object(test, object_id);
    }

    for object in created {
        assert_prop1("foo", object);
    }
}

/// `it_can_refresh_all_objects()`.
pub fn it_can_refresh_all_objects<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let created = ok(create_two::<C>());

    refresh_all_objects::<C>(&test, &created);
}

/// `it_can_refresh_all_objects_in_flush_after()`.
pub fn it_can_refresh_all_objects_in_flush_after<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let created = ok(flush_after(create_two::<C>));

    refresh_all_objects::<C>(&test, &created);
}

/// A call of a method of the repository decorator
/// (`provideRepositoryMethod()`).
pub type RepositoryMethod = fn(&RepositoryDecorator) -> Result<Vec<Object>, Thrown>;

/// `provideRepositoryMethod()`: `first(sortBy: 'id')`.
pub fn first(repository: &RepositoryDecorator) -> Result<Vec<Object>, Thrown> {
    Ok(repository.first("id")?.into_iter().collect())
}

/// `last(sortBy: 'id')`.
pub fn last(repository: &RepositoryDecorator) -> Result<Vec<Object>, Thrown> {
    Ok(repository.last("id")?.into_iter().collect())
}

/// `['prop1' => 'default1']`.
fn default_prop1() -> PhpArray {
    php_array!["prop1" => "default1"]
}

/// `find(id: ['prop1' => 'default1'])`.
pub fn find(repository: &RepositoryDecorator) -> Result<Vec<Object>, Thrown> {
    let found = repository.find(&Value::Array(default_prop1()))?;
    Ok(found.into_iter().collect())
}

/// `findOneBy(criteria: ['prop1' => 'default1'])`.
pub fn find_one_by(repository: &RepositoryDecorator) -> Result<Vec<Object>, Thrown> {
    let found = repository.find_one_by(&default_prop1())?;
    Ok(found.into_iter().collect())
}

/// `findBy(criteria: ['prop1' => 'default1'])`.
pub fn find_by(repository: &RepositoryDecorator) -> Result<Vec<Object>, Thrown> {
    repository.find_by(&default_prop1(), None, None, None)
}

/// `findAll()`.
pub fn find_all(repository: &RepositoryDecorator) -> Result<Vec<Object>, Thrown> {
    repository.find_all()
}

/// `it_can_refresh_objects_fetched_from_repository_decorator($methodName,
/// $params)`.
pub fn it_can_refresh_objects_fetched_from_repository_decorator<C: AutoRefreshTestCase>(
    method: RepositoryMethod,
) {
    let test = test::<C>();
    drop(ok(create_two::<C>()));

    PersistedObjectsTracker::reset();

    let found = ok(method(&repository::<C>()));
    assert!(!found.is_empty());
    assert!(found.iter().all(|object| object.instance_of(GENERIC_MODEL)));

    for object_id in found.iter().map(id) {
        C::update_object(&test, &object_id);
    }

    ok(refresh_all());

    for object in &found {
        assert_prop1("foo", object);
    }
}

/// `it_can_refresh_object_fetched_using_find_and_an_id()`.
pub fn it_can_refresh_object_fetched_using_find_and_an_id<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let object_id = id(&create::<C>());

    PersistedObjectsTracker::reset();

    assert!(ok(repository::<C>().find(&Value::Int(99999))).is_none());

    let object = ok(repository::<C>().find(&object_id)).expect("an object");
    assert!(object.instance_of(GENERIC_MODEL));

    C::update_object(&test, &object_id);

    ok(refresh_all());

    assert_prop1("foo", &object);
}

/// `it_can_refresh_lazy_object()`.
pub fn it_can_refresh_lazy_object<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let object = create::<C>();
    let object_id = id(&object);

    reset_services(&test);
    assert_lazy(&object);

    C::update_object(&test, &object_id);

    // `refresh(object &$object)` assigns the managed object to `$object`
    let object = ok(refresh(&object));
    assert_not_lazy(&object);

    assert_prop1("foo", &object);
}

/// `it_can_disable_autorefresh()`.
pub fn it_can_disable_autorefresh<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let object = ok(factory::<C>()
        .without_autorefresh()
        .create_object(Attributes::default()));
    let object_id = id(&object);

    reset_services(&test);
    assert_not_lazy(&object);

    C::update_object(&test, &object_id);

    assert_prop1("default1", &object);
}

/// `it_can_enable_autorefresh_when_disabled_globally()`.
pub fn it_can_enable_autorefresh_when_disabled_globally<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    // `['disable_auto_refresh' => true]`: `parent::createKernel()`, whose
    // environment is `$_ENV['APP_ENV']`, `test`
    test.case
        .boot_kernel(&php_array!["environment" => "test"])
        .expect("bootKernel()");

    let object = ok(factory::<C>()
        .with_autorefresh()
        .create_object(Attributes::default()));
    let object_id = id(&object);

    reset_services(&test);
    assert_lazy(&object);

    C::update_object(&test, &object_id);

    assert_prop1("foo", &object);
    drop(test);
}

/// `repository_method_returns_up_to_date_objects()`.
pub fn repository_method_returns_up_to_date_objects<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let created = ok(create_two::<C>());

    assert_eq!(2, PersistedObjectsTracker::count_objects());

    for object in &created {
        C::update_object(&test, &id(object));
    }

    let found = ok(Factory::all(&C::factory()));

    assert_eq!(2, PersistedObjectsTracker::count_objects());

    assert_same_objects(&created, &found);

    for object in found.iter().chain(&created) {
        assert_prop1("foo", object);
    }
}

/// `assertSame()` of each object.
#[track_caller]
fn assert_same_objects(expected: &[Object], actual: &[Object]) {
    assert_eq!(expected.len(), actual.len());
    for (expected, actual) in expected.iter().zip(actual) {
        assert!(same_object(expected, actual));
    }
}

/// `can_flush_when_persisted_objects_are_ghost_objects()`.
pub fn can_flush_when_persisted_objects_are_ghost_objects<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    create::<C>();
    PersistedObjectsTracker::reset();

    let _first = ok(repository::<C>().first("id"));
    let _again = ok(repository::<C>().first("id"));

    ok(C::object_manager(&test).flush());
}

/// The end of `saving_another_object_does_not_alter_ghost_objects()` and
/// `saving_another_object_does_not_alter_ghost_objects_after_refresh_all()`.
fn save_another_object<C: AutoRefreshTestCase>(
    test: &KernelTest,
    object: &Object,
    object_id: Value,
) {
    assert_lazy(object);
    assert!(C::object_manager(test).contains(object));

    // saving another object triggers a flush while the ghost is uninitialized
    create::<C>();

    assert_exists::<C>(php_array!["id" => object_id, "prop1" => "default1"]);
    assert_prop1("default1", object);
}

/// `saving_another_object_does_not_alter_ghost_objects()`.
pub fn saving_another_object_does_not_alter_ghost_objects<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let client = test.create_client();

    let object = create::<C>();
    let object_id = id(&object);

    // kernel.terminate resets tracked objects as lazy ghosts, but they are still managed
    get_successfully(&client, "/hello-world");
    save_another_object::<C>(&test, &object, object_id);
    drop(test);
}

/// `saving_another_object_does_not_alter_ghost_objects_after_refresh_all()`.
pub fn saving_another_object_does_not_alter_ghost_objects_after_refresh_all<
    C: AutoRefreshTestCase,
>() {
    let test = test::<C>();
    let object = create::<C>();
    let object_id = id(&object);

    ok(refresh_all());

    save_another_object::<C>(&test, &object, object_id);
}

/// `repository_method_returns_up_to_date_objects_with_readonly_props()`.
pub fn repository_method_returns_up_to_date_objects_with_readonly_props<C: AutoRefreshTestCase>() {
    let _test = test::<C>();
    let factory = C::object_with_readonly_factory();
    let embedded = ok(anonymous_factory(
        EMBEDDABLE,
        Attributes::Array(php_array!["prop1" => "value1"]),
    ));
    let created = objects(&ok(ok(factory.many(2)).create(Attributes::Array(
        php_array![
            "prop" => 1,
            "embedded" => embedded.value(),
            "date" => now(),
        ],
    ))));

    assert_eq!(2, PersistedObjectsTracker::count_objects());

    let found = ok(Factory::all(factory.definition()));

    assert_eq!(2, PersistedObjectsTracker::count_objects());

    assert_same_objects(&created, &found);
}

/// `can_shutdown_kernel_and_still_access_the_object()`.
pub fn can_shutdown_kernel_and_still_access_the_object<C: AutoRefreshTestCase>() {
    let test = test::<C>();
    let client = test.create_client();

    let object = ok(factory::<C>().create_object(Attributes::Array(php_array!["prop1" => "foo"])));

    test.ensure_kernel_shutdown();

    request(&client, "GET", "/hello-world");

    assert_prop1("foo", &object);
    drop(test);
}

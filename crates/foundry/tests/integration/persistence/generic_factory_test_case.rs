//! `GenericFactoryTestCase`: the tests of a factory of `GenericModel`
//! objects, which each subclass runs on its persistence layer
//! ([`GenericFactoryTestCase`]).
//!
//! Upstream: zenstruck/foundry tests/Integration/Persistence/GenericFactoryTestCase.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by its factories (Arc)"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::datetime::{DateTimeImmutable, date_default_timezone_get};
use php2rs_compatibility_tools::value::ops::to_int;
use php2rs_compatibility_tools::value::value::same_object;
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value, php_array};
use php2rs_doctrine_persistence::php_reflection;
use php2rs_zenstruck_foundry::configuration::Configuration;
use php2rs_zenstruck_foundry::factory::{
    AfterPersist, Attributes, BeforeInstantiate, Factory, FactoryDefinition,
};
use php2rs_zenstruck_foundry::factory_collection::Sequence;
use php2rs_zenstruck_foundry::object::instantiator::Instantiator;
use php2rs_zenstruck_foundry::persistence::functions::{
    delete, disable_persisting, enable_persisting, flush_after, persist, persistent_factory,
    refresh, repository, save,
};

use crate::fixture::{call, object as to_object, objects, prop, s, text};
use crate::kernel::foundry_test::{KernelTest, Traits, fail};

/// `NotEnoughObjects`.
const NOT_ENOUGH_OBJECTS: &str = "Zenstruck\\Foundry\\Persistence\\Exception\\NotEnoughObjects";

/// `PersistenceDisabled`.
const PERSISTENCE_DISABLED: &str = "Zenstruck\\Foundry\\Exception\\PersistenceDisabled";

/// What a subclass of `GenericFactoryTestCase` gives.
pub trait GenericFactoryTestCase {
    /// The test class (`static::class`).
    const CLASS: &'static str;

    /// `factory()`.
    fn factory() -> Arc<dyn FactoryDefinition>;

    /// `modelClass()`.
    const MODEL_CLASS: &'static str;
}

/// The running test (`use Factories, ResetDatabase;`).
pub fn test<C: GenericFactoryTestCase>() -> KernelTest {
    KernelTest::new(C::CLASS, Traits::FactoriesAndResetDatabase)
}

/// The value of a result, or the test failure of what it threw.
pub fn ok<T>(result: Result<T, Thrown>) -> T {
    result.unwrap_or_else(|e| panic!("{}", fail(&e)))
}

/// `static::factory()`: a new factory.
fn factory<C: GenericFactoryTestCase>() -> Factory {
    ok(Factory::new(C::factory(), Attributes::default()))
}

/// `static::factory()->create($attributes)`.
fn create<C: GenericFactoryTestCase>(attributes: PhpArray) -> Object {
    ok(factory::<C>().create_object(Attributes::Array(attributes)))
}

/// `$object->getProp1()`.
fn prop1(object: &Object) -> String {
    text(&call(object, "getProp1", &[]))
}

/// The class of what a result threw.
fn thrown_class<T>(result: Result<T, Thrown>) -> String {
    match result {
        Ok(_) => panic!("Exception not thrown"),
        Err(e) => e.class,
    }
}

/// `can_create_and_update()`.
pub fn can_create_and_update<C: GenericFactoryTestCase>() {
    let _test = test::<C>();
    let none = PhpArray::new();

    ok(ok(Factory::assert(&C::factory())).empty(&none));

    let object = create::<C>(none.clone());

    assert!(!prop(&object, "id").is_null());
    assert_eq!("default1", prop1(&object));

    let assert = ok(Factory::assert(&C::factory()));
    ok(assert.count(1, &none));
    ok(assert.exists(&Value::from(php_array!["prop1" => "default1"])));
    ok(assert.not_exists(&Value::from(php_array!["prop1" => "invalid"])));

    assert_eq!(
        prop(&object, "id"),
        prop(&ok(Factory::first(&C::factory(), "id")), "id")
    );
    assert_eq!(
        prop(&object, "id"),
        prop(&ok(Factory::last(&C::factory(), "id")), "id")
    );

    call(&object, "setProp1", &[s("new value")]);
    ok(save(&object));

    assert_eq!("new value", prop1(&object));
    ok(ok(Factory::assert(&C::factory())).exists(&Value::from(php_array!["prop1" => "new value"])));
}

/// `can_disable_auto_persist()`.
pub fn can_disable_auto_persist<C: GenericFactoryTestCase>() {
    let _test = test::<C>();
    let none = PhpArray::new();
    let repository = || ok(Factory::repository(&C::factory()));

    ok(repository().assert().empty(&none));

    let object = ok(factory::<C>()
        .without_persisting()
        .create_object(Attributes::default()));

    assert!(prop(&object, "id").is_null());
    assert_eq!("default1", prop1(&object));

    ok(repository().assert().empty(&none));

    ok(save(&object));

    ok(repository()
        .assert()
        .exists(&Value::from(php_array!["prop1" => "default1"])));
}

/// `can_refresh()`.
pub fn can_refresh<C: GenericFactoryTestCase>() {
    let test = test::<C>();
    let repository = || ok(Factory::repository(&C::factory()));

    let object = create::<C>(PhpArray::new());

    // initial data
    assert_eq!("default1", prop1(&object));
    ok(repository()
        .assert()
        .exists(&Value::from(php_array!["prop1" => "default1"])));

    test.ensure_kernel_shutdown();

    // modify and save title "externally"
    let ext = ok(Factory::first(&C::factory(), "id"));
    call(&ext, "setProp1", &[s("external")]);
    ok(save(&ext));

    test.ensure_kernel_shutdown();

    // `refresh(object &$object)` assigns the managed object to `$object`
    let refreshed = ok(refresh(&object));
    let object = refreshed.clone();

    assert!(same_object(&refreshed, &object));
    assert_eq!("external", prop1(&object));
    ok(repository()
        .assert()
        .exists(&Value::from(php_array!["prop1" => "external"])));
    drop(test);
}

/// `cannot_refresh_if_there_are_unsaved_changes()`.
pub fn cannot_refresh_if_there_are_unsaved_changes<C: GenericFactoryTestCase>() {
    let _test = test::<C>();
    let repository = || ok(Factory::repository(&C::factory()));

    let object = create::<C>(PhpArray::new());

    // initial data
    assert_eq!("default1", prop1(&object));
    ok(repository()
        .assert()
        .exists(&Value::from(php_array!["prop1" => "default1"])));

    call(&object, "setProp1", &[s("new")]);

    // `catch (\RuntimeException)`: `RefreshObjectFailed` extends it
    assert!(refresh(&object).is_err(), "Exception not thrown");
    ok(repository()
        .assert()
        .exists(&Value::from(php_array!["prop1" => "default1"])));
}

/// `can_delete()`.
pub fn can_delete<C: GenericFactoryTestCase>() {
    let _test = test::<C>();
    let repository = || ok(Factory::repository(&C::factory()));

    let object = create::<C>(PhpArray::new());

    ok(repository()
        .assert()
        .exists(&Value::from(php_array!["prop1" => "default1"])));

    ok(delete(&object));

    ok(repository().assert().empty(&PhpArray::new()));
}

/// `can_delete_a_detached_object()`.
pub fn can_delete_a_detached_object<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    let object = create::<C>(PhpArray::new());

    // `$this->objectManager()->clear()`
    for om in ok(ok(Configuration::instance())
        .persistence()
        .and_then(|p| p.object_managers()))
    {
        ok(om.clear());
    }

    ok(delete(&object));

    ok(ok(Factory::repository(&C::factory()))
        .assert()
        .empty(&PhpArray::new()));
}

/// `repository_and_create_function()`.
pub fn repository_and_create_function<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    ok(ok(repository(C::MODEL_CLASS))
        .assert()
        .empty(&PhpArray::new()));

    let object = ok(persist(
        C::MODEL_CLASS,
        Attributes::Array(php_array!["prop1" => "value"]),
    ));

    assert!(!prop(&object, "id").is_null());
    assert_eq!("value", prop1(&object));

    ok(ok(repository(C::MODEL_CLASS))
        .assert()
        .count(1, &PhpArray::new()));
}

/// `create_many()`.
pub fn create_many<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    let models = objects(&ok(ok(factory::<C>().many(3)).create(
        Attributes::callable(|i| Ok(php_array!["prop1" => format!("value{i}")])),
    )));

    ok(ok(Factory::repository(&C::factory()))
        .assert()
        .count(3, &PhpArray::new()));

    assert_eq!("value1", prop1(&models[0]));
    assert_eq!("value2", prop1(&models[1]));
    assert_eq!("value3", prop1(&models[2]));
}

/// `find()`.
pub fn find<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    let object = create::<C>(php_array!["prop1" => "foo"]);

    let id = prop(&object, "id");
    assert_eq!(id, prop(&ok(Factory::find(&C::factory(), &id)), "id"));
    assert_eq!(
        id,
        prop(
            &ok(Factory::find(
                &C::factory(),
                &Value::from(php_array!["prop1" => "foo"])
            )),
            "id"
        )
    );
}

/// `find_must_return_object()`.
pub fn find_must_return_object<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    assert_eq!(
        "RuntimeException",
        thrown_class(Factory::find(&C::factory(), &Value::from(1)))
    );
}

/// `find_by()`.
pub fn find_by<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    create::<C>(php_array!["prop1" => "a"]);
    create::<C>(php_array!["prop1" => "b"]);
    create::<C>(php_array!["prop1" => "b"]);

    assert_eq!(
        1,
        ok(Factory::find_by(&C::factory(), &php_array!["prop1" => "a"])).len()
    );
    assert_eq!(
        2,
        ok(Factory::find_by(&C::factory(), &php_array!["prop1" => "b"])).len()
    );
}

/// `find_or_create()`.
pub fn find_or_create<C: GenericFactoryTestCase>() {
    let _test = test::<C>();
    let count = |expected| {
        ok(ok(Factory::repository(&C::factory()))
            .assert()
            .count(expected, &PhpArray::new()));
    };

    create::<C>(php_array!["prop1" => "a"]);

    let found = ok(Factory::find_or_create(
        C::factory(),
        php_array!["prop1" => "a"],
    ));
    assert_eq!("a", prop1(&to_object(&found)));
    count(1);

    let created = ok(Factory::find_or_create(
        C::factory(),
        php_array!["prop1" => "b"],
    ));
    assert_eq!("b", prop1(&to_object(&created)));
    count(2);
}

/// `random()`.
pub fn random<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    create::<C>(php_array!["prop1" => "a"]);
    create::<C>(php_array!["prop1" => "b"]);
    create::<C>(php_array!["prop1" => "c"]);

    assert!(
        ["a", "b", "c"]
            .contains(&prop1(&ok(Factory::random(&C::factory(), &PhpArray::new()))).as_str())
    );
    assert_eq!(
        "b",
        prop1(&ok(Factory::random(
            &C::factory(),
            &php_array!["prop1" => "b"]
        )))
    );
}

/// `random_must_return_an_object()`.
pub fn random_must_return_an_object<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    assert_eq!(
        NOT_ENOUGH_OBJECTS,
        thrown_class(Factory::random(&C::factory(), &PhpArray::new()))
    );
}

/// `random_or_create()`.
pub fn random_or_create<C: GenericFactoryTestCase>() {
    let _test = test::<C>();
    let count = |expected| {
        ok(ok(Factory::repository(&C::factory()))
            .assert()
            .count(expected, &PhpArray::new()));
    };
    let random_or_create = |criteria| {
        prop1(&to_object(&ok(Factory::random_or_create(
            C::factory(),
            criteria,
        ))))
    };

    create::<C>(php_array!["prop1" => "a"]);

    assert_eq!("a", random_or_create(PhpArray::new()));
    assert_eq!("a", random_or_create(php_array!["prop1" => "a"]));
    count(1);

    assert_eq!("b", random_or_create(php_array!["prop1" => "b"]));
    count(2);
}

/// `randomRangeOrCreate(2, 3, $criteria)`, checked to hold 2 or 3 objects.
fn random_range_or_create_2_3<C: GenericFactoryTestCase>(criteria: PhpArray) -> Vec<Object> {
    let range = objects(&ok(Factory::random_range_or_create(
        C::factory(),
        2,
        3,
        criteria,
    )));
    assert!(range.len() >= 2);
    assert!(range.len() <= 3);
    range
}

/// `random_range_or_create_enough_object()`.
pub fn random_range_or_create_enough_object<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    create::<C>(php_array!["prop1" => "a"]);
    create::<C>(php_array!["prop1" => "a"]);
    create::<C>(php_array!["prop1" => "a"]);

    for object in random_range_or_create_2_3::<C>(PhpArray::new()) {
        assert_eq!("a", prop1(&object));
    }
}

/// `random_range_or_create_not_enough_object()`.
pub fn random_range_or_create_not_enough_object<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    create::<C>(php_array!["prop1" => "a"]);

    random_range_or_create_2_3::<C>(PhpArray::new());

    ok(ok(Factory::assert(&C::factory())).exists(&Value::from(php_array!["prop1" => "default1"])));
}

/// `random_range_or_create_not_enough_object_with_criteria()`.
pub fn random_range_or_create_not_enough_object_with_criteria<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    create::<C>(php_array!["prop1" => "a"]);
    create::<C>(php_array!["prop1" => "b"]);

    for object in random_range_or_create_2_3::<C>(php_array!["prop1" => "b"]) {
        assert_eq!("b", prop1(&object));
    }
}

/// `random_range_or_create_no_object_with_criteria()`.
pub fn random_range_or_create_no_object_with_criteria<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    create::<C>(php_array!["prop1" => "a"]);
    create::<C>(php_array!["prop1" => "b"]);

    for object in random_range_or_create_2_3::<C>(php_array!["prop1" => "c"]) {
        assert_eq!("c", prop1(&object));
    }
}

/// `random_set()`.
pub fn random_set<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    create::<C>(php_array!["prop1" => "a"]);
    create::<C>(php_array!["prop1" => "b"]);
    create::<C>(php_array!["prop1" => "b"]);

    let set = ok(Factory::random_set(&C::factory(), 2, &PhpArray::new()));
    assert_eq!(2, set.len());
    assert!(["a", "b"].contains(&prop1(&set[0]).as_str()));
    assert!(["a", "b"].contains(&prop1(&set[1]).as_str()));

    let set = ok(Factory::random_set(
        &C::factory(),
        2,
        &php_array!["prop1" => "b"],
    ));
    assert_eq!(2, set.len());
    assert_eq!("b", prop1(&set[0]));
    assert_eq!("b", prop1(&set[1]));
}

/// `random_set_requires_at_least_the_number_available()`.
pub fn random_set_requires_at_least_the_number_available<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    ok(Factory::create_many(C::factory(), 3, Attributes::default()));

    assert_eq!(
        NOT_ENOUGH_OBJECTS,
        thrown_class(Factory::random_set(&C::factory(), 4, &PhpArray::new()))
    );
}

/// `random_range()`.
pub fn random_range<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    create::<C>(php_array!["prop1" => "a"]);
    create::<C>(php_array!["prop1" => "b"]);
    create::<C>(php_array!["prop1" => "b"]);
    create::<C>(php_array!["prop1" => "b"]);

    // upstream asserts on `\count($this)` (1), not on the range
    let range = ok(Factory::random_range(&C::factory(), 0, 3, &PhpArray::new()));
    for object in &range {
        assert!(["a", "b"].contains(&prop1(object).as_str()));
    }

    let range = ok(Factory::random_range(
        &C::factory(),
        0,
        3,
        &php_array!["prop1" => "b"],
    ));
    for object in &range {
        assert_eq!("b", prop1(object));
    }
}

/// `random_range_requires_at_least_the_max_available()`.
pub fn random_range_requires_at_least_the_max_available<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    ok(Factory::create_many(C::factory(), 3, Attributes::default()));

    assert_eq!(
        NOT_ENOUGH_OBJECTS,
        thrown_class(Factory::random_range(&C::factory(), 1, 5, &PhpArray::new()))
    );
}

/// `factory_count()`.
pub fn factory_count<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    ok(Factory::create_one(
        C::factory(),
        Attributes::Array(php_array!["prop1" => "a"]),
    ));
    ok(Factory::create_one(
        C::factory(),
        Attributes::Array(php_array!["prop1" => "b"]),
    ));
    ok(Factory::create_one(
        C::factory(),
        Attributes::Array(php_array!["prop1" => "b"]),
    ));

    assert_eq!(3, ok(Factory::count(&C::factory(), &PhpArray::new())));
    assert_eq!(
        2,
        ok(Factory::count(&C::factory(), &php_array!["prop1" => "b"]))
    );
}

/// `truncate()`.
pub fn truncate<C: GenericFactoryTestCase>() {
    let _test = test::<C>();
    let repository = || ok(Factory::repository(&C::factory()));

    ok(Factory::create_many(C::factory(), 3, Attributes::default()));
    ok(repository().assert().count(3, &PhpArray::new()));

    ok(Factory::truncate(&C::factory()));

    ok(repository().assert().empty(&PhpArray::new()));
}

/// `factory_all()`.
pub fn factory_all<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    ok(Factory::create_many(C::factory(), 3, Attributes::default()));

    assert_eq!(3, ok(Factory::all(&C::factory())).len());
}

/// `repository_assertions()`.
pub fn repository_assertions<C: GenericFactoryTestCase>() {
    let _test = test::<C>();
    let none = PhpArray::new();
    let a = php_array!["prop1" => "a"];
    let b = php_array!["prop1" => "b"];

    let assert = ok(Factory::repository(&C::factory())).assert();

    ok(assert.empty(&none));
    ok(assert.empty(&a));

    let object = ok(Factory::create_one(
        C::factory(),
        Attributes::Array(a.clone()),
    ));
    ok(Factory::create_one(
        C::factory(),
        Attributes::Array(b.clone()),
    ));
    ok(Factory::create_one(
        C::factory(),
        Attributes::Array(b.clone()),
    ));

    ok(assert.not_empty(&none));
    ok(assert.not_empty(&a));
    ok(assert.count(3, &none));
    ok(assert.count(2, &b));
    ok(assert.count_greater_than(1, &none));
    ok(assert.count_greater_than(1, &b));
    ok(assert.count_greater_than_or_equal(3, &none));
    ok(assert.count_greater_than_or_equal(2, &b));
    ok(assert.count_less_than(4, &none));
    ok(assert.count_less_than(3, &b));
    ok(assert.count_less_than_or_equal(3, &none));
    ok(assert.count_less_than_or_equal(2, &b));
    ok(assert.exists(&Value::from(a)));
    ok(assert.not_exists(&Value::from(php_array!["prop1" => "c"])));

    ok(assert.exists(&prop(&to_object(&object), "id")));
    ok(assert.not_exists(&Value::from(999)));
}

/// `repository_is_lazy()`.
pub fn repository_is_lazy<C: GenericFactoryTestCase>() {
    let test = test::<C>();

    ok(Factory::create_one(C::factory(), Attributes::default()));

    let repository = ok(Factory::repository(&C::factory()));

    let object = ok(repository.random(&PhpArray::new()));
    call(&object, "setProp1", &[s("new value")]);
    ok(save(&object));

    test.ensure_kernel_shutdown();

    ok(repository
        .assert()
        .exists(&Value::from(php_array!["prop1" => "new value"])));
    drop(test);
}

/// `flush_after()`.
pub fn flush_after_<C: GenericFactoryTestCase>() {
    let _test = test::<C>();
    let empty = || {
        ok(Factory::repository(&C::factory()))
            .assert()
            .empty(&PhpArray::new())
            .map(|_| ())
    };

    ok(empty());

    let mut created = None;
    let returned = ok(flush_after(|| {
        let object = Factory::create_one(C::factory(), Attributes::default())?;

        // ensure auto-refresh does not break when in flush_after
        call(&to_object(&object), "getProp1", &[]);

        empty()?;

        created = Some(object.clone());
        Ok(object)
    }));

    ok(ok(Factory::repository(&C::factory()))
        .assert()
        .count(1, &PhpArray::new()));
    assert!(same_object(
        &to_object(&created.unwrap_or_default()),
        &to_object(&returned)
    ));
}

/// `can_disable_and_enable_persisting_globally()`.
pub fn can_disable_and_enable_persisting_globally<C: GenericFactoryTestCase>() {
    let _test = test::<C>();
    let prop1_foo = || Attributes::Array(php_array!["prop1" => "foo"]);

    ok(ok(Factory::repository(&C::factory()))
        .assert()
        .empty(&PhpArray::new()));

    ok(disable_persisting());

    ok(Factory::create_one(C::factory(), Attributes::default()));
    ok(factory::<C>().create(Attributes::default()));
    ok(ok(persistent_factory(C::MODEL_CLASS, Attributes::default())).create(prop1_foo()));
    ok(persist(C::MODEL_CLASS, prop1_foo()));

    ok(enable_persisting());

    ok(Factory::create_one(C::factory(), Attributes::default()));
    ok(ok(Factory::repository(&C::factory()))
        .assert()
        .count(1, &PhpArray::new()));
}

/// `cannot_access_repository_method_when_persist_disabled()`.
pub fn cannot_access_repository_method_when_persist_disabled<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    ok(disable_persisting());

    let mut count_errors = 0;
    if Factory::assert(&C::factory()).is_err_and(|e| e.class == PERSISTENCE_DISABLED) {
        count_errors += 1;
    }
    if Factory::repository(&C::factory()).is_err_and(|e| e.class == PERSISTENCE_DISABLED) {
        count_errors += 1;
    }
    if Factory::find_by(&C::factory(), &PhpArray::new())
        .is_err_and(|e| e.class == PERSISTENCE_DISABLED)
    {
        count_errors += 1;
    }

    assert_eq!(3, count_errors);
}

/// `can_persist_object_with_sequence()`.
pub fn can_persist_object_with_sequence<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    ok(ok(factory::<C>().sequence(Sequence::array(php_array![
        php_array!["prop1" => "foo"],
        php_array!["prop1" => "bar"],
    ])))
    .create(Attributes::default()));

    ok(ok(Factory::assert(&C::factory())).count(2, &PhpArray::new()));
    ok(ok(Factory::assert(&C::factory())).exists(&Value::from(php_array!["prop1" => "foo"])));
    ok(ok(Factory::assert(&C::factory())).exists(&Value::from(php_array!["prop1" => "bar"])));
}

/// `assert_persist_is_re_enabled_automatically()` (`#[Depends]` on
/// `cannot_access_repository_method_when_persist_disabled()`, which
/// disables persisting in its own test).
pub fn assert_persist_is_re_enabled_automatically<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    let configuration = ok(Configuration::instance());
    assert!(configuration.is_persistence_available());
    assert!(ok(configuration.persistence()).is_enabled());

    ok(persist(
        C::MODEL_CLASS,
        Attributes::Array(php_array!["prop1" => "value"]),
    ));

    ok(ok(Factory::assert(&C::factory())).count(1, &PhpArray::new()));
}

/// `$date->format(\DateTimeInterface::ATOM)`.
fn atom(date: &Value) -> Option<String> {
    date.as_object()?
        .downcast_ref::<DateTimeImmutable>()
        .map(|date| date.format("Y-m-d\\TH:i:sP"))
}

/// `assert_it_ca_create_object_with_dates()`.
pub fn assert_it_ca_create_object_with_dates<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    let date = DateTimeImmutable::now(date_default_timezone_get()).object();
    let object = create::<C>(php_array!["date" => date.clone()]);

    assert_eq!(atom(&date), atom(&call(&object, "getDate", &[])));
}

/// `can_use_after_persist_with_attributes()`.
pub fn can_use_after_persist_with_attributes<C: GenericFactoryTestCase>() {
    let _test = test::<C>();
    let value = "value set with after persist";

    let object = ok(factory::<C>()
        .instantiate_with(Instantiator::with_constructor().allow_extra(&["extra"]))
        .after_persist(
            Arc::new(|object: &Object, attributes: &PhpArray, _: &Factory| {
                let extra = attributes
                    .get(&Key::from("extra"))
                    .cloned()
                    .unwrap_or_default();
                call(object, "setProp1", &[extra]);
                let integer = to_int(&call(object, "getPropInteger", &[]));
                call(object, "setPropInteger", &[Value::from(integer + 1)]);
                Ok(Value::Null)
            }),
            0,
        )
        .create_object(Attributes::Array(php_array!["extra" => value])));

    assert_eq!(value, prop1(&object));
    // ensure after persist is only called once
    assert_eq!(Value::from(1), call(&object, "getPropInteger", &[]));
}

/// `$o->setProp1((string) $o->id)`.
fn set_prop1_to_id() -> AfterPersist {
    Arc::new(|o: &Object, _: &PhpArray, _: &Factory| {
        let id = text(&prop(o, "id"));
        call(o, "setProp1", &[Value::from(id)]);
        Ok(Value::Null)
    })
}

/// `it_actually_calls_post_persist_hook_after_persist_when_in_flush_after()`.
pub fn it_actually_calls_post_persist_hook_after_persist_when_in_flush_after<
    C: GenericFactoryTestCase,
>() {
    let _test = test::<C>();

    let object = ok(flush_after(|| {
        factory::<C>()
            .after_persist(set_prop1_to_id(), 0)
            .create_object(Attributes::default())
    }));

    assert_eq!(text(&prop(&object, "id")), prop1(&object));
}

/// `it_actually_calls_post_persist_hook_after_persist_when_in_create_many()`.
pub fn it_actually_calls_post_persist_hook_after_persist_when_in_create_many<
    C: GenericFactoryTestCase,
>() {
    let _test = test::<C>();

    let objects = objects(&ok(ok(factory::<C>()
        .after_persist(set_prop1_to_id(), 0)
        .many(2))
    .create(Attributes::default())));

    assert_eq!(2, objects.len());
    for object in &objects {
        assert_eq!(text(&prop(object, "id")), prop1(object));
    }
}

/// A `beforeInstantiate()` hook that appends `suffix` to `prop1`.
fn append_to_prop1_attribute(suffix: &'static str) -> BeforeInstantiate {
    Arc::new(move |mut attributes: PhpArray, _: &str, _: &Factory| {
        let prop1 = attributes.get(&Key::from("prop1")).map_or_default(text);
        attributes.insert("prop1", Value::from(format!("{prop1}{suffix}")));
        Ok(attributes)
    })
}

/// `$object->setProp1("{$object->getProp1()}$suffix")`.
fn append_to_prop1(object: &Object, suffix: &str) {
    let prop1 = prop1(object);
    call(
        object,
        "setProp1",
        &[Value::from(format!("{prop1}{suffix}"))],
    );
}

/// `can_use_priorities_in_hooks()`.
pub fn can_use_priorities_in_hooks<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    let object = ok(factory::<C>()
        .before_instantiate(append_to_prop1_attribute("3"), 0)
        .before_instantiate(append_to_prop1_attribute("2"), 1)
        .after_instantiate(
            Arc::new(|object: &Object, _: &PhpArray, _: &Factory| {
                append_to_prop1(object, "5");
                Ok(())
            }),
            0,
        )
        .after_instantiate(
            Arc::new(|object: &Object, _: &PhpArray, _: &Factory| {
                append_to_prop1(object, "4");
                Ok(())
            }),
            1,
        )
        .after_persist(
            Arc::new(|object: &Object, _: &PhpArray, _: &Factory| {
                append_to_prop1(object, "7");
                Ok(Value::Null)
            }),
            0,
        )
        .after_persist(
            Arc::new(|object: &Object, _: &PhpArray, _: &Factory| {
                append_to_prop1(object, "6");
                Ok(Value::Null)
            }),
            1,
        )
        .create_object(Attributes::Array(php_array!["prop1" => "1"])));

    assert_eq!("1234567", prop1(&object));
    let object = ok(refresh(&object));
    assert_eq!("1234567", prop1(&object));
}

/// `it_should_not_create_proxy_for_not_persistable_objects()`.
pub fn it_should_not_create_proxy_for_not_persistable_objects<C: GenericFactoryTestCase>() {
    let _test = test::<C>();

    create::<C>(php_array![
        "date" => DateTimeImmutable::now(date_default_timezone_get()).object(),
    ]);

    // `ProxyGenerator::proxyClassNameFor(\DateTimeImmutable::class)`
    assert!(!php_reflection::class_exists("DateTimeImmutableProxy"));
}

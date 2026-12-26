//! Upstream: zenstruck/foundry tests/Integration/ORM/GenericEntityFactoryTest.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by its factories (Arc)"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Value, php_array};
use php2rs_zenstruck_foundry::factory::{AfterPersist, Attributes, Factory, FactoryDefinition};
use php2rs_zenstruck_foundry::persistence::functions::{disable_persisting, enable_persisting};
use rstest::rstest;

use crate::fixture::classes::GENERIC_ENTITY;
use crate::fixture::factories::{
    EmptyConstructorFactory, GenericEntityFactory, GenericProxyEntityFactory,
};
use crate::fixture::{assert_throws, call, s};
use crate::integration::persistence::generic_factory_test_case::{
    self as case, GenericFactoryTestCase,
};

/// `GenericEntityFactoryTest` (`use RequiresORM;`: `DATABASE_URL` is set).
struct GenericEntityFactoryTest;

impl GenericFactoryTestCase for GenericEntityFactoryTest {
    const CLASS: &'static str =
        "Zenstruck\\Foundry\\Tests\\Integration\\ORM\\GenericEntityFactoryTest";

    const MODEL_CLASS: &'static str = GENERIC_ENTITY;

    fn factory() -> Arc<dyn FactoryDefinition> {
        Arc::new(GenericEntityFactory)
    }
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
    case::it_actually_calls_post_persist_hook_after_persist_when_in_flush_after::<
        GenericEntityFactoryTest,
    >();
}

#[test]
fn it_actually_calls_post_persist_hook_after_persist_when_in_create_many() {
    case::it_actually_calls_post_persist_hook_after_persist_when_in_create_many::<
        GenericEntityFactoryTest,
    >();
}

#[test]
fn can_use_priorities_in_hooks() {
    case::can_use_priorities_in_hooks::<GenericEntityFactoryTest>();
}

#[test]
fn it_should_not_create_proxy_for_not_persistable_objects() {
    case::it_should_not_create_proxy_for_not_persistable_objects::<GenericEntityFactoryTest>();
}

#[test]
fn can_use_factory_with_empty_constructor() {
    let _test = case::test::<GenericEntityFactoryTest>();
    let factory = || -> Arc<dyn FactoryDefinition> { Arc::new(EmptyConstructorFactory) };

    case::ok(case::ok(Factory::assert(&factory())).count(0, &PhpArray::new()));
    case::ok(Factory::create_one(factory(), Attributes::default()));
    case::ok(case::ok(Factory::assert(&factory())).count(1, &PhpArray::new()));
}

#[test]
fn can_use_factory_with_empty_constructor_without_persistence() {
    let _test = case::test::<GenericEntityFactoryTest>();
    let factory = || -> Arc<dyn FactoryDefinition> { Arc::new(EmptyConstructorFactory) };

    case::ok(case::ok(Factory::assert(&factory())).count(0, &PhpArray::new()));
    case::ok(disable_persisting());
    case::ok(Factory::create_one(factory(), Attributes::default()));
    case::ok(enable_persisting());
    case::ok(case::ok(Factory::assert(&factory())).count(0, &PhpArray::new()));
}

/// `afterPersistDecideFlushProvider()`: what the callback returns after
/// `$object->setProp1('bar')` (`None`: no return).
fn decide_flush(returned: fn(&Object) -> Value) -> AfterPersist {
    Arc::new(move |object: &Object, _: &PhpArray, _: &Factory| {
        call(object, "setProp1", &[s("bar")]);
        Ok(returned(object))
    })
}

/// No return.
fn no_return(_: &Object) -> Value {
    Value::Null
}

/// `return true;`.
fn return_true(_: &Object) -> Value {
    Value::Bool(true)
}

/// `return $object;`.
fn return_object(object: &Object) -> Value {
    Value::Object(object.clone())
}

/// `return false;`.
fn return_false(_: &Object) -> Value {
    Value::Bool(false)
}

#[rstest]
#[case::no_return_will_flush(no_return, "bar")]
#[case::return_true_will_flush(return_true, "bar")]
#[case::return_something_else_than_false_will_flush(return_object, "bar")]
#[case::return_false_will_not_flush(return_false, "foo")]
fn after_persist_callback_can_decide_if_flush_is_performed_afterwards(
    #[case] returned: fn(&Object) -> Value,
    #[case] expected: &str,
) {
    let _test = case::test::<GenericEntityFactoryTest>();
    let factory: Arc<dyn FactoryDefinition> = Arc::new(GenericEntityFactory);

    case::ok(
        case::ok(Factory::new(Arc::clone(&factory), Attributes::default()))
            .after_persist(decide_flush(returned), 0)
            .create(Attributes::Array(php_array!["prop1" => "foo"])),
    );

    case::ok(
        case::ok(Factory::assert(&factory)).exists(&Value::from(php_array!["prop1" => expected])),
    );
}

#[test]
fn it_throws_when_proxy_is_used_with_symfony_8() {
    let _test = case::test::<GenericEntityFactoryTest>();
    let definition: Arc<dyn FactoryDefinition> = Arc::new(GenericProxyEntityFactory);

    assert_throws(
        Factory::create_one(definition, Attributes::default()),
        "LogicException",
        "PersistentProxyObjectFactory can no longer be used with Symfony 8",
    );
}

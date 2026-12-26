//! What the tests of the edge case entities share.
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "Doctrine's entity manager is a shared object (Arc), as PHP shares objects"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Value};
use php2rs_doctrine_orm::collection_object as collection;
use php2rs_doctrine_orm::entity_manager_interface::{EntityManagerInterface, entity_manager_of};
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_zenstruck_foundry::configuration::Configuration;
use php2rs_zenstruck_foundry::factory::{Attributes, Factory};
use php2rs_zenstruck_foundry::persistence::functions::persistent_factory;

use crate::fixture::prop;
use crate::integration::persistence::generic_factory_test_case::ok;

/// `persistent_factory($class)`.
pub fn factory(class: &str) -> Factory {
    ok(persistent_factory(class, Attributes::default()))
}

/// `$factory->create($attributes)`.
pub fn create(factory: &Factory, attributes: PhpArray) -> Object {
    ok(factory.create_object(Attributes::Array(attributes)))
}

/// `$factory->with($attributes)`.
pub fn with(factory: &Factory, attributes: PhpArray) -> Factory {
    factory.with(Attributes::Array(attributes))
}

/// `$factory->many($count)`, as an attribute.
pub fn many(factory: &Factory, count: usize) -> Value {
    ok(factory.many(count)).value()
}

/// `$factory::assert()->count($count)`.
#[track_caller]
pub fn assert_count(factory: &Factory, count: i64) {
    ok(ok(Factory::assert(factory.definition())).count(count, &PhpArray::new()));
}

/// `assertCount($count, $collection)`.
#[track_caller]
pub fn assert_collection_count(count: usize, collection: &Value) {
    assert_eq!(count, ok(run_now(collection::count(collection))));
}

/// `assertSame($expected, $actual)` of an object.
#[track_caller]
pub fn assert_same(expected: &Object, actual: &Value) {
    assert!(Value::Object(expected.clone()).identical(actual));
}

/// The int of a property.
pub fn int(object: &Object, property: &str) -> i64 {
    match prop(object, property) {
        Value::Int(int) => int,
        other => panic!("{property} is {}", other.debug_type()),
    }
}

/// `self::getContainer()->get(EntityManagerInterface::class)`.
pub fn entity_manager() -> Arc<dyn EntityManagerInterface> {
    let configuration = ok(Configuration::instance());
    ok(ok(configuration.persistence()).object_managers())
        .into_iter()
        .find_map(entity_manager_of)
        .expect("an entity manager")
}

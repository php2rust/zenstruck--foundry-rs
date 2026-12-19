//! `tests/Integration/InMemory/`: the tests marked `#[AsInMemoryTest]`.
//!
//! Upstream: none

mod doctrine_in_memory_decorator_test;
mod in_memory_attribute_on_method_test;
mod in_memory_test;
mod in_memory_using_set_up_test;

use std::sync::Arc;

use foundry::factory::{Attributes, Factory, FactoryDefinition};
use foundry::in_memory::InMemoryRepository;
use foundry::persistence::repository_decorator::RepositoryDecorator;
use foundry::services::ServiceObject;
use php_value::{Object, PhpArray, Value};
use php2rust_doctrine_orm::run_now::run_now;

use crate::fixture::objects;
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::app;
use crate::kernel::foundry_test::KernelTest;

/// `XFactory::createMany($number, $attributes)`.
fn create_many<D: FactoryDefinition + Default>(
    number: usize,
    attributes: impl Into<Attributes>,
) -> Vec<Object> {
    objects(&ok(Factory::create_many(
        Arc::new(D::default()),
        number,
        attributes.into(),
    )))
}

/// `XFactory::repository()`.
fn repository<D: FactoryDefinition + Default>() -> RepositoryDecorator {
    let definition: Arc<dyn FactoryDefinition> = Arc::new(D::default());
    ok(Factory::repository(&definition))
}

/// `self::assertCount($count, XFactory::repository())`.
#[track_caller]
fn assert_repository_count<D: FactoryDefinition + Default>(count: usize) {
    assert_eq!(count, ok(repository::<D>().count(&PhpArray::new())));
}

/// `self::assertSame($expected, $actual)` of lists of objects.
#[track_caller]
pub fn assert_same_objects(expected: &[Object], actual: &[Object]) {
    let values = |objects: &[Object]| {
        Value::Array(PhpArray::list(
            objects.iter().cloned().map(Value::Object).collect::<Vec<_>>(),
        ))
    };
    assert!(values(expected).identical(&values(actual)));
}

/// `self::getContainer()->get($class)` of an in-memory repository.
pub fn in_memory_repository(test: &KernelTest, class: &str) -> Arc<dyn InMemoryRepository> {
    ServiceObject::<dyn InMemoryRepository>::of(&test.get(class)).expect("an in-memory repository")
}

/// `$this->entityManager->getRepository($class)->count([])`.
pub fn count_in_database(test: &KernelTest, class: &str) -> i64 {
    let entity_manager = ok(app::entity_manager(&test.get(app::ENTITY_MANAGER)));
    let repository = ok(entity_manager.get_repository(class));
    ok(run_now(repository.count(&PhpArray::new())))
}

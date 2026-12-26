//! `tests/Integration/InMemory/`.
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "a repository service is shared by the container and the test (Arc)"
)]

mod doctrine_in_memory_decorator_test;
mod in_memory_attribute_on_method_test;
mod in_memory_repository_test;
mod in_memory_test;
mod in_memory_using_set_up_test;

use std::sync::Arc;

use php2rs_compatibility_tools::value::value::same_object;
use php2rs_compatibility_tools::value::{Object, PhpArray};
use php2rs_zenstruck_foundry::factory::{Factory, FactoryDefinition};
use php2rs_zenstruck_foundry::in_memory::InMemoryRepository;
use php2rs_zenstruck_foundry::persistence::repository_decorator::RepositoryDecorator;
use php2rs_zenstruck_foundry::services::ServiceObject;

use super::orm::edge_case::entity_manager;
use super::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, TestClass, Traits};

/// A test with `#[AsInMemoryTest]` of a class with `#[ResetDatabase]`.
fn in_memory_test(class: &'static str) -> KernelTest {
    KernelTest::start(&TestClass {
        in_memory: true,
        ..TestClass::new(class, Traits::ExtensionAndResetDatabase)
    })
}

/// `self::getContainer()->get($repository)`.
pub fn in_memory_repository(test: &KernelTest, repository: &str) -> Arc<dyn InMemoryRepository> {
    ServiceObject::<dyn InMemoryRepository>::of(&test.get(repository)).expect(repository)
}

/// `$factory::repository()`.
fn repository<D: FactoryDefinition + Default>() -> RepositoryDecorator {
    let definition: Arc<dyn FactoryDefinition> = Arc::new(D::default());
    ok(Factory::repository(&definition))
}

/// `self::assertCount($count, $factory::repository())`.
#[track_caller]
fn assert_repository_count<D: FactoryDefinition + Default>(count: usize) {
    assert_eq!(count, ok(repository::<D>().count(&PhpArray::new())));
}

/// `$this->entityManager->getRepository($class)->count([])`.
pub fn database_count(class: &str) -> i64 {
    let repository = ok(entity_manager().get_repository(class));
    repository.count_now(&PhpArray::new()).expect("count()")
}

/// `self::assertSame($expected, $actual)` of lists of objects.
#[track_caller]
pub fn assert_same_objects(expected: &[Object], actual: &[Object]) {
    assert_eq!(expected.len(), actual.len());
    assert!(
        expected
            .iter()
            .zip(actual)
            .all(|(expected, actual)| same_object(expected, actual)),
        "not the same objects"
    );
}

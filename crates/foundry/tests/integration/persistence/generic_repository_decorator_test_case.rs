//! `GenericRepositoryDecoratorTestCase`, which each subclass runs on its
//! persistence layer ([`GenericRepositoryDecoratorTestCase`]).
//!
//! Upstream: zenstruck/foundry tests/Integration/Persistence/GenericRepositoryDecoratorTestCase.php

use php2rs_compatibility_tools::value::value::same_object;
use php2rs_compatibility_tools::value::{Object, PhpArray, Value};
use php2rs_zenstruck_foundry::factory::{Attributes, Factory};
use php2rs_zenstruck_foundry::persistence::functions::repository;

use super::generic_factory_test_case::ok;
use crate::fixture::objects;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// What a subclass of `GenericRepositoryDecoratorTestCase` gives.
pub trait GenericRepositoryDecoratorTestCase {
    /// The test class (`static::class`).
    const CLASS: &'static str;

    /// The class of the factory (`$this->factory()::class()`).
    const MODEL_CLASS: &'static str;

    /// `$this->factory()`.
    fn factory() -> Factory;
}

/// The running test (`use Factories, ResetDatabase;`).
pub fn test<C: GenericRepositoryDecoratorTestCase>() -> KernelTest {
    KernelTest::new(C::CLASS, Traits::FactoriesAndResetDatabase)
}

/// `$this->factory()->many($count)->create()`.
fn create_many<C: GenericRepositoryDecoratorTestCase>(count: usize) -> Vec<Object> {
    objects(&ok(
        ok(C::factory().many(count)).create(Attributes::default())
    ))
}

/// `repository_proxy_is_countable_and_iterable()`.
pub fn repository_proxy_is_countable_and_iterable<C: GenericRepositoryDecoratorTestCase>() {
    let _test = test::<C>();

    create_many::<C>(4);

    let repository = ok(repository(C::MODEL_CLASS));
    assert_eq!(4, ok(repository.count(&PhpArray::new())));
    assert_eq!(4, ok(repository.get_iterator()).len());
}

/// `can_fetch_objects()`.
pub fn can_fetch_objects<C: GenericRepositoryDecoratorTestCase>() {
    let _test = test::<C>();

    create_many::<C>(2);

    let repository = ok(repository(C::MODEL_CLASS));

    let found = ok(repository.find_all());
    assert_eq!(2, found.len());
    assert!(found[0].instance_of(C::MODEL_CLASS));

    let found = ok(repository.find_by(&PhpArray::new(), None, None, None));
    assert_eq!(2, found.len());
    assert!(found[0].instance_of(C::MODEL_CLASS));
}

/// `can_call_find_with_empty_array()`.
pub fn can_call_find_with_empty_array<C: GenericRepositoryDecoratorTestCase>() {
    let _test = test::<C>();

    let object = ok(C::factory().create_object(Attributes::default()));

    let repository = ok(repository(C::MODEL_CLASS));
    let found = ok(repository.find(&Value::from(PhpArray::new()))).expect("an object");
    assert!(same_object(&object, &found));
}

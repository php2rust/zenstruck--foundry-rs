//! Upstream: zenstruck/foundry tests/Integration/Mongo/GenericDocumentRepositoryDecoratorTest.php

use php2rs_zenstruck_foundry::factory::Factory;

use crate::fixture::documents::{GENERIC_DOCUMENT, GenericDocumentFactory};
use crate::fixture::new;
use crate::integration::persistence::generic_repository_decorator_test_case::{
    self as case, GenericRepositoryDecoratorTestCase,
};

/// `GenericDocumentRepositoryDecoratorTest`.
struct GenericDocumentRepositoryDecoratorTest;

impl GenericRepositoryDecoratorTestCase for GenericDocumentRepositoryDecoratorTest {
    const CLASS: &'static str =
        "Zenstruck\\Foundry\\Tests\\Integration\\Mongo\\GenericDocumentRepositoryDecoratorTest";

    const MODEL_CLASS: &'static str = GENERIC_DOCUMENT;

    fn factory() -> Factory {
        new::<GenericDocumentFactory>()
    }
}

#[test]
fn repository_proxy_is_countable_and_iterable() {
    case::repository_proxy_is_countable_and_iterable::<GenericDocumentRepositoryDecoratorTest>();
}

#[test]
fn can_fetch_objects() {
    case::can_fetch_objects::<GenericDocumentRepositoryDecoratorTest>();
}

#[test]
fn can_call_find_with_empty_array() {
    case::can_call_find_with_empty_array::<GenericDocumentRepositoryDecoratorTest>();
}

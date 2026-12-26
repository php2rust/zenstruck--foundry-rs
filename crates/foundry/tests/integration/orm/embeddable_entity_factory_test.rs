//! Upstream: zenstruck/foundry tests/Integration/ORM/EmbeddableEntityFactoryTest.php

use crate::fixture::classes::WITH_EMBEDDABLE_ENTITY;
use crate::integration::persistence::embeddable_factory_test_case::{
    self as case, EmbeddableFactoryTestCase,
};

/// `EmbeddableEntityFactoryTest`.
struct EmbeddableEntityFactoryTest;

impl EmbeddableFactoryTestCase for EmbeddableEntityFactoryTest {
    const CLASS: &'static str =
        "Zenstruck\\Foundry\\Tests\\Integration\\ORM\\EmbeddableEntityFactoryTest";

    const WITH_EMBEDDABLE: &'static str = WITH_EMBEDDABLE_ENTITY;
}

#[test]
fn embed_one() {
    case::embed_one::<EmbeddableEntityFactoryTest>();
}

#[test]
fn can_find_using_embeddable_object() {
    case::can_find_using_embeddable_object::<EmbeddableEntityFactoryTest>();
}

#[test]
fn can_use_embeddable_as_factory_parameter() {
    case::can_use_embeddable_as_factory_parameter::<EmbeddableEntityFactoryTest>();
}

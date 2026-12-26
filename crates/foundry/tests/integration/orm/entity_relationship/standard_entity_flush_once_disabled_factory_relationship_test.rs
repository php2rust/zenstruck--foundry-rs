//! Upstream: zenstruck/foundry tests/Integration/ORM/EntityRelationship/StandardEntityFlushOnceDisabledFactoryRelationshipTest.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by its factories (Arc)"
)]

use std::sync::Arc;

use php2rs_zenstruck_foundry::factory::FactoryDefinition;

use super::entity_factory_relationship_test_case::{Case, entity_factory_relationship_tests};
use super::standard_entity_factory_relationship_test::Standard;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// `StandardEntityFlushOnceDisabledFactoryRelationshipTest`: the
/// factories of `StandardEntityFactoryRelationshipTest`, on a kernel
/// booted in the `disable_flush_once` environment.
pub struct FlushOnceDisabled;

impl Case for FlushOnceDisabled {
    const CLASS: &'static str = "Zenstruck\\Foundry\\Tests\\Integration\\ORM\\EntityRelationship\\StandardEntityFlushOnceDisabledFactoryRelationshipTest";

    fn contact() -> Arc<dyn FactoryDefinition> {
        Standard::contact()
    }

    fn category() -> Arc<dyn FactoryDefinition> {
        Standard::category()
    }

    fn tag() -> Arc<dyn FactoryDefinition> {
        Standard::tag()
    }

    fn address() -> Arc<dyn FactoryDefinition> {
        Standard::address()
    }

    /// `bootKernel(['environment' => 'disable_flush_once'] + $options)`.
    fn test() -> KernelTest {
        KernelTest::in_environment(
            Self::CLASS,
            Traits::FactoriesAndResetDatabase,
            "disable_flush_once",
        )
    }
}

entity_factory_relationship_tests!(FlushOnceDisabled);

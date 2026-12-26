//! Upstream: zenstruck/foundry tests/Integration/ORM/EntityRelationship/StandardEntityFactoryRelationshipTest.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by its factories (Arc)"
)]

use std::sync::Arc;

use php2rs_zenstruck_foundry::factory::FactoryDefinition;

use super::entity_factory_relationship_test_case::{Case, entity_factory_relationship_tests};
use crate::fixture::factories::{AddressFactory, CategoryFactory, ContactFactory, TagFactory};

/// `StandardEntityFactoryRelationshipTest`.
pub struct Standard;

impl Case for Standard {
    const CLASS: &'static str = "Zenstruck\\Foundry\\Tests\\Integration\\ORM\\EntityRelationship\\StandardEntityFactoryRelationshipTest";

    fn contact() -> Arc<dyn FactoryDefinition> {
        Arc::new(ContactFactory)
    }

    fn category() -> Arc<dyn FactoryDefinition> {
        Arc::new(CategoryFactory)
    }

    fn tag() -> Arc<dyn FactoryDefinition> {
        Arc::new(TagFactory)
    }

    fn address() -> Arc<dyn FactoryDefinition> {
        Arc::new(AddressFactory)
    }
}

entity_factory_relationship_tests!(Standard);

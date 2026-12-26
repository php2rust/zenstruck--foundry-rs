//! Port of `FactoryCandidatesClassesExtractor`.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/FactoryCandidatesClassesExtractor.php

#![expect(
    clippy::disallowed_types,
    reason = "the collaborators are shared services (Arc), as PHP shares objects"
)]

use std::sync::Arc;

use maker_bundle::RuntimeCommandException;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_orm::mapping::class_metadata::ClassMetadata as OrmClassMetadata;
use php2rs_doctrine_persistence::mapping::ClassMetadata;

use super::factory_class_map::FactoryClassMap;
use crate::persistence::persistence_manager::PersistenceManager;

/// `Zenstruck\Foundry\Maker\Factory\FactoryCandidatesClassesExtractor`.
#[derive(Debug)]
pub struct FactoryCandidatesClassesExtractor {
    persistence_manager: Option<Arc<PersistenceManager>>,
    factory_class_map: Arc<FactoryClassMap>,
}

impl FactoryCandidatesClassesExtractor {
    /// `FactoryCandidatesClassesExtractor::class`.
    pub const CLASS: &'static str =
        "Zenstruck\\Foundry\\Maker\\Factory\\FactoryCandidatesClassesExtractor";

    /// `new FactoryCandidatesClassesExtractor($persistenceManager,
    /// $factoryClassMap)`.
    #[must_use]
    pub const fn new(
        persistence_manager: Option<Arc<PersistenceManager>>,
        factory_class_map: Arc<FactoryClassMap>,
    ) -> Self {
        Self {
            persistence_manager,
            factory_class_map,
        }
    }

    /// `factoryCandidatesClasses()`.
    ///
    /// # Errors
    ///
    /// A `RuntimeCommandException` when there are none; what the mapping
    /// throws.
    pub fn factory_candidates_classes(&self) -> Result<Vec<String>, Thrown> {
        let mut choices = Vec::new();
        let mut embedded_classes = Vec::new();

        let all_metadata = self
            .persistence_manager
            .as_ref()
            .map_or_else(|| Ok(Vec::new()), |manager| manager.all_metadata())?;
        for metadata in all_metadata {
            if metadata.get_reflection_class()?.is_abstract() {
                continue;
            }

            let name = metadata.get_name();
            if !self.factory_class_map.class_has_factory(&name) {
                choices.push(name);
            }

            for class in find_embedded_classes(&*metadata) {
                if !embedded_classes.contains(&class) {
                    embedded_classes.push(class);
                }
            }
        }

        choices.append(&mut embedded_classes);
        choices.sort();

        if choices.is_empty() {
            return Err(RuntimeCommandException::thrown(
                "No entities or documents found, or none left to make factories for.",
            ));
        }

        Ok(choices)
    }
}

/// `findEmbeddedClasses($metadata)`.
///
/// - Doctrine ORM embedded objects does NOT have metadata classes, so we have to find all embedded classes inside entities
/// - Doctrine ODM embedded objects HAVE metadata classes, so they are already returned by `factoryCandidatesClasses()`
fn find_embedded_classes(metadata: &dyn ClassMetadata) -> Vec<String> {
    metadata
        .downcast_ref::<OrmClassMetadata>()
        .map_or_else(Vec::new, |metadata| {
            metadata
                .read()
                .embedded_classes
                .values()
                .map(|mapping| mapping.class.clone())
                .collect()
        })
}

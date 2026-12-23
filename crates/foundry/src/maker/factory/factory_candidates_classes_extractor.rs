//! Port of `FactoryCandidatesClassesExtractor`: the mapped classes that
//! have no factory yet, which `make:factory` offers.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/FactoryCandidatesClassesExtractor.php

#![expect(
    clippy::disallowed_types,
    reason = "the extractor shares services with the container (Arc), as PHP shares objects"
)]

use std::sync::Arc;

use maker_bundle::RuntimeCommandException;
use php_value::Thrown;
use php2rust_doctrine_orm::mapping::class_metadata::ClassMetadata as OrmClassMetadata;
use php2rust_doctrine_persistence::mapping::ClassMetadata;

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
    /// A `RuntimeCommandException` when there is none, or what the mapping
    /// throws.
    pub fn factory_candidates_classes(&self) -> Result<Vec<String>, Thrown> {
        let mut choices = Vec::new();

        let mut embedded_classes: Vec<String> = Vec::new();

        let all_metadata = match &self.persistence_manager {
            Some(persistence_manager) => persistence_manager.all_metadata()?,
            None => Vec::new(),
        };
        for metadata in all_metadata {
            if metadata.get_reflection_class()?.is_abstract() {
                continue;
            }

            let name = metadata.get_name();
            if !self.factory_class_map.class_has_factory(&name) {
                choices.push(name);
            }

            // array_unique(array_merge(...))
            for class in find_embedded_classes(&*metadata) {
                if !embedded_classes.contains(&class) {
                    embedded_classes.push(class);
                }
            }
        }

        choices.extend(embedded_classes);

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
fn find_embedded_classes(metadata: &dyn ClassMetadata) -> Vec<String> {
    // - Doctrine ORM embedded objects does NOT have metadata classes, so we have to find all embedded classes inside entities
    // - Doctrine ODM embedded objects HAVE metadata classes, so they are already returned by factoryCandidatesClasses()
    metadata
        .downcast_ref::<OrmClassMetadata>()
        .map(|metadata| {
            metadata
                .read()
                .embedded_classes
                .values()
                .map(|embedded| embedded.class.clone())
                .collect()
        })
        .unwrap_or_default()
}

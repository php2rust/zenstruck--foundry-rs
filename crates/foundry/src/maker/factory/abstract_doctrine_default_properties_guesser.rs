//! Port of `AbstractDoctrineDefaultPropertiesGuesser`: the mapping of the
//! class a factory is generated for.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/AbstractDoctrineDefaultPropertiesGuesser.php

#![expect(
    clippy::disallowed_types,
    reason = "the guessers share the persistence manager and the metadata (Arc), as PHP shares objects"
)]

use std::ops::Deref;
use std::sync::Arc;

use php_value::Thrown;
use php2rust_doctrine_persistence::mapping::ClassMetadata;

use super::abstract_default_property_guesser::AbstractDefaultPropertyGuesser;
use super::factory_class_map::FactoryClassMap;
use super::factory_generator::FactoryGenerator;
use super::make_factory_data::MakeFactoryData;
use crate::exception::NO_PERSISTENCE_STRATEGY;
use crate::persistence::persistence_manager::PersistenceManager;

/// `Zenstruck\Foundry\Maker\Factory\AbstractDoctrineDefaultPropertiesGuesser`:
/// the part a guesser holds.
#[derive(Debug)]
pub struct AbstractDoctrineDefaultPropertiesGuesser {
    parent: AbstractDefaultPropertyGuesser,
    persistence_manager: Arc<PersistenceManager>,
}

impl AbstractDoctrineDefaultPropertiesGuesser {
    /// `new AbstractDoctrineDefaultPropertiesGuesser($persistenceManager,
    /// $factoryClassMap, $factoryGenerator)`.
    #[must_use]
    pub const fn new(
        persistence_manager: Arc<PersistenceManager>,
        factory_class_map: Arc<FactoryClassMap>,
        factory_generator: Arc<FactoryGenerator>,
    ) -> Self {
        Self {
            parent: AbstractDefaultPropertyGuesser::new(factory_class_map, factory_generator),
            persistence_manager,
        }
    }

    /// `getClassMetadata($makeFactoryData)`.
    ///
    /// # Errors
    ///
    /// `NoPersistenceStrategy`, or what the mapping throws.
    pub fn get_class_metadata(
        &self,
        make_factory_data: &MakeFactoryData,
    ) -> Result<Arc<dyn ClassMetadata>, Thrown> {
        self.persistence_manager
            .metadata_for(make_factory_data.get_object_fully_qualified_class_name())
    }

    /// `supports($makeFactoryData)` of the ORM and ODM guessers: whether the
    /// metadata is a `T`.
    ///
    /// # Errors
    ///
    /// What the mapping throws.
    pub fn has_metadata<T: ClassMetadata>(
        &self,
        make_factory_data: &MakeFactoryData,
    ) -> Result<bool, Thrown> {
        match self.get_class_metadata(make_factory_data) {
            Ok(metadata) => Ok(metadata.downcast_ref::<T>().is_some()),
            Err(e) if e.class == NO_PERSISTENCE_STRATEGY => Ok(false),
            Err(e) => Err(e),
        }
    }
}

impl Deref for AbstractDoctrineDefaultPropertiesGuesser {
    type Target = AbstractDefaultPropertyGuesser;

    fn deref(&self) -> &Self::Target {
        &self.parent
    }
}

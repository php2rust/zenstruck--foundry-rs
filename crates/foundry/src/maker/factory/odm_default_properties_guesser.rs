//! Port of `ODMDefaultPropertiesGuesser`: the factories of a document's
//! embedded documents.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/ODMDefaultPropertiesGuesser.php

#![expect(
    clippy::disallowed_types,
    reason = "the guessers share the persistence manager and the generator (Arc), as PHP shares objects"
)]

use std::result::Result as StdResult;
use std::sync::Arc;

use php_value::{Key, PhpArray, Thrown, Value};
use php2rust_doctrine_mongodb_odm::mapping::class_metadata::{
    ClassMetadata as OdmClassMetadata, MANY,
};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::style::symfony_style::SymfonyStyle;

use super::abstract_doctrine_default_properties_guesser::AbstractDoctrineDefaultPropertiesGuesser;
use super::default_properties_guesser::DefaultPropertiesGuesser;
use super::factory_class_map::FactoryClassMap;
use super::factory_generator::FactoryGenerator;
use super::make_factory_data::MakeFactoryData;
use super::make_factory_query::MakeFactoryQuery;
use crate::persistence::persistence_manager::PersistenceManager;

/// `Zenstruck\Foundry\Maker\Factory\ODMDefaultPropertiesGuesser`.
#[derive(Debug)]
pub struct OdmDefaultPropertiesGuesser(AbstractDoctrineDefaultPropertiesGuesser);

impl OdmDefaultPropertiesGuesser {
    /// `ODMDefaultPropertiesGuesser::class`.
    pub const CLASS: &'static str =
        "Zenstruck\\Foundry\\Maker\\Factory\\ODMDefaultPropertiesGuesser";

    /// `new ODMDefaultPropertiesGuesser($persistenceManager,
    /// $factoryClassMap, $factoryGenerator)`.
    #[must_use]
    pub const fn new(
        persistence_manager: Arc<PersistenceManager>,
        factory_class_map: Arc<FactoryClassMap>,
        factory_generator: Arc<FactoryGenerator>,
    ) -> Self {
        Self(AbstractDoctrineDefaultPropertiesGuesser::new(
            persistence_manager,
            factory_class_map,
            factory_generator,
        ))
    }
}

/// `$item[$key]` as a string, empty when it is not set.
fn string(item: &PhpArray, key: &str) -> String {
    item.get(&Key::from(key))
        .and_then(Value::to_php_string)
        .map_or_else(String::new, |value| value.to_string_lossy().into_owned())
}

fn is_truthy(item: &PhpArray, key: &str) -> bool {
    item.get(&Key::from(key)).is_some_and(Value::is_truthy)
}

impl DefaultPropertiesGuesser for OdmDefaultPropertiesGuesser {
    fn guess(
        &self,
        io: &mut SymfonyStyle<'_>,
        make_factory_data: &mut MakeFactoryData,
        make_factory_query: &MakeFactoryQuery<'_>,
    ) -> Result<()> {
        let metadata = self
            .0
            .get_class_metadata(make_factory_data)
            .map_err(ConsoleError::Thrown)?;

        let Some(metadata) = metadata.downcast_ref::<OdmClassMetadata>() else {
            return Err(ConsoleError::Thrown(Thrown::new(
                "InvalidArgumentException",
                format!(
                    "\"{}\" is not a valid ODM class.",
                    make_factory_data.get_object_fully_qualified_class_name()
                ),
                0,
            )));
        };

        for (_, item) in metadata.association_mappings() {
            if !is_truthy(&item, "embedded") || !is_truthy(&item, "targetDocument") {
                // foundry does not support ODM references
                continue;
            }

            let is_multiple = string(&item, "type") == MANY;
            if is_multiple {
                continue;
            }

            if !make_factory_query.is_all_fields() && is_truthy(&item, "nullable") {
                continue;
            }

            self.0.add_default_value_using_factory(
                io,
                make_factory_data,
                make_factory_query,
                &string(&item, "fieldName"),
                &string(&item, "targetDocument"),
            )?;
        }
        Ok(())
    }

    fn supports(&self, make_factory_data: &MakeFactoryData) -> StdResult<bool, Thrown> {
        self.0.has_metadata::<OdmClassMetadata>(make_factory_data)
    }
}

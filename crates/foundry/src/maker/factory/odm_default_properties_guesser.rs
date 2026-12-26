//! Port of `ODMDefaultPropertiesGuesser`.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/ODMDefaultPropertiesGuesser.php

#![expect(
    clippy::disallowed_types,
    reason = "the persistence manager is a shared service (Arc), as PHP shares objects"
)]

use std::result::Result as StdResult;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};
use php2rs_doctrine_mongodb_odm::mapping::class_metadata::{ClassMetadata, MANY};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::style::symfony_style::SymfonyStyle;

use super::default_properties_guesser::{
    AbstractDefaultPropertyGuesser, DefaultPropertiesGuesser, get_class_metadata,
    has_class_metadata,
};
use super::make_factory_data::MakeFactoryData;
use super::make_factory_query::MakeFactoryQuery;
use crate::maker::text;
use crate::persistence::persistence_manager::PersistenceManager;

/// `Zenstruck\Foundry\Maker\Factory\ODMDefaultPropertiesGuesser`.
#[derive(Debug)]
pub struct OdmDefaultPropertiesGuesser {
    persistence_manager: Arc<PersistenceManager>,
    parent: AbstractDefaultPropertyGuesser,
}

impl OdmDefaultPropertiesGuesser {
    /// `ODMDefaultPropertiesGuesser::class`.
    pub const CLASS: &'static str =
        "Zenstruck\\Foundry\\Maker\\Factory\\ODMDefaultPropertiesGuesser";

    /// `new ODMDefaultPropertiesGuesser($persistenceManager,
    /// $factoryClassMap, $factoryGenerator)`.
    #[must_use]
    pub const fn new(
        persistence_manager: Arc<PersistenceManager>,
        parent: AbstractDefaultPropertyGuesser,
    ) -> Self {
        Self {
            persistence_manager,
            parent,
        }
    }
}

impl DefaultPropertiesGuesser for OdmDefaultPropertiesGuesser {
    fn guess(
        &self,
        io: &mut SymfonyStyle<'_>,
        make_factory_data: &mut MakeFactoryData,
        make_factory_query: &MakeFactoryQuery<'_>,
    ) -> Result<()> {
        let metadata = get_class_metadata(&self.persistence_manager, make_factory_data)
            .map_err(ConsoleError::Thrown)?;
        let Some(metadata) = metadata.downcast_ref::<ClassMetadata>() else {
            return Err(ConsoleError::Thrown(Thrown::new(
                "InvalidArgumentException",
                format!(
                    "\"{}\" is not a valid ODM class.",
                    make_factory_data.get_object_fully_qualified_class_name()
                ),
                0,
            )));
        };

        let associations = metadata.read().association_mappings.clone();
        for (_, item) in associations {
            let target_document = get(&item, "targetDocument");
            if !get(&item, "embedded").is_truthy() || !target_document.is_truthy() {
                // foundry does not support ODM references
                continue;
            }

            if text(&get(&item, "type")).as_deref() == Some(MANY) {
                continue;
            }

            if !make_factory_query.is_all_fields() && get(&item, "nullable").is_truthy() {
                continue;
            }

            self.parent.add_default_value_using_factory(
                io,
                make_factory_data,
                make_factory_query,
                &text(&get(&item, "fieldName")).unwrap_or_default(),
                &text(&target_document).unwrap_or_default(),
            )?;
        }
        Ok(())
    }

    fn supports(&self, make_factory_data: &MakeFactoryData) -> StdResult<bool, Thrown> {
        has_class_metadata::<ClassMetadata>(&self.persistence_manager, make_factory_data)
    }
}

/// `$item[$key] ?? null`.
fn get(item: &PhpArray, key: &str) -> Value {
    item.get(&Key::from(key)).cloned().unwrap_or_default()
}

//! Port of `ORMDefaultPropertiesGuesser`.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/ORMDefaultPropertiesGuesser.php

#![expect(
    clippy::disallowed_types,
    reason = "the persistence manager is a shared service (Arc), as PHP shares objects"
)]

use std::result::Result as StdResult;
use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_compatibility_tools::value::reflection::Type;
use php2rs_doctrine_orm::mapping::class_metadata::ClassMetadata;
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::style::symfony_style::SymfonyStyle;

use super::default_properties_guesser::{
    AbstractDefaultPropertyGuesser, DefaultPropertiesGuesser, get_class_metadata,
    has_class_metadata,
};
use super::make_factory_data::MakeFactoryData;
use super::make_factory_query::MakeFactoryQuery;
use crate::persistence::persistence_manager::PersistenceManager;

/// `Zenstruck\Foundry\Maker\Factory\ORMDefaultPropertiesGuesser`.
#[derive(Debug)]
pub struct OrmDefaultPropertiesGuesser {
    persistence_manager: Arc<PersistenceManager>,
    parent: AbstractDefaultPropertyGuesser,
}

impl OrmDefaultPropertiesGuesser {
    /// `ORMDefaultPropertiesGuesser::class`.
    pub const CLASS: &'static str =
        "Zenstruck\\Foundry\\Maker\\Factory\\ORMDefaultPropertiesGuesser";

    /// `new ORMDefaultPropertiesGuesser($persistenceManager,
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

impl DefaultPropertiesGuesser for OrmDefaultPropertiesGuesser {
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
                    "\"{}\" is not a valid ORM class.",
                    make_factory_data.get_object_fully_qualified_class_name()
                ),
                0,
            )));
        };

        let mut fields = Vec::new();
        {
            let metadata = metadata.read();
            // guessDefaultValueForORMAssociativeFields()
            for item in metadata.association_mappings.values() {
                if !item.is_to_one() {
                    // we don't want to add defaults for X-To-Many relationships
                    continue;
                }

                if item
                    .join_columns
                    .first()
                    .and_then(|column| column.nullable)
                    .unwrap_or(true)
                {
                    continue;
                }

                fields.push((item.field_name.clone(), item.target_entity.clone()));
            }

            // guessDefaultValueForEmbedded()
            for (field_name, item) in metadata.embedded_classes.iter() {
                if field_name.contains('.') {
                    // embeddable nested in another embeddable: the factory of the parent embeddable handles it
                    continue;
                }

                let is_nullable = property_allows_null(make_factory_data, field_name)
                    .map_err(ConsoleError::Thrown)?;

                if !make_factory_query.is_all_fields() && is_nullable {
                    continue;
                }

                fields.push((field_name.to_owned(), item.class.clone()));
            }
        }

        for (field_name, class) in fields {
            self.parent.add_default_value_using_factory(
                io,
                make_factory_data,
                make_factory_query,
                &field_name,
                &class,
            )?;
        }
        Ok(())
    }

    fn supports(&self, make_factory_data: &MakeFactoryData) -> StdResult<bool, Thrown> {
        has_class_metadata::<ClassMetadata>(&self.persistence_manager, make_factory_data)
    }
}

/// `$makeFactoryData->getObject()->getProperty($fieldName)->getType()?->allowsNull() ?? true`.
fn property_allows_null(
    make_factory_data: &MakeFactoryData,
    field_name: &str,
) -> StdResult<bool, Thrown> {
    let class = &make_factory_data.get_object().info;
    let property = class.get_property(field_name).ok_or_else(|| {
        Thrown::new(
            "ReflectionException",
            format!("Property {}::${field_name} does not exist", class.name),
            0,
        )
    })?;
    Ok(property.ty.as_ref().is_none_or(Type::allows_null))
}

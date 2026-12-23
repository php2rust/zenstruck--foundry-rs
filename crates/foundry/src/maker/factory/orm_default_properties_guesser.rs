//! Port of `ORMDefaultPropertiesGuesser`: the factories of an entity's
//! to-one associations and embeddables.
//!
//! `LegacyORMDefaultPropertiesGuesser`, for doctrine/orm 2, is not ported.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/ORMDefaultPropertiesGuesser.php

#![expect(
    clippy::disallowed_types,
    reason = "the guessers share the persistence manager and the generator (Arc), as PHP shares objects"
)]

use std::result::Result as StdResult;
use std::sync::Arc;

use php_value::Thrown;
use php_value::reflection::Type;
use php2rust_doctrine_orm::mapping::class_metadata::{
    ClassMetadata as OrmClassMetadata, ClassMetadataInfo,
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

/// `Zenstruck\Foundry\Maker\Factory\ORMDefaultPropertiesGuesser`.
#[derive(Debug)]
pub struct OrmDefaultPropertiesGuesser(AbstractDoctrineDefaultPropertiesGuesser);

impl OrmDefaultPropertiesGuesser {
    /// `ORMDefaultPropertiesGuesser::class`.
    pub const CLASS: &'static str =
        "Zenstruck\\Foundry\\Maker\\Factory\\ORMDefaultPropertiesGuesser";

    /// `new ORMDefaultPropertiesGuesser($persistenceManager,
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

/// `guessDefaultValueForORMAssociativeFields()`: the fields and target
/// classes of the associations that need a value.
fn associative_fields(metadata: &ClassMetadataInfo) -> Vec<(String, String)> {
    metadata
        .association_mappings
        .values()
        // we don't want to add defaults for X-To-Many relationships
        .filter(|item| item.is_to_one())
        .filter(|item| {
            let nullable = item
                .join_columns
                .first()
                .and_then(|join_column| join_column.nullable);
            !nullable.unwrap_or(true)
        })
        .map(|item| (item.field_name.clone(), item.target_entity.clone()))
        .collect()
}

/// `guessDefaultValueForEmbedded()`: the fields and classes of the
/// embeddables that need a value.
fn embedded(
    metadata: &ClassMetadataInfo,
    make_factory_data: &MakeFactoryData,
    all_fields: bool,
) -> StdResult<Vec<(String, String)>, Thrown> {
    let object = make_factory_data.get_object();
    let mut embedded = Vec::new();
    for (field_name, item) in metadata.embedded_classes.iter() {
        if field_name.contains('.') {
            // embeddable nested in another embeddable: the factory of the parent embeddable handles it
            continue;
        }

        let is_nullable = object
            .info
            .get_property(field_name)
            .ok_or_else(|| {
                Thrown::new(
                    "ReflectionException",
                    format!("Property {}::${field_name} does not exist", object.info.name),
                    0,
                )
            })?
            .ty
            .as_ref()
            .is_none_or(Type::allows_null);

        if !all_fields && is_nullable {
            continue;
        }

        embedded.push((field_name.to_owned(), item.class.clone()));
    }
    Ok(embedded)
}

impl DefaultPropertiesGuesser for OrmDefaultPropertiesGuesser {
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

        let Some(metadata) = metadata.downcast_ref::<OrmClassMetadata>() else {
            return Err(ConsoleError::Thrown(Thrown::new(
                "InvalidArgumentException",
                format!(
                    "\"{}\" is not a valid ORM class.",
                    make_factory_data.get_object_fully_qualified_class_name()
                ),
                0,
            )));
        };

        // the mapping is not kept locked while the other factories are generated
        let associative_fields = associative_fields(&metadata.read());
        for (field_name, class) in associative_fields {
            self.0.add_default_value_using_factory(
                io,
                make_factory_data,
                make_factory_query,
                &field_name,
                &class,
            )?;
        }

        let embedded = embedded(
            &metadata.read(),
            make_factory_data,
            make_factory_query.is_all_fields(),
        )
        .map_err(ConsoleError::Thrown)?;
        for (field_name, class) in embedded {
            self.0.add_default_value_using_factory(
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
        self.0.has_metadata::<OrmClassMetadata>(make_factory_data)
    }
}

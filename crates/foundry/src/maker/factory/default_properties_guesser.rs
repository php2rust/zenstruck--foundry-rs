//! Port of `DefaultPropertiesGuesser`, with what the guessers inherit
//! from `AbstractDefaultPropertyGuesser` and
//! `AbstractDoctrineDefaultPropertiesGuesser`.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/DefaultPropertiesGuesser.php src/Maker/Factory/AbstractDefaultPropertyGuesser.php src/Maker/Factory/AbstractDoctrineDefaultPropertiesGuesser.php

#![expect(
    clippy::disallowed_types,
    reason = "the collaborators are shared services (Arc), as PHP shares objects"
)]

use std::result::Result as StdResult;
use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_persistence::mapping::ClassMetadata;
use php2rs_doctrine_persistence::php_reflection;
use symfony_console::exception::Result;
use symfony_console::style::symfony_style::SymfonyStyle;
use symfony_type_info::class_table;

use super::factory_class_map::FactoryClassMap;
use super::factory_generator::FactoryGenerator;
use super::make_factory_data::{DefaultValue, MakeFactoryData};
use super::make_factory_query::MakeFactoryQuery;
use super::template::lcfirst;
use crate::exception::NO_PERSISTENCE_STRATEGY;
use crate::maker::short_class_name;
use crate::persistence::persistence_manager::PersistenceManager;

/// `Zenstruck\Foundry\Maker\Factory\DefaultPropertiesGuesser`.
pub trait DefaultPropertiesGuesser: Send + Sync {
    /// `$guesser($io, $makeFactoryData, $makeFactoryQuery)`.
    ///
    /// # Errors
    ///
    /// What the mapping, a question or a nested factory throws.
    fn guess(
        &self,
        io: &mut SymfonyStyle<'_>,
        make_factory_data: &mut MakeFactoryData,
        make_factory_query: &MakeFactoryQuery<'_>,
    ) -> Result<()>;

    /// `supports($makeFactoryData)`.
    ///
    /// # Errors
    ///
    /// What the mapping throws.
    fn supports(&self, make_factory_data: &MakeFactoryData) -> StdResult<bool, Thrown>;
}

/// `Zenstruck\Foundry\Maker\Factory\AbstractDefaultPropertyGuesser`.
#[derive(Debug, Clone)]
pub struct AbstractDefaultPropertyGuesser {
    factory_class_map: Arc<FactoryClassMap>,
    factory_generator: Arc<FactoryGenerator>,
}

impl AbstractDefaultPropertyGuesser {
    /// `new AbstractDefaultPropertyGuesser($factoryClassMap,
    /// $factoryGenerator)`.
    #[must_use]
    pub const fn new(
        factory_class_map: Arc<FactoryClassMap>,
        factory_generator: Arc<FactoryGenerator>,
    ) -> Self {
        Self {
            factory_class_map,
            factory_generator,
        }
    }

    /// `addDefaultValueUsingFactory($io, $makeFactoryData,
    /// $makeFactoryQuery, $fieldName, $fieldClass)`.
    pub(super) fn add_default_value_using_factory(
        &self,
        io: &mut SymfonyStyle<'_>,
        make_factory_data: &mut MakeFactoryData,
        make_factory_query: &MakeFactoryQuery<'_>,
        field_name: &str,
        field_class: &str,
    ) -> Result<()> {
        let property_name = lcfirst(field_name);
        let factory_class = if let Some(factory_class) =
            self.factory_class_map.get_factory_for_class(field_class)
        {
            factory_class
        } else if make_factory_query.generate_all_factories()
            || io.confirm(
                &format!(
                    "A factory for class \"{field_class}\" is missing for field {}::${field_name}. Do you want to create it?",
                    make_factory_data.get_object_short_name()
                ),
                true,
            )?
        {
            self.factory_generator
                .generate_factory(io, &make_factory_query.with_class(field_class))?
        } else {
            make_factory_data.add_default_property(
                &property_name,
                &format!("null, // TODO add {field_class} type manually"),
                DefaultValue::default(),
            );

            return Ok(());
        };

        make_factory_data.add_use(&factory_class);

        make_factory_data.add_default_property(
            &property_name,
            &format!("{}::new(),", short_class_name(&factory_class)),
            DefaultValue::default(),
        );
        Ok(())
    }
}

/// `getClassMetadata($makeFactoryData)` of
/// `AbstractDoctrineDefaultPropertiesGuesser`.
pub(super) fn get_class_metadata(
    persistence_manager: &PersistenceManager,
    make_factory_data: &MakeFactoryData,
) -> StdResult<Arc<dyn ClassMetadata>, Thrown> {
    persistence_manager.metadata_for(make_factory_data.get_object_fully_qualified_class_name())
}

/// Whether the class has a metadata of type `T`: false when no
/// persistence strategy supports it.
pub(super) fn has_class_metadata<T: ClassMetadata>(
    persistence_manager: &PersistenceManager,
    make_factory_data: &MakeFactoryData,
) -> StdResult<bool, Thrown> {
    let class = make_factory_data.get_object_fully_qualified_class_name();
    Ok(persistence_manager_metadata(persistence_manager, class)?
        .is_some_and(|metadata| metadata.downcast_ref::<T>().is_some()))
}

/// The metadata of `class`, or `None` when no persistence strategy
/// supports it.
///
/// Rust only: a class that the application declared for the maker
/// commands (`class_table`), but not for Doctrine, has no metadata.
pub(super) fn persistence_manager_metadata(
    persistence_manager: &PersistenceManager,
    class: &str,
) -> StdResult<Option<Arc<dyn ClassMetadata>>, Thrown> {
    match persistence_manager.metadata_for(class) {
        Ok(metadata) => Ok(Some(metadata)),
        Err(e) if e.class == NO_PERSISTENCE_STRATEGY => Ok(None),
        Err(e)
            if e.class == "ReflectionException"
                && !php_reflection::class_exists(class)
                && class_table::class_exists(class) =>
        {
            Ok(None)
        }
        Err(e) => Err(e),
    }
}

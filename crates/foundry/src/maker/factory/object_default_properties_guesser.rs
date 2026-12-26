//! Port of `ObjectDefaultPropertiesGuesser`.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/ObjectDefaultPropertiesGuesser.php

use std::result::Result as StdResult;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_compatibility_tools::value::reflection::{ParameterInfo, PropertyInfo};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::style::symfony_style::SymfonyStyle;
use symfony_type_info::class_table;

use super::default_properties_guesser::{AbstractDefaultPropertyGuesser, DefaultPropertiesGuesser};
use super::faker_formatter_guesser;
use super::make_factory_data::{DefaultValue, MakeFactoryData, enum_exists};
use super::make_factory_query::MakeFactoryQuery;

/// `Zenstruck\Foundry\Maker\Factory\ObjectDefaultPropertiesGuesser`.
#[derive(Debug)]
pub struct ObjectDefaultPropertiesGuesser(AbstractDefaultPropertyGuesser);

impl ObjectDefaultPropertiesGuesser {
    /// `ObjectDefaultPropertiesGuesser::class`.
    pub const CLASS: &'static str =
        "Zenstruck\\Foundry\\Maker\\Factory\\ObjectDefaultPropertiesGuesser";

    /// `new ObjectDefaultPropertiesGuesser($factoryClassMap,
    /// $factoryGenerator)`.
    #[must_use]
    pub const fn new(parent: AbstractDefaultPropertyGuesser) -> Self {
        Self(parent)
    }
}

/// `DEFAULTS_FOR_NOT_PERSISTED[$type] ?? null`.
fn default_for_not_persisted(type_name: &str) -> Option<&'static str> {
    Some(match type_name {
        "array" => "[],",
        "string" => "self::faker()->sentence(),",
        "int" => "self::faker()->randomNumber(),",
        "float" => "self::faker()->randomFloat(),",
        "bool" => "self::faker()->boolean(),",
        "DateTime" => "self::faker()->dateTime(),",
        "DateTimeImmutable" => "\\DateTimeImmutable::createFromMutable(self::faker()->dateTime()),",
        _ => return None,
    })
}

impl DefaultPropertiesGuesser for ObjectDefaultPropertiesGuesser {
    fn guess(
        &self,
        io: &mut SymfonyStyle<'_>,
        make_factory_data: &mut MakeFactoryData,
        make_factory_query: &MakeFactoryQuery<'_>,
    ) -> Result<()> {
        let properties = make_factory_data.get_object().info.properties.clone();
        for property in &properties {
            if !should_add_property_to_factory(make_factory_query, property) {
                continue;
            }

            let name = property.name.as_str();
            let type_name = property_type(property).unwrap_or_default();
            let value = DefaultValue {
                nullable: make_factory_data
                    .accepts_null(name)
                    .map_err(ConsoleError::Thrown)?,
                unique: false,
            };

            if enum_exists(&type_name) {
                make_factory_data
                    .add_enum_default_property(name, &type_name, false, value)
                    .map_err(ConsoleError::Thrown)?;

                continue;
            }

            if class_table::class_exists(&type_name)
                && !class_table::is_a(&type_name, "DateTimeInterface")
            {
                self.0.add_default_value_using_factory(
                    io,
                    make_factory_data,
                    make_factory_query,
                    name,
                    &type_name,
                )?;

                continue;
            }

            let code = faker_formatter_guesser::guess(name, &type_name, None)
                .or_else(|| default_for_not_persisted(&type_name).map(str::to_owned))
                .unwrap_or_else(|| {
                    let separator = if type_name.is_empty() { "" } else { " " };
                    format!("null, // TODO add {type_name}{separator}value manually")
                });

            make_factory_data.add_default_property(name, &code, value);
        }
        Ok(())
    }

    fn supports(&self, make_factory_data: &MakeFactoryData) -> StdResult<bool, Thrown> {
        Ok(!make_factory_data.is_persisted())
    }
}

fn should_add_property_to_factory(
    make_factory_query: &MakeFactoryQuery<'_>,
    property: &PropertyInfo,
) -> bool {
    // if option "--all-fields" was passed
    if make_factory_query.is_all_fields() {
        return true;
    }

    // if property is inside constructor, check if it has a default value
    if let Some(constructor_parameter) = constructor_parameter_for_property(property) {
        return constructor_parameter.default.is_none();
    }

    // if the property has a default value, we should not add it to the factory
    // if property has type, we need to add it to the factory (an untyped
    // property without a default value is null)
    property.default.is_none() && property.ty.is_some()
}

/// `getPropertyType($property)`: the name of the property's type, or of
/// the constructor parameter's for an untyped one.
fn property_type(property: &PropertyInfo) -> Option<String> {
    property
        .ty
        .clone()
        .or_else(|| constructor_parameter_for_property(property)?.ty)
        .and_then(|ty| ty.name().map(str::to_owned))
}

fn constructor_parameter_for_property(property: &PropertyInfo) -> Option<ParameterInfo> {
    let declaring_class = class_table::get(&property.class)?;
    declaring_class
        .info
        .constructor()?
        .parameters
        .iter()
        .find(|parameter| parameter.name == property.name)
        .cloned()
}

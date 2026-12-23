//! Port of `ObjectDefaultPropertiesGuesser`: default values for the
//! properties of an object that is not persisted, by their PHP type.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/ObjectDefaultPropertiesGuesser.php

#![expect(
    clippy::disallowed_types,
    reason = "the guessers share the class map and the generator (Arc), as PHP shares objects"
)]

use std::result::Result as StdResult;
use std::sync::Arc;

use php_value::Thrown;
use php_value::reflection::{ParameterInfo, ParameterKind, PropertyInfo, Type};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::style::symfony_style::SymfonyStyle;

use super::abstract_default_property_guesser::AbstractDefaultPropertyGuesser;
use super::default_properties_guesser::DefaultPropertiesGuesser;
use super::factory_class_map::FactoryClassMap;
use super::factory_generator::FactoryGenerator;
use super::make_factory_data::{EnumValues, MakeFactoryData};
use super::make_factory_query::MakeFactoryQuery;
use crate::maker::classes::Classes;

const DEFAULTS_FOR_NOT_PERSISTED: [(&str, &str); 7] = [
    ("array", "[],"),
    ("string", "self::faker()->sentence(),"),
    ("int", "self::faker()->randomNumber(),"),
    ("float", "self::faker()->randomFloat(),"),
    ("bool", "self::faker()->boolean(),"),
    ("DateTime", "self::faker()->dateTime(),"),
    (
        "DateTimeImmutable",
        "\\DateTimeImmutable::createFromMutable(self::faker()->dateTime()),",
    ),
];

/// `Zenstruck\Foundry\Maker\Factory\ObjectDefaultPropertiesGuesser`.
#[derive(Debug)]
pub struct ObjectDefaultPropertiesGuesser {
    parent: AbstractDefaultPropertyGuesser,
    classes: Classes,
}

impl ObjectDefaultPropertiesGuesser {
    /// `ObjectDefaultPropertiesGuesser::class`.
    pub const CLASS: &'static str =
        "Zenstruck\\Foundry\\Maker\\Factory\\ObjectDefaultPropertiesGuesser";

    /// `new ObjectDefaultPropertiesGuesser($factoryClassMap,
    /// $factoryGenerator)`.
    #[must_use]
    pub const fn new(
        classes: Classes,
        factory_class_map: Arc<FactoryClassMap>,
        factory_generator: Arc<FactoryGenerator>,
    ) -> Self {
        Self {
            parent: AbstractDefaultPropertyGuesser::new(factory_class_map, factory_generator),
            classes,
        }
    }

    /// `shouldAddPropertyToFactory($makeFactoryQuery, $property)`.
    fn should_add_property_to_factory(
        &self,
        make_factory_query: &MakeFactoryQuery<'_>,
        property: &PropertyInfo,
    ) -> bool {
        // if option "--all-fields" was passed
        if make_factory_query.is_all_fields() {
            return true;
        }

        // if property is inside constructor, check if it has a default value
        if let Some(constructor_parameter) = self.get_constructor_parameter_for_property(property) {
            return constructor_parameter.kind != ParameterKind::Optional;
        }

        // if the property has a default value, we should not add it to the factory
        if property.default.is_some() {
            return false;
        }

        // if property has type, we need to add it to the factory
        property.ty.is_some()
    }

    /// `getPropertyType($property)`.
    fn get_property_type(&self, property: &PropertyInfo) -> Option<String> {
        property
            .ty
            .clone()
            .or_else(|| {
                self.get_constructor_parameter_for_property(property)
                    .and_then(|parameter| parameter.ty)
            })
            .as_ref()
            .and_then(Type::name)
            .map(str::to_owned)
    }

    /// `getConstructorParameterForProperty($property)`.
    fn get_constructor_parameter_for_property(
        &self,
        property: &PropertyInfo,
    ) -> Option<ParameterInfo> {
        self.classes
            .reflection_class(&property.class)?
            .info
            .constructor()?
            .parameters
            .iter()
            .find(|parameter| parameter.name == property.name)
            .cloned()
    }
}

impl DefaultPropertiesGuesser for ObjectDefaultPropertiesGuesser {
    fn guess(
        &self,
        io: &mut SymfonyStyle<'_>,
        make_factory_data: &mut MakeFactoryData,
        make_factory_query: &MakeFactoryQuery<'_>,
    ) -> Result<()> {
        let object = make_factory_data.get_object();
        for property in &object.info.properties {
            if !self.should_add_property_to_factory(make_factory_query, property) {
                continue;
            }

            let type_ = self.get_property_type(property);
            let nullable = make_factory_data.accepts_null(&property.name);

            let value = match type_.as_deref() {
                Some(enum_class) if self.classes.enum_exists(enum_class) => {
                    make_factory_data
                        .add_enum_default_property(
                            &property.name,
                            enum_class,
                            EnumValues::One,
                            nullable,
                        )
                        .map_err(ConsoleError::Thrown)?;

                    continue;
                }
                Some(class)
                    if self.classes.class_exists(class)
                        && !self.classes.is_a(class, "DateTimeInterface") =>
                {
                    self.parent.add_default_value_using_factory(
                        io,
                        make_factory_data,
                        make_factory_query,
                        &property.name,
                        class,
                    )?;

                    continue;
                }
                Some(type_) => DEFAULTS_FOR_NOT_PERSISTED
                    .iter()
                    .find(|(known, _)| *known == type_)
                    .map_or_else(
                        || format!("null, // TODO add {type_} value manually"),
                        |(_, value)| (*value).to_owned(),
                    ),
                None => "null, // TODO add value manually".to_owned(),
            };

            make_factory_data.add_default_property(&property.name, &value, nullable);
        }
        Ok(())
    }

    fn supports(&self, make_factory_data: &MakeFactoryData) -> StdResult<bool, Thrown> {
        Ok(!make_factory_data.is_persisted())
    }
}

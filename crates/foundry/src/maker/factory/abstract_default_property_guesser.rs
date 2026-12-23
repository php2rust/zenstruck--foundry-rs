//! Port of `AbstractDefaultPropertyGuesser`: a property whose default is
//! another factory.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/AbstractDefaultPropertyGuesser.php

#![expect(
    clippy::disallowed_types,
    reason = "the guessers share the class map and the generator (Arc), as PHP shares objects"
)]

use std::sync::Arc;

use maker_bundle::Str;
use php_value::string::lcfirst;
use symfony_console::exception::Result;
use symfony_console::style::symfony_style::SymfonyStyle;

use super::factory_class_map::FactoryClassMap;
use super::factory_generator::FactoryGenerator;
use super::make_factory_data::MakeFactoryData;
use super::make_factory_query::MakeFactoryQuery;

/// `Zenstruck\Foundry\Maker\Factory\AbstractDefaultPropertyGuesser`: the
/// part a guesser holds.
#[derive(Debug)]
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
    ///
    /// # Errors
    ///
    /// What asking the user or generating the missing factory throws.
    pub fn add_default_value_using_factory(
        &self,
        io: &mut SymfonyStyle<'_>,
        make_factory_data: &mut MakeFactoryData,
        make_factory_query: &MakeFactoryQuery<'_>,
        field_name: &str,
        field_class: &str,
    ) -> Result<()> {
        let property_name = String::from_utf8_lossy(&lcfirst(field_name.as_bytes())).into_owned();

        let factory_class = match self.factory_class_map.get_factory_for_class(field_class) {
            Some(factory_class) => factory_class,
            None if make_factory_query.generate_all_factories()
                || io.confirm(
                    &format!(
                        "A factory for class \"{field_class}\" is missing for field {}::${field_name}. Do you want to create it?",
                        make_factory_data.get_object_short_name()
                    ),
                    true,
                )? =>
            {
                self.factory_generator
                    .generate_factory(io, &make_factory_query.with_class(field_class))?
            }
            None => {
                make_factory_data.add_default_property(
                    &property_name,
                    &format!("null, // TODO add {field_class} type manually"),
                    false,
                );

                return Ok(());
            }
        };

        make_factory_data.add_use(&factory_class);

        let factory_short_name = Str::get_short_class_name(factory_class.as_bytes());
        make_factory_data.add_default_property(
            &property_name,
            &format!("{factory_short_name}::new(),"),
            false,
        );
        Ok(())
    }
}

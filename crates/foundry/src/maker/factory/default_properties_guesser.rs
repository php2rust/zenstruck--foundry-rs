//! Port of `DefaultPropertiesGuesser`: what finds default values for the
//! properties of a generated factory.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/DefaultPropertiesGuesser.php

use std::result::Result as StdResult;

use php_value::Thrown;
use symfony_console::exception::Result;
use symfony_console::style::symfony_style::SymfonyStyle;

use super::make_factory_data::MakeFactoryData;
use super::make_factory_query::MakeFactoryQuery;

/// `DefaultPropertiesGuesser::class`.
pub const DEFAULT_PROPERTIES_GUESSER: &str =
    "Zenstruck\\Foundry\\Maker\\Factory\\DefaultPropertiesGuesser";

/// `Zenstruck\Foundry\Maker\Factory\DefaultPropertiesGuesser`.
pub trait DefaultPropertiesGuesser: Send + Sync {
    /// `__invoke($io, $makeFactoryData, $makeFactoryQuery)`.
    ///
    /// # Errors
    ///
    /// What reading the class or the mapping, or generating another
    /// factory, throws.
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

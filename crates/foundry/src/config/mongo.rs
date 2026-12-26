//! Port of `config/mongo.php`: the persistence strategy and the resetter
//! of MongoDB documents.
//!
//! Upstream: zenstruck/foundry config/mongo.php

use php2rs_compatibility_tools::value::php_array;
use symfony_dependency_injection::Result;
use symfony_dependency_injection::loader::ConfigArguments;
use symfony_dependency_injection::loader::configurator::{abstract_arg, service};

/// `MongoResetter::class`.
pub const MONGO_RESETTER: &str = "Zenstruck\\Foundry\\Mongo\\MongoResetter";

/// `return static function (ContainerConfigurator $container) { ... }`.
pub(super) fn configure(arguments: &ConfigArguments) -> Result<()> {
    let services = arguments.configurator.services()?;
    services
        .set(
            Some(".zenstruck_foundry.persistence_strategy.mongo"),
            Some("Zenstruck\\Foundry\\Mongo\\MongoPersistenceStrategy"),
        )?
        .args(php_array![service("doctrine_mongodb")])?
        .tag(".foundry.persistence_strategy", php_array![])?;
    services
        .set(
            Some(MONGO_RESETTER),
            Some("Zenstruck\\Foundry\\Mongo\\MongoSchemaResetter"),
        )?
        .args(php_array![abstract_arg("managers")])?
        .tag(".foundry.persistence.schema_resetter", php_array![])?;
    Ok(())
}

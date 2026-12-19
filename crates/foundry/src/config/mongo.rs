//! Port of zenstruck/foundry's `config/mongo.php`: the MongoDB ODM
//! persistence strategy and schema resetter.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry config/mongo.php

use php_value::php_array;
use symfony_dependency_injection::Result;
use symfony_dependency_injection::loader::ConfigArguments;
use symfony_dependency_injection::loader::configurator::{abstract_arg, service};

use crate::mongo::mongo_persistence_strategy::MongoPersistenceStrategy;
use crate::mongo::mongo_schema_resetter::{MONGO_RESETTER, MongoSchemaResetter};

/// `return static function(ContainerConfigurator $container): void { ... }`.
pub(super) fn configure(arguments: &ConfigArguments) -> Result<()> {
    let services = arguments.configurator.services()?;
    services
        .set(
            Some(".zenstruck_foundry.persistence_strategy.mongo"),
            Some(MongoPersistenceStrategy::CLASS),
        )?
        .args(php_array![service("doctrine_mongodb")])?
        .tag(".foundry.persistence_strategy", php_array![])?;
    services
        .set(Some(MONGO_RESETTER), Some(MongoSchemaResetter::CLASS))?
        .args(php_array![abstract_arg("managers")])?
        .tag(".foundry.persistence.schema_resetter", php_array![])?;
    Ok(())
}

//! Port of zenstruck/foundry's `config/orm.php`: the ORM persistence
//! strategy and database resetters.
//!
//! `DoctrineOrmVersionGuesser::isOrmV3()` and
//! `class_exists(StaticDriver::class)` look in the container's class
//! registry.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry config/orm.php src/ORM/DoctrineOrmVersionGuesser.php src/ORM/ResetDatabase/OrmResetter.php

use php2rs_compatibility_tools::value::php_array;
use symfony_dependency_injection::loader::ConfigArguments;
use symfony_dependency_injection::loader::configurator::{param, service};
use symfony_dependency_injection::{InvalidBehavior, Result};

use super::class_exists;

/// `OrmResetter::class`.
pub const ORM_RESETTER: &str = "Zenstruck\\Foundry\\ORM\\ResetDatabase\\OrmResetter";

/// `return static function (ContainerConfigurator $container) { ... }`.
pub(super) fn configure(arguments: &ConfigArguments) -> Result<()> {
    // DoctrineOrmVersionGuesser::isOrmV3(): class_exists(FieldMapping::class)
    let is_orm_v3 = class_exists(&arguments.container, "Doctrine\\ORM\\Mapping\\FieldMapping");
    let static_driver = class_exists(
        &arguments.container,
        "DAMA\\DoctrineTestBundle\\Doctrine\\DBAL\\StaticDriver",
    );

    let services = arguments.configurator.services()?;
    services
        .set(
            Some(".zenstruck_foundry.persistence_strategy.orm"),
            Some(if is_orm_v3 {
                "Zenstruck\\Foundry\\ORM\\OrmV3PersistenceStrategy"
            } else {
                "Zenstruck\\Foundry\\ORM\\OrmV2PersistenceStrategy"
            }),
        )?
        .args(php_array![service("doctrine")])?
        .tag(".foundry.persistence_strategy", php_array![])?;
    services
        .set(
            Some(".zenstruck_foundry.persistence.database_resetter.orm.abstract"),
            Some("Zenstruck\\Foundry\\ORM\\ResetDatabase\\BaseOrmResetter"),
        )?
        .arg("$registry", service("doctrine"))?
        .arg("$managers", service("managers"))?
        .arg("$connections", service("connections"))?
        .r#abstract(true)?;
    services
        .set(Some(ORM_RESETTER), None)?
        .parent(".zenstruck_foundry.persistence.database_resetter.orm.abstract")?
        .tag(".foundry.persistence.database_resetter", php_array![])?
        .tag(".foundry.persistence.schema_resetter", php_array![])?;

    if static_driver {
        services
            .set(
                Some(".zenstruck_foundry.persistence.database_resetter.orm.dama"),
                Some("Zenstruck\\Foundry\\ORM\\ResetDatabase\\DamaDatabaseResetter"),
            )?
            .decorate(Some(ORM_RESETTER), None, 10, InvalidBehavior::Exception)?
            .args(php_array![service(".inner"), param("kernel.build_dir")])?;
    }
    Ok(())
}

//! Port of zenstruck/foundry's `config/in_memory.php`: the "in memory"
//! factory registry (decorating the factory registry) and repository
//! registry.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry config/in_memory.php

#![expect(
    clippy::doc_markdown,
    reason = "the Upstream line names files as scripts/sources.sh reads them"
)]

use symfony_dependency_injection::loader::ConfigArguments;
use symfony_dependency_injection::loader::configurator::{abstract_arg, service};
use symfony_dependency_injection::{InvalidBehavior, Result};

/// `return static function (ContainerConfigurator $container) { ... }`.
pub(super) fn configure(arguments: &ConfigArguments) -> Result<()> {
    arguments
        .configurator
        .services()?
        .set(
            Some(".zenstruck_foundry.in_memory.factory_registry"),
            Some("Zenstruck\\Foundry\\InMemory\\InMemoryFactoryRegistry"),
        )?
        .decorate(
            Some(".zenstruck_foundry.factory_registry"),
            None,
            0,
            InvalidBehavior::Exception,
        )?
        .arg("$decorated", service(".inner"))?;

    arguments
        .configurator
        .services()?
        .set(
            Some(".zenstruck_foundry.in_memory.repository_registry"),
            Some("Zenstruck\\Foundry\\InMemory\\InMemoryRepositoryRegistry"),
        )?
        .arg(
            "$inMemoryRepositories",
            abstract_arg("inMemoryRepositories"),
        )?;
    Ok(())
}

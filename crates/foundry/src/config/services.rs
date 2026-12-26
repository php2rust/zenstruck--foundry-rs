//! Port of zenstruck/foundry's `config/services.php`: the faker, the
//! registries, the instantiator and Foundry's `Configuration`.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry config/services.php

use php2rs_compatibility_tools::value::php_array;
use symfony_dependency_injection::Result;
use symfony_dependency_injection::loader::ConfigArguments;
use symfony_dependency_injection::loader::configurator::{
    abstract_arg, env, param, service, tagged_iterator,
};

/// `return static function (ContainerConfigurator $container) { ... }`.
pub(super) fn configure(arguments: &ConfigArguments) -> Result<()> {
    let services = arguments.configurator.services()?;
    services
        .set(Some(".zenstruck_foundry.faker"), Some("Faker\\Generator"))?
        .factory(php_array!["Faker\\Factory", "create"])?;
    services
        .set(
            Some(".zenstruck_foundry.factory_registry"),
            Some("Zenstruck\\Foundry\\FactoryRegistry"),
        )?
        .args(php_array![tagged_iterator(
            "foundry.factory",
            None,
            php_array![],
            true
        )])?;
    services
        .set(
            Some(".zenstruck_foundry.story_registry"),
            Some("Zenstruck\\Foundry\\StoryRegistry"),
        )?
        .args(php_array![
            tagged_iterator("foundry.story", None, php_array![], true),
            abstract_arg("global_stories"),
            true,
        ])?;
    services
        .set(
            Some(".zenstruck_foundry.instantiator"),
            Some("Zenstruck\\Foundry\\Object\\Instantiator"),
        )?
        .factory(php_array![
            "Zenstruck\\Foundry\\Object\\Instantiator",
            "withConstructor"
        ])?;
    services
        .set(
            Some(".zenstruck_foundry.faker.adapter"),
            Some("Zenstruck\\Foundry\\FakerAdapter"),
        )?
        .args(php_array![
            service(".zenstruck_foundry.faker"),
            param("zenstruck_foundry.faker.seed"),
            env("default::int:FOUNDRY_FAKER_SEED"),
            param("zenstruck_foundry.faker.manage_seed"),
        ])?;
    services
        .set(
            Some(".zenstruck_foundry.configuration"),
            Some("Zenstruck\\Foundry\\Configuration"),
        )?
        .args(php_array![
            service(".zenstruck_foundry.factory_registry"),
            service(".zenstruck_foundry.faker.adapter"),
            service(".zenstruck_foundry.instantiator"),
            service(".zenstruck_foundry.story_registry"),
            service(".zenstruck_foundry.persistence_manager").null_on_invalid(),
            param("zenstruck_foundry.persistence.flush_once"),
            service(".zenstruck_foundry.in_memory.repository_registry"),
            service(".foundry.persistence.objects_tracker").null_on_invalid(),
            param("zenstruck_foundry.enable_auto_refresh_with_lazy_objects"),
            service("event_dispatcher").null_on_invalid(),
        ])?
        .public()?;
    Ok(())
}

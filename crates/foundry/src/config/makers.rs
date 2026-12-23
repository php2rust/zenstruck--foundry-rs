//! Port of zenstruck/foundry's `config/makers.php`: the `make:factory`
//! and `make:story` makers and their services, when symfony/maker-bundle
//! is a bundle of the kernel.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry config/makers.php

#![expect(
    clippy::doc_markdown,
    reason = "the Upstream line names files as scripts/sources.sh reads them"
)]

use php_value::php_array;
use symfony_dependency_injection::Result;
use symfony_dependency_injection::loader::ConfigArguments;
use symfony_dependency_injection::loader::configurator::{param, service, tagged_iterator};

/// The tag of the default properties guessers.
const GUESSER_TAG: &str = "foundry.make_factory.default_properties_guesser";

/// `return static function (ContainerConfigurator $container) { ... }`.
pub(super) fn configure(arguments: &ConfigArguments) -> Result<()> {
    let services = arguments.configurator.services()?;
    services
        .set(
            Some(".zenstruck_foundry.maker.story"),
            Some("Zenstruck\\Foundry\\Maker\\MakeStory"),
        )?
        .args(php_array![service(".zenstruck_foundry.maker.namespace_guesser")])?
        .tag("maker.command", php_array![])?;

    services
        .set(
            Some(".zenstruck_foundry.maker.factory"),
            Some("Zenstruck\\Foundry\\Maker\\MakeFactory"),
        )?
        .args(php_array![
            service("kernel"),
            service(".zenstruck_foundry.maker.factory.generator"),
            service(".zenstruck_foundry.maker.factory.autoCompleter"),
            service(".zenstruck_foundry.maker.factory.candidate_classes_extractor"),
        ])?
        .tag("maker.command", php_array![])?;

    // DoctrineOrmVersionGuesser::isOrmV3(): doctrine/orm 3.
    for (id, class) in [
        (
            ".zenstruck_foundry.maker.factory.orm_default_properties_guesser",
            "Zenstruck\\Foundry\\Maker\\Factory\\ORMDefaultPropertiesGuesser",
        ),
        (
            ".zenstruck_foundry.maker.factory.odm_default_properties_guesser",
            "Zenstruck\\Foundry\\Maker\\Factory\\ODMDefaultPropertiesGuesser",
        ),
        (
            ".zenstruck_foundry.maker.factory.doctrine_scalar_fields_default_properties_guesser",
            "Zenstruck\\Foundry\\Maker\\Factory\\DoctrineScalarFieldsDefaultPropertiesGuesser",
        ),
    ] {
        services
            .set(Some(id), Some(class))?
            .args(php_array![
                service(".zenstruck_foundry.persistence_manager").null_on_invalid(),
                service(".zenstruck_foundry.maker.factory.factory_class_map"),
                service(".zenstruck_foundry.maker.factory.generator"),
            ])?
            .tag(GUESSER_TAG, php_array![])?;
    }

    services
        .set(
            Some(".zenstruck_foundry.maker.factory.object_default_properties_guesser"),
            Some("Zenstruck\\Foundry\\Maker\\Factory\\ObjectDefaultPropertiesGuesser"),
        )?
        .args(php_array![
            service(".zenstruck_foundry.maker.factory.factory_class_map"),
            service(".zenstruck_foundry.maker.factory.generator"),
        ])?
        .tag(GUESSER_TAG, php_array![])?;

    services
        .set(
            Some(".zenstruck_foundry.maker.factory.factory_class_map"),
            Some("Zenstruck\\Foundry\\Maker\\Factory\\FactoryClassMap"),
        )?
        .args(php_array![tagged_iterator(
            "foundry.factory",
            None,
            php_array![],
            true
        )])?;

    services
        .set(
            Some(".zenstruck_foundry.maker.factory.generator"),
            Some("Zenstruck\\Foundry\\Maker\\Factory\\FactoryGenerator"),
        )?
        .args(php_array![
            service(".zenstruck_foundry.persistence_manager").null_on_invalid(),
            service("kernel"),
            tagged_iterator(GUESSER_TAG, None, php_array![], true),
            service(".zenstruck_foundry.maker.factory.factory_class_map"),
            service(".zenstruck_foundry.maker.namespace_guesser"),
        ])?;

    services
        .set(
            Some(".zenstruck_foundry.maker.factory.autoCompleter"),
            Some("Zenstruck\\Foundry\\Maker\\Factory\\NoPersistenceObjectsAutoCompleter"),
        )?
        .args(php_array![param("kernel.project_dir")])?;

    services
        .set(
            Some(".zenstruck_foundry.maker.factory.candidate_classes_extractor"),
            Some("Zenstruck\\Foundry\\Maker\\Factory\\FactoryCandidatesClassesExtractor"),
        )?
        .args(php_array![
            service(".zenstruck_foundry.persistence_manager").null_on_invalid(),
            service(".zenstruck_foundry.maker.factory.factory_class_map"),
        ])?;

    services
        .set(
            Some(".zenstruck_foundry.maker.namespace_guesser"),
            Some("Zenstruck\\Foundry\\Maker\\NamespaceGuesser"),
        )?
        .args(php_array![
            service(".zenstruck_foundry.persistence_manager").null_on_invalid(),
        ])?;
    Ok(())
}

//! Port of `config/makers.php`: the `make:factory` and `make:story`
//! commands and what they use.
//!
//! Upstream: zenstruck/foundry config/makers.php

use php2rs_compatibility_tools::value::{PhpArray, php_array};
use symfony_dependency_injection::Result;
use symfony_dependency_injection::loader::ConfigArguments;
use symfony_dependency_injection::loader::configurator::{param, service, tagged_iterator};

const GENERATOR: &str = ".zenstruck_foundry.maker.factory.generator";
const FACTORY_CLASS_MAP: &str = ".zenstruck_foundry.maker.factory.factory_class_map";
const NAMESPACE_GUESSER: &str = ".zenstruck_foundry.maker.namespace_guesser";
const PERSISTENCE_MANAGER: &str = ".zenstruck_foundry.persistence_manager";
const GUESSER_TAG: &str = "foundry.make_factory.default_properties_guesser";

/// `return static function (ContainerConfigurator $container) { ... }`.
pub(super) fn configure(arguments: &ConfigArguments) -> Result<()> {
    let services = arguments.configurator.services()?;
    let set = |id: &str, class: &str, arguments: PhpArray, tag: Option<&str>| {
        let class = format!("Zenstruck\\Foundry\\Maker\\{class}");
        let definition = services.set(Some(id), Some(&class))?.args(arguments)?;
        if let Some(tag) = tag {
            definition.tag(tag, php_array![])?;
        }
        Ok(())
    };
    let persistence_manager = || service(PERSISTENCE_MANAGER).null_on_invalid();

    set(
        ".zenstruck_foundry.maker.story",
        "MakeStory",
        php_array![service(NAMESPACE_GUESSER)],
        Some("maker.command"),
    )?;
    set(
        ".zenstruck_foundry.maker.factory",
        "MakeFactory",
        php_array![
            service("kernel"),
            service(GENERATOR),
            service(".zenstruck_foundry.maker.factory.autoCompleter"),
            service(".zenstruck_foundry.maker.factory.candidate_classes_extractor"),
        ],
        Some("maker.command"),
    )?;
    for (id, class) in [
        (
            ".zenstruck_foundry.maker.factory.orm_default_properties_guesser",
            "Factory\\ORMDefaultPropertiesGuesser",
        ),
        (
            ".zenstruck_foundry.maker.factory.odm_default_properties_guesser",
            "Factory\\ODMDefaultPropertiesGuesser",
        ),
        (
            ".zenstruck_foundry.maker.factory.doctrine_scalar_fields_default_properties_guesser",
            "Factory\\DoctrineScalarFieldsDefaultPropertiesGuesser",
        ),
    ] {
        set(
            id,
            class,
            php_array![
                persistence_manager(),
                service(FACTORY_CLASS_MAP),
                service(GENERATOR),
            ],
            Some(GUESSER_TAG),
        )?;
    }
    set(
        ".zenstruck_foundry.maker.factory.object_default_properties_guesser",
        "Factory\\ObjectDefaultPropertiesGuesser",
        php_array![service(FACTORY_CLASS_MAP), service(GENERATOR)],
        Some(GUESSER_TAG),
    )?;
    set(
        FACTORY_CLASS_MAP,
        "Factory\\FactoryClassMap",
        php_array![tagged_iterator("foundry.factory", None, php_array![], true)],
        None,
    )?;
    set(
        GENERATOR,
        "Factory\\FactoryGenerator",
        php_array![
            persistence_manager(),
            service("kernel"),
            tagged_iterator(GUESSER_TAG, None, php_array![], true),
            service(FACTORY_CLASS_MAP),
            service(NAMESPACE_GUESSER),
        ],
        None,
    )?;
    set(
        ".zenstruck_foundry.maker.factory.autoCompleter",
        "Factory\\NoPersistenceObjectsAutoCompleter",
        php_array![param("kernel.project_dir")],
        None,
    )?;
    set(
        ".zenstruck_foundry.maker.factory.candidate_classes_extractor",
        "Factory\\FactoryCandidatesClassesExtractor",
        php_array![persistence_manager(), service(FACTORY_CLASS_MAP)],
        None,
    )?;
    set(
        NAMESPACE_GUESSER,
        "NamespaceGuesser",
        php_array![persistence_manager()],
        None,
    )
}

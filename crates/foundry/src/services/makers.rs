//! The run-time constructors of the services of `config/makers.php`.
//!
//! Upstream: none

use std::sync::Arc;

use maker_bundle::MakerInterface;
use maker_bundle::services::{maker_value, with_command};
use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_dependency_injection::class_metadata::{ClassMetadata, ClassRegistry};
use symfony_dependency_injection::exception::Result;
use symfony_http_kernel::services::argument;

use super::{ServiceObject, add, error, iterable_values, lazy_services, required, type_error};
use crate::factory::FactoryDefinition;
use crate::maker::factory::Hints;
use crate::maker::factory::default_properties_guesser::{
    AbstractDefaultPropertyGuesser, DefaultPropertiesGuesser,
};
use crate::maker::factory::doctrine_scalar_fields_default_properties_guesser::DoctrineScalarFieldsDefaultPropertiesGuesser;
use crate::maker::factory::factory_candidates_classes_extractor::FactoryCandidatesClassesExtractor;
use crate::maker::factory::factory_class_map::FactoryClassMap;
use crate::maker::factory::factory_generator::{FactoryGenerator, ForceProperties};
use crate::maker::factory::no_persistence_objects_auto_completer::NoPersistenceObjectsAutoCompleter;
use crate::maker::factory::object_default_properties_guesser::ObjectDefaultPropertiesGuesser;
#[cfg(feature = "mongodb")]
use crate::maker::factory::odm_default_properties_guesser::OdmDefaultPropertiesGuesser;
use crate::maker::factory::orm_default_properties_guesser::OrmDefaultPropertiesGuesser;
use crate::maker::{MakeFactory, MakeStory, NamespaceGuesser};
use crate::persistence::persistence_manager::PersistenceManager;

/// A `string` argument.
fn string(arguments: &PhpArray, class: &str, position: i64, name: &str) -> Result<String> {
    match argument(arguments, position, name) {
        Value::String(value) => Ok(value.to_string_lossy().into_owned()),
        other => Err(type_error(class, position, name, "string", &other)),
    }
}

/// `?PersistenceManager $persistenceManager`.
fn persistence_manager(
    arguments: &PhpArray,
    class: &str,
) -> Result<Option<Arc<PersistenceManager>>> {
    if argument(arguments, 0, "persistenceManager").is_null() {
        return Ok(None);
    }
    required_persistence_manager(arguments, class).map(Some)
}

/// `PersistenceManager $persistenceManager`.
fn required_persistence_manager(
    arguments: &PhpArray,
    class: &str,
) -> Result<Arc<PersistenceManager>> {
    required(
        arguments,
        class,
        0,
        "persistenceManager",
        PersistenceManager::CLASS,
    )
}

fn factory_class_map(
    arguments: &PhpArray,
    class: &str,
    position: i64,
) -> Result<Arc<FactoryClassMap>> {
    required(
        arguments,
        class,
        position,
        "factoryClassMap",
        FactoryClassMap::CLASS,
    )
}

/// `AbstractDefaultPropertyGuesser`'s arguments, from `position` on.
fn property_guesser(
    arguments: &PhpArray,
    class: &str,
    position: i64,
) -> Result<AbstractDefaultPropertyGuesser> {
    Ok(AbstractDefaultPropertyGuesser::new(
        factory_class_map(arguments, class, position)?,
        required(
            arguments,
            class,
            position + 1,
            "factoryGenerator",
            FactoryGenerator::CLASS,
        )?,
    ))
}

fn guesser_value(class: &str, guesser: impl DefaultPropertiesGuesser + 'static) -> Value {
    let guesser: Arc<dyn DefaultPropertiesGuesser> = Arc::new(guesser);
    ServiceObject::value(
        class,
        &["Zenstruck\\Foundry\\Maker\\Factory\\DefaultPropertiesGuesser"],
        guesser,
    )
}

/// Adds the constructors to `registry`.
pub(super) fn register(registry: &mut ClassRegistry) {
    register_commands(registry);
    register_guessers(registry);

    add(registry, NamespaceGuesser::CLASS, |arguments| {
        let class = NamespaceGuesser::CLASS;
        let manager = persistence_manager(arguments, class)?;
        let guesser = NamespaceGuesser::new(manager.as_deref()).map_err(|e| error(&e))?;
        Ok(ServiceObject::value(class, &[], Arc::new(guesser)))
    });

    add(registry, FactoryClassMap::CLASS, |arguments| {
        let factories = iterable_values(&argument(arguments, 0, "factories"))
            .map_err(|e| error(&e))?
            .iter()
            .filter_map(ServiceObject::<dyn FactoryDefinition>::of)
            .collect::<Vec<_>>();
        Ok(ServiceObject::value(
            FactoryClassMap::CLASS,
            &[],
            Arc::new(FactoryClassMap::new(&factories)),
        ))
    });

    add(registry, FactoryGenerator::CLASS, |arguments| {
        let class = FactoryGenerator::CLASS;
        let force_properties = if argument(arguments, 5, "forceProperties").is_truthy() {
            ForceProperties::Always
        } else {
            ForceProperties::No
        };
        let generator = FactoryGenerator::new(
            persistence_manager(arguments, class)?,
            argument(arguments, 1, "kernel"),
            lazy_services(
                argument(arguments, 2, "defaultPropertiesGuessers"),
                ServiceObject::<dyn DefaultPropertiesGuesser>::of,
            ),
            factory_class_map(arguments, class, 3)?,
            required(
                arguments,
                class,
                4,
                "namespaceGuesser",
                NamespaceGuesser::CLASS,
            )?,
            force_properties,
        );
        Ok(ServiceObject::value(class, &[], Arc::new(generator)))
    });

    add(
        registry,
        NoPersistenceObjectsAutoCompleter::CLASS,
        |arguments| {
            let class = NoPersistenceObjectsAutoCompleter::CLASS;
            let completer = NoPersistenceObjectsAutoCompleter::new(string(
                arguments,
                class,
                0,
                "kernelRootDir",
            )?);
            Ok(ServiceObject::value(class, &[], Arc::new(completer)))
        },
    );

    add(
        registry,
        FactoryCandidatesClassesExtractor::CLASS,
        |arguments| {
            let class = FactoryCandidatesClassesExtractor::CLASS;
            let extractor = FactoryCandidatesClassesExtractor::new(
                persistence_manager(arguments, class)?,
                factory_class_map(arguments, class, 1)?,
            );
            Ok(ServiceObject::value(class, &[], Arc::new(extractor)))
        },
    );
}

fn register_commands(registry: &mut ClassRegistry) {
    for (class, name, description) in [
        (
            MakeFactory::CLASS,
            MakeFactory::COMMAND_NAME,
            MakeFactory::COMMAND_DESCRIPTION,
        ),
        (
            MakeStory::CLASS,
            MakeStory::COMMAND_NAME,
            MakeStory::COMMAND_DESCRIPTION,
        ),
    ] {
        registry.add_class(with_command(ClassMetadata::class(class), name, description));
    }

    add(registry, MakeFactory::CLASS, |arguments| {
        let class = MakeFactory::CLASS;
        let hints = if argument(arguments, 5, "addHints").is_truthy() {
            Hints::Add
        } else {
            Hints::Skip
        };
        let maker: Arc<dyn MakerInterface> = Arc::new(MakeFactory::new(
            argument(arguments, 0, "kernel"),
            required(
                arguments,
                class,
                1,
                "factoryGenerator",
                FactoryGenerator::CLASS,
            )?,
            required(
                arguments,
                class,
                2,
                "noPersistenceObjectsAutoCompleter",
                NoPersistenceObjectsAutoCompleter::CLASS,
            )?,
            required(
                arguments,
                class,
                3,
                "factoryCandidatesClassesExtractor",
                FactoryCandidatesClassesExtractor::CLASS,
            )?,
            string(arguments, class, 4, "defaultNamespace")?,
            hints,
        ));
        Ok(maker_value(class, maker))
    });

    add(registry, MakeStory::CLASS, |arguments| {
        let class = MakeStory::CLASS;
        let maker: Arc<dyn MakerInterface> = Arc::new(MakeStory::new(
            required(
                arguments,
                class,
                0,
                "namespaceGuesser",
                NamespaceGuesser::CLASS,
            )?,
            string(arguments, class, 1, "defaultNamespace")?,
        ));
        Ok(maker_value(class, maker))
    });
}

fn register_guessers(registry: &mut ClassRegistry) {
    add(registry, OrmDefaultPropertiesGuesser::CLASS, |arguments| {
        let class = OrmDefaultPropertiesGuesser::CLASS;
        Ok(guesser_value(
            class,
            OrmDefaultPropertiesGuesser::new(
                required_persistence_manager(arguments, class)?,
                property_guesser(arguments, class, 1)?,
            ),
        ))
    });

    #[cfg(feature = "mongodb")]
    add(registry, OdmDefaultPropertiesGuesser::CLASS, |arguments| {
        let class = OdmDefaultPropertiesGuesser::CLASS;
        Ok(guesser_value(
            class,
            OdmDefaultPropertiesGuesser::new(
                required_persistence_manager(arguments, class)?,
                property_guesser(arguments, class, 1)?,
            ),
        ))
    });

    add(
        registry,
        DoctrineScalarFieldsDefaultPropertiesGuesser::CLASS,
        |arguments| {
            let class = DoctrineScalarFieldsDefaultPropertiesGuesser::CLASS;
            Ok(guesser_value(
                class,
                DoctrineScalarFieldsDefaultPropertiesGuesser::new(required_persistence_manager(
                    arguments, class,
                )?),
            ))
        },
    );

    add(
        registry,
        ObjectDefaultPropertiesGuesser::CLASS,
        |arguments| {
            let class = ObjectDefaultPropertiesGuesser::CLASS;
            Ok(guesser_value(
                class,
                ObjectDefaultPropertiesGuesser::new(property_guesser(arguments, class, 0)?),
            ))
        },
    );
}

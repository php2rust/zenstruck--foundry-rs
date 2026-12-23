//! The run-time constructors of the services of `config/makers.php`.
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "services are shared by the container and the services that get them (Arc), as PHP shares objects"
)]

use std::sync::Arc;

use maker_bundle::services::{maker_value, with_command};
use php_value::{PhpArray, Value};
use symfony_dependency_injection::class_metadata::{ClassRegistry, current_class_registry};
use symfony_dependency_injection::exception::{Error, ErrorKind, Result};
use symfony_http_kernel::kernel::kernel_of;
use symfony_http_kernel::services::argument;

use super::{KERNEL_INTERFACE, ServiceObject, add, error, lazy_services, required, type_error};
use crate::factory::FactoryDefinition;
use crate::maker::classes::Classes;
use crate::maker::factory::default_properties_guesser::{
    DEFAULT_PROPERTIES_GUESSER, DefaultPropertiesGuesser,
};
use crate::maker::factory::doctrine_scalar_fields_default_properties_guesser::DoctrineScalarFieldsDefaultPropertiesGuesser;
use crate::maker::factory::factory_candidates_classes_extractor::FactoryCandidatesClassesExtractor;
use crate::maker::factory::factory_class_map::FactoryClassMap;
use crate::maker::factory::factory_generator::FactoryGenerator;
use crate::maker::factory::no_persistence_objects_auto_completer::NoPersistenceObjectsAutoCompleter;
use crate::maker::factory::object_default_properties_guesser::ObjectDefaultPropertiesGuesser;
use crate::maker::factory::odm_default_properties_guesser::OdmDefaultPropertiesGuesser;
use crate::maker::factory::orm_default_properties_guesser::OrmDefaultPropertiesGuesser;
use crate::maker::make_factory::MakeFactory;
use crate::maker::make_story::MakeStory;
use crate::maker::namespace_guesser::NamespaceGuesser;
use crate::persistence::persistence_manager::PersistenceManager;

/// The classes PHP would load: the container's class registry.
fn classes() -> Result<Classes> {
    current_class_registry().map(Classes::new).ok_or_else(|| {
        Error::new(
            ErrorKind::Other("LogicException".to_owned()),
            "The makers need the container's class registry.",
        )
    })
}

/// A `?PersistenceManager` argument.
fn persistence_manager(
    arguments: &PhpArray,
    class: &str,
    position: i64,
) -> Result<Option<Arc<PersistenceManager>>> {
    match argument(arguments, position, "persistenceManager") {
        Value::Null => Ok(None),
        value => ServiceObject::<PersistenceManager>::of(&value).map(Some).ok_or_else(|| {
            type_error(
                class,
                position,
                "persistenceManager",
                &format!("?{}", PersistenceManager::CLASS),
                &value,
            )
        }),
    }
}

/// A `string` argument.
fn string(arguments: &PhpArray, class: &str, position: i64, name: &str) -> Result<String> {
    match argument(arguments, position, name) {
        Value::String(value) => Ok(value.to_string_lossy().into_owned()),
        other => Err(type_error(class, position, name, "string", &other)),
    }
}

/// A `bool` argument, `default` when it is not given.
fn boolean(arguments: &PhpArray, class: &str, position: i64, name: &str, default: bool) -> Result<bool> {
    match argument(arguments, position, name) {
        Value::Null => Ok(default),
        Value::Bool(value) => Ok(value),
        other => Err(type_error(class, position, name, "bool", &other)),
    }
}

/// The service of a default properties guesser.
fn guesser(class: &str, guesser: Arc<dyn DefaultPropertiesGuesser>) -> Value {
    ServiceObject::value(class, &[DEFAULT_PROPERTIES_GUESSER], guesser)
}

/// The arguments of a Doctrine guesser.
fn doctrine_guesser_arguments(
    arguments: &PhpArray,
    class: &str,
) -> Result<(Arc<PersistenceManager>, Arc<FactoryClassMap>, Arc<FactoryGenerator>)> {
    Ok((
        required(arguments, class, 0, "persistenceManager", PersistenceManager::CLASS)?,
        required(arguments, class, 1, "factoryClassMap", FactoryClassMap::CLASS)?,
        required(arguments, class, 2, "factoryGenerator", FactoryGenerator::CLASS)?,
    ))
}

/// Sets the constructor of a maker, and its static command name and
/// description.
fn add_maker(
    registry: &mut ClassRegistry,
    class: &str,
    name: &str,
    description: &str,
    constructor: impl Fn(&PhpArray) -> Result<Value> + Send + Sync + 'static,
) {
    add(registry, class, constructor);
    if let Some(metadata) = registry.class(class) {
        registry.add_class(with_command((*metadata).clone(), name, description));
    }
}

pub(super) fn register_makers(registry: &mut ClassRegistry) {
    add_maker(
        registry,
        MakeStory::CLASS,
        "make:story",
        MakeStory::DESCRIPTION,
        |arguments| {
            let class = MakeStory::CLASS;
            let maker = MakeStory::new(
                required(arguments, class, 0, "namespaceGuesser", NamespaceGuesser::CLASS)?,
                string(arguments, class, 1, "defaultNamespace")?,
            );
            Ok(maker_value(class, Arc::new(maker)))
        },
    );

    add_maker(
        registry,
        MakeFactory::CLASS,
        "make:factory",
        MakeFactory::DESCRIPTION,
        |arguments| {
            let class = MakeFactory::CLASS;
            let kernel = argument(arguments, 0, "kernel");
            let kernel = kernel_of(&kernel)
                .ok_or_else(|| type_error(class, 0, "kernel", KERNEL_INTERFACE, &kernel))?;
            let auto_completer = required::<NoPersistenceObjectsAutoCompleter>(
                arguments,
                class,
                2,
                "noPersistenceObjectsAutoCompleter",
                NoPersistenceObjectsAutoCompleter::CLASS,
            )?;
            let maker = MakeFactory::new(
                Arc::downgrade(&kernel),
                required(arguments, class, 1, "factoryGenerator", FactoryGenerator::CLASS)?,
                (*auto_completer).clone(),
                required(
                    arguments,
                    class,
                    3,
                    "factoryCandidatesClassesExtractor",
                    FactoryCandidatesClassesExtractor::CLASS,
                )?,
                string(arguments, class, 4, "defaultNamespace")?,
                match argument(arguments, 5, "addHints") {
                    Value::Bool(value) => value,
                    other => return Err(type_error(class, 5, "addHints", "bool", &other)),
                },
                classes()?,
            );
            Ok(maker_value(class, Arc::new(maker)))
        },
    );

    add(registry, OrmDefaultPropertiesGuesser::CLASS, |arguments| {
        let class = OrmDefaultPropertiesGuesser::CLASS;
        let (persistence_manager, map, generator) = doctrine_guesser_arguments(arguments, class)?;
        Ok(guesser(
            class,
            Arc::new(OrmDefaultPropertiesGuesser::new(persistence_manager, map, generator)),
        ))
    });

    add(registry, OdmDefaultPropertiesGuesser::CLASS, |arguments| {
        let class = OdmDefaultPropertiesGuesser::CLASS;
        let (persistence_manager, map, generator) = doctrine_guesser_arguments(arguments, class)?;
        Ok(guesser(
            class,
            Arc::new(OdmDefaultPropertiesGuesser::new(persistence_manager, map, generator)),
        ))
    });

    add(registry, DoctrineScalarFieldsDefaultPropertiesGuesser::CLASS, |arguments| {
        let class = DoctrineScalarFieldsDefaultPropertiesGuesser::CLASS;
        let (persistence_manager, map, generator) = doctrine_guesser_arguments(arguments, class)?;
        Ok(guesser(
            class,
            Arc::new(DoctrineScalarFieldsDefaultPropertiesGuesser::new(
                persistence_manager,
                map,
                generator,
            )),
        ))
    });

    add(registry, ObjectDefaultPropertiesGuesser::CLASS, |arguments| {
        let class = ObjectDefaultPropertiesGuesser::CLASS;
        Ok(guesser(
            class,
            Arc::new(ObjectDefaultPropertiesGuesser::new(
                classes()?,
                required(arguments, class, 0, "factoryClassMap", FactoryClassMap::CLASS)?,
                required(arguments, class, 1, "factoryGenerator", FactoryGenerator::CLASS)?,
            )),
        ))
    });

    add(registry, FactoryClassMap::CLASS, |arguments| {
        let factories = lazy_services(
            argument(arguments, 0, "factories"),
            ServiceObject::<dyn FactoryDefinition>::of,
        )()
        .map_err(|e| error(&e))?;
        Ok(ServiceObject::value(
            FactoryClassMap::CLASS,
            &[],
            Arc::new(FactoryClassMap::new(&factories)),
        ))
    });

    add(registry, FactoryGenerator::CLASS, |arguments| {
        let class = FactoryGenerator::CLASS;
        let kernel = argument(arguments, 1, "kernel");
        let kernel = kernel_of(&kernel)
            .ok_or_else(|| type_error(class, 1, "kernel", KERNEL_INTERFACE, &kernel))?;
        let generator = FactoryGenerator::new(
            classes()?,
            persistence_manager(arguments, class, 0)?,
            Arc::downgrade(&kernel),
            lazy_services(
                argument(arguments, 2, "defaultPropertiesGuessers"),
                ServiceObject::<dyn DefaultPropertiesGuesser>::of,
            ),
            required(arguments, class, 3, "factoryClassMap", FactoryClassMap::CLASS)?,
            required(arguments, class, 4, "namespaceGuesser", NamespaceGuesser::CLASS)?,
            boolean(arguments, class, 5, "forceProperties", false)?,
        );
        Ok(ServiceObject::value(class, &[], Arc::new(generator)))
    });

    add(registry, NoPersistenceObjectsAutoCompleter::CLASS, |arguments| {
        let class = NoPersistenceObjectsAutoCompleter::CLASS;
        Ok(ServiceObject::value(
            class,
            &[],
            Arc::new(NoPersistenceObjectsAutoCompleter::new(
                classes()?,
                string(arguments, class, 0, "kernelRootDir")?,
            )),
        ))
    });

    add(registry, FactoryCandidatesClassesExtractor::CLASS, |arguments| {
        let class = FactoryCandidatesClassesExtractor::CLASS;
        Ok(ServiceObject::value(
            class,
            &[],
            Arc::new(FactoryCandidatesClassesExtractor::new(
                persistence_manager(arguments, class, 0)?,
                required(arguments, class, 1, "factoryClassMap", FactoryClassMap::CLASS)?,
            )),
        ))
    });

    add(registry, NamespaceGuesser::CLASS, |arguments| {
        let class = NamespaceGuesser::CLASS;
        let persistence_manager = persistence_manager(arguments, class, 0)?;
        let guesser =
            NamespaceGuesser::new(persistence_manager.as_deref()).map_err(|e| error(&e))?;
        Ok(ServiceObject::value(class, &[], Arc::new(guesser)))
    });
}

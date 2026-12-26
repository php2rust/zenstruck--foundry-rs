//! The run-time constructors of Foundry's services.
//!
//! Not upstream's: PHP's container runs `new $class(...$arguments)`; a Rust container calls
//! these. [`ZenstruckFoundryBundle`](crate::ZenstruckFoundryBundle)'s
//! `build()` adds them to the container's classes.
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "services are shared by the container and the services that get them (Arc), as PHP shares objects"
)]

#[cfg(feature = "maker")]
mod makers;
pub mod object;

use std::result::Result as StdResult;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_fakerphp_faker::{Factory, Generator};
use symfony_console::application::SharedCommand;
use symfony_dependency_injection::argument::RewindableGenerator;
use symfony_dependency_injection::class_metadata::{ClassMetadata, ClassRegistry, MethodMetadata};
use symfony_dependency_injection::exception::{Error, ErrorKind, Result};
use symfony_dependency_injection::service_locator::{SERVICE_LOCATOR_CLASS, ServiceLocator};
use symfony_event_dispatcher::dependency_injection::{CallableObject, callable_of};
use symfony_http_kernel::services::argument;

pub use self::object::ServiceObject;
use crate::command::load_fixtures_command::LoadFixturesCommand;
pub use crate::config::{MONGO_RESETTER, ORM_RESETTER};
use crate::configuration::Configuration;
use crate::factory::FactoryDefinition;
use crate::factory_registry::{FactoryRegistry, FactoryRegistryInterface};
use crate::faker_adapter::FakerAdapter;
use crate::in_memory::{
    InMemoryFactoryRegistry, InMemoryItems, InMemoryRepository, InMemoryRepositoryRegistry,
};
#[cfg(feature = "mongodb")]
use crate::mongo::{
    mongo_persistence_strategy::MongoPersistenceStrategy,
    mongo_schema_resetter::MongoSchemaResetter,
};
use crate::object::event::HookListenerFilter;
use crate::object::instantiator::Instantiator;
use crate::orm::orm_v3_persistence_strategy::OrmV3PersistenceStrategy;
use crate::orm::reset_database::auto_database_resetter::AutoDatabaseResetter;
use crate::orm::reset_database::schema_database_resetter::SchemaDatabaseResetter;
use crate::persistence::persisted_objects_tracker::PersistedObjectsTracker;
use crate::persistence::persistence_manager::PersistenceManager;
use crate::persistence::persistence_strategy::PersistenceStrategy;
use crate::persistence::reset_database::reset_database_manager::{
    BeforeFirstTestResetters, ResetDatabaseManager,
};
use crate::persistence::reset_database::resetter::{
    BeforeEachTestResetter, BeforeFirstTestResetter,
};
use crate::story::fixture_story_resolver::FixtureStoryResolver;
use crate::story::{GlobalStory, STORY, Story, StoryRegistry, StoryServices};

const FAKER_GENERATOR: &str = "Faker\\Generator";
const FAKER_FACTORY: &str = "Faker\\Factory";
/// The classes of fakerphp/faker that the services use: PHP autoloads
/// them at run time.
pub const AUTOLOADED_CLASSES: [&str; 2] = [FAKER_FACTORY, FAKER_GENERATOR];

/// A resetter service: the resetter interfaces it implements. The
/// application's own resetters (and decorators of Foundry's) are
/// [`ServiceObject`]s of it.
#[derive(Clone)]
pub struct ResetterService {
    /// The service as a `BeforeFirstTestResetter`.
    pub before_first_test: Option<Arc<dyn BeforeFirstTestResetter>>,
    /// The service as a `BeforeEachTestResetter`.
    pub before_each_test: Option<Arc<dyn BeforeEachTestResetter>>,
}

/// A thrown PHP error as the container's error.
fn error(e: &Thrown) -> Error {
    Error::new(
        ErrorKind::Other(e.class.clone()),
        e.message.to_string_lossy().into_owned(),
    )
}

/// A container error as a thrown PHP error.
fn thrown(e: &Error) -> Thrown {
    Thrown::new(e.class(), e.message(), e.code())
}

/// `TypeError` for a constructor argument of the wrong type.
fn type_error(class: &str, position: i64, name: &str, type_name: &str, given: &Value) -> Error {
    Error::new(
        ErrorKind::Other("TypeError".to_owned()),
        format!(
            "{class}::__construct(): Argument #{} (${name}) must be of type {type_name}, {} given",
            position + 1,
            given.debug_type()
        ),
    )
}

/// An argument that must be the service object of a `T`.
fn required<T: ?Sized + Send + Sync + 'static>(
    arguments: &PhpArray,
    class: &str,
    position: i64,
    name: &str,
    type_name: &str,
) -> Result<Arc<T>> {
    let value = argument(arguments, position, name);
    ServiceObject::<T>::of(&value)
        .ok_or_else(|| type_error(class, position, name, type_name, &value))
}

/// An `?int` argument.
fn optional_int(
    arguments: &PhpArray,
    class: &str,
    position: i64,
    name: &str,
) -> Result<Option<i64>> {
    match argument(arguments, position, name) {
        Value::Null => Ok(None),
        Value::Int(value) => Ok(Some(value)),
        other => Err(type_error(class, position, name, "?int", &other)),
    }
}

/// The strings of a list argument.
fn strings(arguments: &PhpArray, position: i64, name: &str) -> Vec<String> {
    match argument(arguments, position, name) {
        Value::Array(array) => array
            .values()
            .filter_map(Value::to_php_string)
            .map(|s| s.to_string_lossy().into_owned())
            .collect(),
        _ => Vec::new(),
    }
}

/// The values of an iterable argument (an array or a
/// `RewindableGenerator`), read when it is used.
fn iterable_values(iterable: &Value) -> StdResult<Vec<Value>, Thrown> {
    match iterable {
        Value::Array(array) => Ok(array.values().cloned().collect()),
        Value::Object(object) => object.downcast_ref::<RewindableGenerator>().map_or_else(
            || {
                Err(Thrown::new(
                    "TypeError",
                    format!("An iterable was expected, {} given.", iterable.debug_type()),
                    0,
                ))
            },
            |generator| {
                generator
                    .get_iterator()
                    .map(|pair| pair.map(|(_, value)| value).map_err(|e| thrown(&e)))
                    .collect()
            },
        ),
        Value::Null => Ok(Vec::new()),
        other => Err(Thrown::new(
            "TypeError",
            format!("An iterable was expected, {} given.", other.debug_type()),
            0,
        )),
    }
}

/// The services of an iterable argument, as `of` reads them.
fn lazy_services<T: ?Sized + 'static>(
    iterable: Value,
    of: impl Fn(&Value) -> Option<Arc<T>> + Send + Sync + 'static,
) -> Box<dyn Fn() -> StdResult<Vec<Arc<T>>, Thrown> + Send + Sync> {
    Box::new(move || {
        iterable_values(&iterable)?
            .iter()
            .map(|value| {
                of(value).ok_or_else(|| {
                    Thrown::new(
                        "TypeError",
                        format!(
                            "A service of another kind was expected, {} given.",
                            value.debug_type()
                        ),
                        0,
                    )
                })
            })
            .collect()
    })
}

/// `list<class-string<Story>|callable():void> $globalStories`: a service
/// is called through its `__invoke()`.
fn global_stories(stories: &Value) -> Vec<GlobalStory> {
    let Value::Array(stories) = stories else {
        return Vec::new();
    };
    stories
        .values()
        .map(|story| match story {
            Value::Object(service) => {
                let service = service.clone();
                GlobalStory::Callable(Arc::new(move || {
                    service
                        .call_method("__invoke", &[])
                        .unwrap_or_else(|| {
                            let message =
                                format!("Object of type {} is not callable", service.class());
                            Err(Thrown::new("Error", message, 0))
                        })
                        .map(drop)
                }))
            }
            class => GlobalStory::Class(
                class
                    .to_php_string()
                    .map_or_else(String::new, |s| s.to_string_lossy().into_owned()),
            ),
        })
        .collect()
}

/// The service locator a value is.
fn service_locator(value: &Value) -> Option<&ServiceLocator> {
    value.as_object()?.downcast_ref::<ServiceLocator>()
}

/// `$inMemoryRepositories->get($class)`, `None` when the locator has no
/// repository of the class.
fn in_memory_repository(
    locator: &Value,
    class: &str,
) -> StdResult<Option<Arc<dyn InMemoryRepository>>, Thrown> {
    let Some(locator) = service_locator(locator).filter(|locator| locator.has(class)) else {
        return Ok(None);
    };
    let repository = locator.get(class).map_err(|e| thrown(&e))?;
    ServiceObject::<dyn InMemoryRepository>::of(&repository)
        .map(Some)
        .ok_or_else(|| {
            Thrown::new(
                "TypeError",
                format!(
                    "{}::get(): Return value must be of type {}, {} returned",
                    InMemoryRepositoryRegistry::CLASS,
                    InMemoryItems::INTERFACE,
                    repository.debug_type()
                ),
                0,
            )
        })
}

/// Sets the constructor of `class`.
fn add(
    registry: &mut ClassRegistry,
    class: &str,
    constructor: impl Fn(&PhpArray) -> Result<Value> + Send + Sync + 'static,
) {
    let metadata = registry
        .class(class)
        .map_or_else(|| ClassMetadata::class(class), |c| (*c).clone())
        .with_constructor(constructor);
    registry.add_class(metadata);
}

/// Sets the static method `method` of `class` (a service factory).
fn add_static(
    registry: &mut ClassRegistry,
    class: &str,
    method: &str,
    return_type: &str,
    implementation: impl Fn(&PhpArray) -> Result<Value> + Send + Sync + 'static,
) {
    let mut metadata = registry
        .class(class)
        .map_or_else(|| ClassMetadata::class(class), |c| (*c).clone());
    let implementation = MethodMetadata::default()
        .with_implementation(implementation)
        .implementation;
    if let Some(known) = metadata
        .methods
        .iter_mut()
        .find(|m| m.name.eq_ignore_ascii_case(method))
    {
        known.implementation = implementation;
    } else {
        let mut known = MethodMetadata::public(method)
            .with_static(true)
            .with_return_type(return_type);
        known.implementation = implementation;
        metadata.methods.push(known);
    }
    registry.add_class(metadata);
}

/// Adds the constructors of the services to `registry`.
pub fn register_classes(registry: &mut ClassRegistry) {
    register_configuration(registry);
    register_events(registry);
    register_persistence(registry);
    register_load_fixtures_command(registry);
    #[cfg(feature = "mongodb")]
    register_mongo(registry);
    #[cfg(feature = "maker")]
    makers::register(registry);
}

/// An instantiator service, with the methods that the bundle's
/// configuration calls. Each gives a new instantiator.
fn instantiator_value(instantiator: Instantiator) -> Value {
    ServiceObject::with_methods(
        Instantiator::CLASS,
        &[],
        Arc::new(instantiator),
        &[
            ("allowExtra", |subject, arguments| {
                let parameters = names(arguments, "allowExtra")?;
                let parameters: Vec<&str> = parameters.iter().map(String::as_str).collect();
                Ok(instantiator_value(subject.allow_extra(&parameters)))
            }),
            ("alwaysForce", |subject, arguments| {
                let properties = names(arguments, "alwaysForce")?;
                let properties: Vec<&str> = properties.iter().map(String::as_str).collect();
                Ok(instantiator_value(subject.always_force(&properties)))
            }),
        ],
    )
}

/// The `string ...$names` of a method of the instantiator.
fn names(arguments: &[Value], method: &str) -> StdResult<Vec<String>, Thrown> {
    arguments
        .iter()
        .enumerate()
        .map(|(i, name)| match name {
            Value::String(name) => Ok(name.to_string_lossy().into_owned()),
            other => Err(Thrown::new(
                "TypeError",
                format!(
                    "{}::{method}(): Argument #{} must be of type string, {} given",
                    Instantiator::CLASS,
                    i + 1,
                    other.debug_type()
                ),
                0,
            )),
        })
        .collect()
}

fn register_events(registry: &mut ClassRegistry) {
    add(registry, PersistedObjectsTracker::CLASS, |_arguments| {
        // the services resetter calls refresh()
        Ok(CallableObject::new(Arc::new(PersistedObjectsTracker))
            .with_methods(&["refresh"], |name, _arguments| {
                name.eq_ignore_ascii_case("refresh")
                    .then(|| PersistedObjectsTracker.refresh().map(|()| Value::Null))
            })
            .into_value())
    });

    add(registry, HookListenerFilter::CLASS, |arguments| {
        let class = HookListenerFilter::CLASS;
        let listener = match argument(arguments, 0, "listener") {
            Value::Array(listener) => listener,
            other => return Err(type_error(class, 0, "listener", "array", &other)),
        };
        let object_class = argument(arguments, 1, "objectClass")
            .to_php_string()
            .map(|class| class.to_string_lossy().into_owned())
            .filter(|class| !class.is_empty());
        let filter = HookListenerFilter::new(&listener, object_class).map_err(|e| error(&e))?;
        Ok(CallableObject::new(Arc::new(filter)).into_value())
    });
}

#[expect(clippy::too_many_lines, reason = "one constructor per service class")]
fn register_configuration(registry: &mut ClassRegistry) {
    add(registry, Configuration::CLASS, |arguments| {
        let class = Configuration::CLASS;
        let factories = required::<dyn FactoryRegistryInterface>(
            arguments,
            class,
            0,
            "factories",
            FactoryRegistry::INTERFACE,
        )?;
        let faker_adapter =
            required::<FakerAdapter>(arguments, class, 1, "fakerAdapter", FakerAdapter::CLASS)?;
        let instantiator = argument(arguments, 2, "instantiator");
        let instantiator = ServiceObject::<Instantiator>::of(&instantiator)
            .ok_or_else(|| type_error(class, 2, "instantiator", "callable", &instantiator))?;
        let persistence = match argument(arguments, 4, "persistence") {
            Value::Null => None,
            value => Some(
                ServiceObject::<PersistenceManager>::of(&value).ok_or_else(|| {
                    type_error(
                        class,
                        4,
                        "persistence",
                        "?Zenstruck\\Foundry\\Persistence\\PersistenceManager",
                        &value,
                    )
                })?,
            ),
        };
        let flush_once = argument(arguments, 5, "flushOnce").is_truthy();
        let event_dispatcher = match argument(arguments, 9, "eventDispatcher") {
            Value::Null => None,
            value => Some(value),
        };
        let in_memory_repository_registry =
            match argument(arguments, 6, "inMemoryRepositoryRegistry") {
                Value::Null => None,
                value => Some(
                    ServiceObject::<InMemoryRepositoryRegistry>::of(&value).ok_or_else(|| {
                        type_error(
                            class,
                            6,
                            "inMemoryRepositoryRegistry",
                            &format!("?{}", InMemoryRepositoryRegistry::CLASS),
                            &value,
                        )
                    })?,
                ),
            };
        let persisted_objects_tracker = match argument(arguments, 7, "persistedObjectsTracker") {
            Value::Null => None,
            value => Some(
                callable_of(&value)
                    .and_then(|object| object.downcast_ref::<PersistedObjectsTracker>().copied())
                    .ok_or_else(|| {
                        type_error(
                            class,
                            7,
                            "persistedObjectsTracker",
                            &format!("?{}", PersistedObjectsTracker::CLASS),
                            &value,
                        )
                    })?,
            ),
        };
        let stories =
            required::<StoryRegistry>(arguments, class, 3, "stories", StoryRegistry::CLASS)?;
        let configuration = Configuration::new(
            factories,
            faker_adapter,
            (*instantiator).clone().into(),
            stories,
            persistence,
            flush_once,
            event_dispatcher,
        )
        .with_in_memory_repository_registry(in_memory_repository_registry)
        .with_auto_refresh(
            persisted_objects_tracker,
            argument(arguments, 8, "enableAutoRefreshWithLazyObjects").is_truthy(),
        );
        Ok(ServiceObject::value(class, &[], Arc::new(configuration)))
    });

    add(registry, FakerAdapter::CLASS, |arguments| {
        let class = FakerAdapter::CLASS;
        let faker = required::<Generator>(arguments, class, 0, "faker", FAKER_GENERATOR)?;
        let from_config = optional_int(arguments, class, 1, "forcedFakerSeedFromConfig")?;
        let from_env = optional_int(arguments, class, 2, "forcedFakerSeedFromEnv")?;
        let manage_faker_seed = match argument(arguments, 3, "manageFakerSeed") {
            Value::Null => true,
            value => value.is_truthy(),
        };
        Ok(ServiceObject::value(
            class,
            &[],
            Arc::new(FakerAdapter::new(
                faker,
                from_config,
                from_env,
                manage_faker_seed,
            )),
        ))
    });

    add_static(
        registry,
        FAKER_FACTORY,
        "create",
        FAKER_GENERATOR,
        |_arguments| {
            Ok(ServiceObject::value(
                FAKER_GENERATOR,
                &[],
                Arc::new(Factory::create()),
            ))
        },
    );

    add_static(
        registry,
        Instantiator::CLASS,
        "withConstructor",
        Instantiator::CLASS,
        |_arguments| Ok(instantiator_value(Instantiator::with_constructor())),
    );

    add_static(
        registry,
        Instantiator::CLASS,
        "withoutConstructor",
        Instantiator::CLASS,
        |_arguments| Ok(instantiator_value(Instantiator::without_constructor())),
    );

    add(registry, StoryRegistry::CLASS, |arguments| {
        let stories = argument(arguments, 0, "stories");
        let global_stories = global_stories(&argument(arguments, 1, "globalStories"));
        let bundle_enabled = argument(arguments, 2, "bundleEnabled").is_truthy();
        let services: StoryServices = Box::new(move || {
            iterable_values(&stories)?
                .iter()
                .map(|value| {
                    let class = value
                        .as_object()
                        .map_or_else(String::new, |object| object.class().to_owned());
                    ServiceObject::<dyn Story>::of(value)
                        .map(|story| (class, story))
                        .ok_or_else(|| {
                            Thrown::new(
                                "TypeError",
                                format!("A {STORY} was expected, {} given.", value.debug_type()),
                                0,
                            )
                        })
                })
                .collect()
        });
        Ok(ServiceObject::value(
            StoryRegistry::CLASS,
            &[],
            Arc::new(StoryRegistry::new(services, global_stories, bundle_enabled)),
        ))
    });
    add(registry, InMemoryRepositoryRegistry::CLASS, |arguments| {
        let class = InMemoryRepositoryRegistry::CLASS;
        let locator = argument(arguments, 0, "inMemoryRepositories");
        if service_locator(&locator).is_none() {
            return Err(type_error(
                class,
                0,
                "inMemoryRepositories",
                SERVICE_LOCATOR_CLASS,
                &locator,
            ));
        }
        Ok(ServiceObject::value(
            class,
            &[],
            Arc::new(InMemoryRepositoryRegistry::new(Box::new(move |class| {
                in_memory_repository(&locator, class)
            }))),
        ))
    });
    add(registry, FactoryRegistry::CLASS, |arguments| {
        let factories = lazy_services(
            argument(arguments, 0, "factories"),
            ServiceObject::<dyn FactoryDefinition>::of,
        );
        Ok(ServiceObject::value(
            FactoryRegistry::CLASS,
            &[FactoryRegistry::INTERFACE],
            Arc::new(FactoryRegistry::new(factories)) as Arc<dyn FactoryRegistryInterface>,
        ))
    });
    add(registry, InMemoryFactoryRegistry::CLASS, |arguments| {
        let decorated = required::<dyn FactoryRegistryInterface>(
            arguments,
            InMemoryFactoryRegistry::CLASS,
            0,
            "decorated",
            FactoryRegistry::INTERFACE,
        )?;
        Ok(ServiceObject::value(
            InMemoryFactoryRegistry::CLASS,
            &[FactoryRegistry::INTERFACE],
            Arc::new(InMemoryFactoryRegistry::new(decorated)) as Arc<dyn FactoryRegistryInterface>,
        ))
    });
}

/// `iterable<BeforeFirstTestResetter>`.
fn before_first_test_resetters(resetters: Value) -> BeforeFirstTestResetters {
    lazy_services(resetters, |value| {
        ServiceObject::<ResetterService>::of(value)
            .and_then(|service| service.before_first_test.clone())
    })
}

fn register_load_fixtures_command(registry: &mut ClassRegistry) {
    add(registry, FixtureStoryResolver::CLASS, |arguments| {
        let class = FixtureStoryResolver::CLASS;
        let array = |position, name| match argument(arguments, position, name) {
            Value::Array(array) => Ok(array),
            other => Err(type_error(class, position, name, "array", &other)),
        };
        let resolver =
            FixtureStoryResolver::new(array(0, "fixtureStories")?, array(1, "groupedStories")?);
        Ok(ServiceObject::value(class, &[], Arc::new(resolver)))
    });

    add(registry, LoadFixturesCommand::CLASS, |arguments| {
        let class = LoadFixturesCommand::CLASS;
        let command = LoadFixturesCommand::command(
            required(
                arguments,
                class,
                0,
                "fixtureStoryResolver",
                FixtureStoryResolver::CLASS,
            )?,
            before_first_test_resetters(argument(arguments, 1, "databaseResetters")),
            required(
                arguments,
                class,
                3,
                "persistenceManager",
                PersistenceManager::CLASS,
            )?,
        )
        .map_err(|e| error(&e.into_thrown()))?;
        Ok(SharedCommand::new(command).to_value())
    });
}

fn register_persistence(registry: &mut ClassRegistry) {
    add(registry, PersistenceManager::CLASS, |arguments| {
        let class = PersistenceManager::CLASS;
        let strategies = lazy_services(
            argument(arguments, 0, "strategies"),
            ServiceObject::<dyn PersistenceStrategy>::of,
        );
        let reset_database_manager = required::<ResetDatabaseManager>(
            arguments,
            class,
            1,
            "resetDatabaseManager",
            ResetDatabaseManager::CLASS,
        )?;
        Ok(ServiceObject::value(
            class,
            &[],
            Arc::new(PersistenceManager::new(strategies, reset_database_manager)),
        ))
    });

    add(registry, ResetDatabaseManager::CLASS, |arguments| {
        let before_first =
            before_first_test_resetters(argument(arguments, 0, "beforeFirstTestResetters"));
        let before_each =
            lazy_services(argument(arguments, 1, "beforeEachTestResetter"), |value| {
                ServiceObject::<ResetterService>::of(value)
                    .and_then(|service| service.before_each_test.clone())
            });
        Ok(ServiceObject::value(
            ResetDatabaseManager::CLASS,
            &[],
            Arc::new(ResetDatabaseManager::new(before_first, before_each)),
        ))
    });

    add(registry, OrmV3PersistenceStrategy::CLASS, |arguments| {
        let strategy: Arc<dyn PersistenceStrategy> = Arc::new(OrmV3PersistenceStrategy::new(
            argument(arguments, 0, "registry"),
        ));
        Ok(ServiceObject::value(
            OrmV3PersistenceStrategy::CLASS,
            &[],
            strategy,
        ))
    });

    add(registry, SchemaDatabaseResetter::CLASS, |arguments| {
        let resetter = Arc::new(SchemaDatabaseResetter::new(
            argument(arguments, 0, "registry"),
            strings(arguments, 1, "managers"),
            strings(arguments, 2, "connections"),
        ));
        let service = ResetterService {
            before_first_test: Some(Arc::clone(&resetter) as Arc<dyn BeforeFirstTestResetter>),
            before_each_test: Some(resetter as Arc<dyn BeforeEachTestResetter>),
        };
        Ok(ServiceObject::value(
            SchemaDatabaseResetter::CLASS,
            &[ORM_RESETTER],
            Arc::new(service),
        ))
    });

    add(registry, AutoDatabaseResetter::CLASS, |arguments| {
        let resetter = Arc::new(AutoDatabaseResetter::new(
            argument(arguments, 0, "registry"),
            strings(arguments, 1, "managers"),
            strings(arguments, 2, "connections"),
            argument(arguments, 3, "dependencyFactory"),
        ));
        let service = ResetterService {
            before_first_test: Some(Arc::clone(&resetter) as Arc<dyn BeforeFirstTestResetter>),
            before_each_test: Some(resetter as Arc<dyn BeforeEachTestResetter>),
        };
        Ok(ServiceObject::value(
            AutoDatabaseResetter::CLASS,
            &[ORM_RESETTER],
            Arc::new(service),
        ))
    });
}

/// The services of `config/mongo.php`.
#[cfg(feature = "mongodb")]
fn register_mongo(registry: &mut ClassRegistry) {
    add(registry, MongoPersistenceStrategy::CLASS, |arguments| {
        let strategy: Arc<dyn PersistenceStrategy> = Arc::new(MongoPersistenceStrategy::new(
            argument(arguments, 0, "registry"),
        ));
        Ok(ServiceObject::value(
            MongoPersistenceStrategy::CLASS,
            &[],
            strategy,
        ))
    });

    add(registry, MongoSchemaResetter::CLASS, |arguments| {
        let resetter = MongoSchemaResetter::new(strings(arguments, 0, "managers"));
        let service = ResetterService {
            before_first_test: None,
            before_each_test: Some(Arc::new(resetter)),
        };
        Ok(ServiceObject::value(
            MongoSchemaResetter::CLASS,
            &[MONGO_RESETTER],
            Arc::new(service),
        ))
    });
}

/// The run-time constructors, for `adopt_implementations`.
#[must_use]
pub fn run_time_classes() -> ClassRegistry {
    let mut registry = ClassRegistry::new();
    register_classes(&mut registry);
    registry
}

/// `$container->get('.zenstruck_foundry.configuration')` as the
/// configuration.
///
/// # Errors
///
/// A `TypeError` for another value.
pub fn configuration_of(value: &Value) -> StdResult<Arc<Configuration>, Thrown> {
    ServiceObject::<Configuration>::of(value).ok_or_else(|| {
        Thrown::new(
            "TypeError",
            format!(
                "A {} was expected, {} given.",
                Configuration::CLASS,
                value.debug_type()
            ),
            0,
        )
    })
}

/// The container's error of a thrown error.
#[must_use]
pub fn container_error(e: &Thrown) -> Error {
    error(e)
}

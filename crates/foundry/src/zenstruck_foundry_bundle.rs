//! Port of Zenstruck\Foundry\ZenstruckFoundryBundle: the `zenstruck_foundry`
//! configuration tree, the service definitions it loads, and the bundle's
//! compiler pass (faker providers and hooks).
//!
//! What PHP decides with `class_exists()` and `is_a()` is decided by the
//! container's class registry. `PHP_VERSION_ID` is 8.4 (the oracle's
//! PHP). A kernel with symfony/maker-bundle needs the crate's feature
//! `maker`, one with `DoctrineMongoDBBundle` the feature `mongodb`.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry src/ZenstruckFoundryBundle.php src/ORM/ResetDatabase/ResetDatabaseMode.php src/Attribute/AsFixture.php src/Attribute/AsFoundryHook.php

#![expect(
    clippy::disallowed_types,
    reason = "attribute configurators are shared callables (Arc), as the container stores them"
)]

use std::result::Result as ConfigResult;
use std::sync::{Arc, MutexGuard, PoisonError};

use php2rs_compatibility_tools::value::object::EnumCase;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value, php_array};
use symfony_config::Error as ConfigError;
use symfony_config::definition::{ConfigurableInterface, DefinitionConfigurator};
use symfony_dependency_injection::class_metadata::{
    AttributeMetadata, ClassRegistry, Reflector, current_class_registry,
};
use symfony_dependency_injection::compiler::{
    CompilerPassInterface, Pass, PassType, attribute_argument,
};
use symfony_dependency_injection::container_builder::AttributeConfiguratorReflector;
use symfony_dependency_injection::extension::ConfigurableExtensionInterface;
use symfony_dependency_injection::kernel::AbstractBundleSubclass;
use symfony_dependency_injection::loader::configurator::ContainerConfigurator;
use symfony_dependency_injection::loader::{IgnoreErrors, PhpFile, SharedContainer};
use symfony_dependency_injection::{
    ContainerBuilder, ContainerInterface, Definition, Error, InvalidBehavior, Reference, Result,
};
use symfony_finder::{embedded, fs};
use symfony_http_kernel::bundle::AbstractBundle;

use crate::config::{self, MONGO_RESETTER, ORM_RESETTER};
use crate::configuration::{Configuration, Instance};
use crate::dependency_injection::{AsFixtureStoryCompilerPass, InMemoryCompilerPass};
use crate::services;

/// `ZenstruckFoundryBundle::class`.
pub const CLASS: &str = "Zenstruck\\Foundry\\ZenstruckFoundryBundle";

/// The package directory, relative to the embedded vendor directory.
const DIR: &str = "zenstruck/foundry";

/// The bundle's file, relative to the embedded vendor directory.
const FILE: &str = "zenstruck/foundry/src/ZenstruckFoundryBundle.php";

const FACTORY: &str = "Zenstruck\\Foundry\\Factory";
const STORY: &str = "Zenstruck\\Foundry\\Story";
const IN_MEMORY_REPOSITORY: &str = "Zenstruck\\Foundry\\InMemory\\InMemoryRepository";
const AS_FIXTURE: &str = "Zenstruck\\Foundry\\Attribute\\AsFixture";
const AS_FOUNDRY_HOOK: &str = "Zenstruck\\Foundry\\Attribute\\AsFoundryHook";
const EVENT: &str = "Zenstruck\\Foundry\\Object\\Event\\Event";
const HOOK_LISTENER_FILTER: &str = "Zenstruck\\Foundry\\Object\\Event\\HookListenerFilter";
const INSTANTIATOR: &str = "Zenstruck\\Foundry\\Object\\Instantiator";
const BEHAT_SERVICES_COMPILER_PASS: &str =
    "Zenstruck\\Foundry\\Test\\Behat\\DependencyInjection\\BehatServicesCompilerPass";
const RESET_DATABASE_MODE: &str = "Zenstruck\\Foundry\\ORM\\ResetDatabase\\ResetDatabaseMode";
const SCHEMA_DATABASE_RESETTER: &str =
    "Zenstruck\\Foundry\\ORM\\ResetDatabase\\SchemaDatabaseResetter";
const MIGRATE_DATABASE_RESETTER: &str =
    "Zenstruck\\Foundry\\ORM\\ResetDatabase\\MigrateDatabaseResetter";
const AUTO_DATABASE_RESETTER: &str = "Zenstruck\\Foundry\\ORM\\ResetDatabase\\AutoDatabaseResetter";

/// `ResetDatabaseMode`'s cases: name and value.
const RESET_DATABASE_MODES: [(&str, &str); 3] = [
    ("SCHEMA", "schema"),
    ("MIGRATE", "migrate"),
    ("AUTO", "auto"),
];

/// `ResetDatabaseMode::cases()`.
fn reset_database_mode_cases() -> Vec<EnumCase> {
    let declaration: Vec<(String, Option<Value>)> = RESET_DATABASE_MODES
        .iter()
        .map(|(name, value)| ((*name).to_owned(), Some(Value::from(*value))))
        .collect();
    EnumCase::declare(RESET_DATABASE_MODE, &declaration)
}

/// The value of a `ResetDatabaseMode` case (`->value`), or `None` for
/// another value.
fn reset_database_mode(value: &Value) -> Option<String> {
    let Value::Object(object) = value else {
        return None;
    };
    let case = object.downcast_ref::<EnumCase>()?;
    case.value()
        .and_then(Value::to_php_string)
        .map(|s| s.to_string_lossy().into_owned())
}

/// `final class ZenstruckFoundryBundle extends AbstractBundle implements
/// CompilerPassInterface`: the subclass's methods; [`Self::bundle`] is
/// `new ZenstruckFoundryBundle()`.
#[derive(Debug, Clone, Copy, Default)]
pub struct ZenstruckFoundryBundle;

impl ZenstruckFoundryBundle {
    /// `new ZenstruckFoundryBundle()`.
    pub fn bundle() -> AbstractBundle<Self> {
        let dir = embedded::embed(DIR, b"");
        embedded::embed(FILE, b"");
        let _ = config::php_files();
        // AbstractBundle::getPath(): dirname(__FILE__, 2)
        AbstractBundle::new(CLASS, Self).with_path(dir)
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "the container holds plain data, so a panic while it is locked leaves it usable"
)]
fn lock(container: &SharedContainer) -> MutexGuard<'_, ContainerBuilder> {
    container.lock().unwrap_or_else(PoisonError::into_inner)
}

fn get<'a>(array: &'a PhpArray, key: &str) -> &'a Value {
    array.get(&Key::from(key)).unwrap_or(&Value::Null)
}

fn array(array: &PhpArray, key: &str) -> PhpArray {
    get(array, key).as_array().cloned().unwrap_or_default()
}

fn string(value: &Value) -> String {
    value
        .to_php_string()
        .map_or_else(String::new, |s| s.to_string_lossy().into_owned())
}

fn trigger_deprecation(package: &str, version: &str, message: &str) {
    symfony_deprecation_contracts::trigger_deprecation(
        package.as_bytes(),
        version.as_bytes(),
        message.as_bytes(),
    );
}

impl ConfigurableInterface for ZenstruckFoundryBundle {
    #[expect(clippy::too_many_lines, reason = "upstream's tree, node by node")]
    fn configure(&self, definition: &DefinitionConfigurator) -> ConfigResult<(), ConfigError> {
        let children = definition.root_node().children();
        children
            .boolean_node("auto_refresh_proxies")?
            .info("Whether to auto-refresh proxies by default (https://symfony.com/bundles/ZenstruckFoundryBundle/current/index.html#auto-refresh)")
            .default_null()?
            .set_deprecated(
                "zenstruck/foundry",
                "2.0",
                "Since 2.0 auto_refresh_proxies defaults to true and this configuration has no effect.",
            )
            .end();
        children
            .boolean_node("enable_auto_refresh_with_lazy_objects")?
            .info(
                "Enable auto-refresh using PHP 8.4 lazy objects (cannot be enabled if PHP < 8.4).",
            )
            .default_null()?
            .validate()
            // $enableAutoRefreshWithLazyObjects && \PHP_VERSION_ID < 80400
            .if_true_with(|_| false)
            .then_invalid(
                "Cannot enable auto-refresh with lazy objects if not using at least PHP 8.4.",
            )
            .end()?
            .end();

        let faker = children
            .array_node("faker", None)?
            .add_defaults_if_not_set()
            .info("Configure the faker used by your factories.");
        let faker_children = faker.children();
        faker_children
            .scalar_node("locale")?
            .info("The default locale to use for faker.")
            .example(Value::from("fr_FR"))?
            .default_null()?
            .end();
        faker_children
            .scalar_node("seed")?
            .set_deprecated(
                "zenstruck/foundry",
                "2.4",
                "The \"faker.seed\" configuration is deprecated and will be removed in 3.0. Use environment variable \"FOUNDRY_FAKER_SEED\" instead.",
            )
            .info("Random number generator seed to produce the same fake values every run.")
            .example(Value::from("1234"))?
            .default_null()?
            .end();
        faker_children
            .boolean_node("manage_seed")?
            .info("Automatically manage faker seed to ensure consistent data between test runs.")
            .default_true()?
            .end();
        faker_children
            .scalar_node("service")?
            .info("Service id for custom faker instance.")
            .example(Value::from("my_faker"))?
            .default_null()?
            .end();
        faker_children.end().end();

        let instantiator = children
            .array_node("instantiator", None)?
            .add_defaults_if_not_set()
            .info("Configure the default instantiator used by your object factories.");
        let instantiator_children = instantiator.children();
        instantiator_children
            .boolean_node("use_constructor")?
            .info("Use the constructor to instantiate objects.")
            .default_true()?
            .end();
        instantiator_children
            .boolean_node("allow_extra_attributes")?
            .info("Whether or not to skip attributes that do not correspond to properties.")
            .default_false()?
            .end();
        instantiator_children
            .boolean_node("always_force_properties")?
            .info("Whether or not to skip setters and force set object properties (public/private/protected) directly.")
            .default_false()?
            .end();
        instantiator_children
            .scalar_node("service")?
            .info("Service id of your custom instantiator.")
            .example(Value::from("my_instantiator"))?
            .default_null()?
            .end();
        instantiator_children.end().end();

        children
            .array_node("global_state", None)?
            .info("Stories or invokable services to be loaded before each test.")
            .scalar_prototype()?
            .end()
            .end();

        let persistence = children
            .array_node("persistence", None)?
            .add_defaults_if_not_set();
        persistence
            .children()
            .boolean_node("flush_once")?
            .info("Flush only once per call of `PersistentObjectFactory::create()` in userland.")
            .default_false()?
            .end()
            .end()
            .end();

        let orm = children.array_node("orm", None)?.add_defaults_if_not_set();
        let orm_children = orm.children();
        orm_children
            .boolean_node("auto_persist")?
            .info("Automatically persist entities when created.")
            .default_true()?
            .set_deprecated(
                "zenstruck/foundry",
                "2.4",
                "Since 2.4 auto_persist defaults to true and this configuration has no effect.",
            )
            .end();
        let reset = orm_children
            .array_node("reset", None)?
            .add_defaults_if_not_set();
        let reset_children = reset.children();
        reset_children
            .array_node("connections", None)?
            .info("DBAL connections to reset with ResetDatabase trait")
            .default_value(Value::from(php_array!["default"]))?
            .scalar_prototype()?
            .end()
            .end();
        reset_children
            .array_node("entity_managers", None)?
            .info("Entity Managers to reset with ResetDatabase trait")
            .default_value(Value::from(php_array!["default"]))?
            .scalar_prototype()?
            .end()
            .end();
        let mut mode_values = vec![Value::Null];
        mode_values.extend(
            reset_database_mode_cases()
                .into_iter()
                .map(|c| Value::Object(c.object())),
        );
        mode_values.extend(
            RESET_DATABASE_MODES
                .iter()
                .map(|(_, value)| Value::from(*value)),
        );
        reset_children
            .enum_node("mode")?
            .info("Reset mode to use with ResetDatabase trait (\"auto\" migrates if the app has migrations, otherwise resets the schema)")
            .default_null()?
            .before_normalization()
            .if_string()
            .then(|mode| {
                // ResetDatabaseMode::tryFrom($mode) ?? $mode
                let name = string(&mode);
                Ok(reset_database_mode_cases()
                    .into_iter()
                    .find(|case| case.value().is_some_and(|v| string(v) == name))
                    .map_or(mode, |case| Value::Object(case.object())))
            })
            .end()?
            .values(mode_values)?
            .end();
        let migrations = reset_children
            .array_node("migrations", None)?
            .add_defaults_if_not_set();
        migrations
            .children()
            .array_node("configurations", None)?
            .info("Migration configurations")
            .default_value(Value::from(PhpArray::new()))?
            .scalar_prototype()?
            .end()
            .validate()
            .if_true_with(|configuration_files: &Value| {
                configuration_files
                    .as_array()
                    .into_iter()
                    .flat_map(PhpArray::values)
                    .any(|file| !fs::is_file(string(file).as_bytes()))
            })
            .then_invalid("At least one migrations configuration file does not exist.")
            .end()?
            .end()
            .end()
            .end();
        reset_children
            .end()
            .validate()
            .if_true_with(|reset: &Value| {
                let Some(reset) = reset.as_array() else {
                    return false;
                };
                reset_database_mode(get(reset, "mode")).as_deref() == Some("auto")
                    && !array(&array(reset, "migrations"), "configurations").is_empty()
            })
            .then_invalid("\"migrations.configurations\" cannot be used with the \"auto\" reset mode, use \"migrate\" instead.")
            .end()?
            .end();
        orm_children.end().end();

        let mongo = children
            .array_node("mongo", None)?
            .add_defaults_if_not_set();
        let mongo_children = mongo.children();
        mongo_children
            .boolean_node("auto_persist")?
            .info("Automatically persist documents when created.")
            .default_true()?
            .set_deprecated(
                "zenstruck/foundry",
                "2.4",
                "Since 2.4 auto_persist defaults to true and this configuration has no effect.",
            )
            .end();
        mongo_children
            .array_node("reset", None)?
            .add_defaults_if_not_set()
            .children()
            .array_node("document_managers", None)?
            .info("Document Managers to reset with ResetDatabase trait")
            .default_value(Value::from(php_array!["default"]))?
            .scalar_prototype()?
            .end()
            .end()
            .end()
            .end();
        mongo_children.end().end();

        let make_factory = children
            .array_node("make_factory", None)?
            .add_defaults_if_not_set();
        let make_factory_children = make_factory.children();
        make_factory_children
            .scalar_node("default_namespace")?
            .info("Default namespace where factories will be created by maker.")
            .default_value(Value::from("Factory"))?
            .cannot_be_empty()?
            .end();
        make_factory_children
            .boolean_node("add_hints")?
            .info("Add \"beginner\" hints in the created factory.")
            .default_true()?
            .end();
        make_factory_children.end().end();

        children
            .array_node("make_story", None)?
            .add_defaults_if_not_set()
            .children()
            .scalar_node("default_namespace")?
            .info("Default namespace where stories will be created by maker.")
            .default_value(Value::from("Story"))?
            .cannot_be_empty()?
            .end()
            .end()
            .end();
        children.end();
        Ok(())
    }

    fn file_name(&self) -> Vec<u8> {
        format!("vendor://{FILE}").into_bytes()
    }
}

impl ConfigurableExtensionInterface for ZenstruckFoundryBundle {
    fn prepend_extension(
        &self,
        _configurator: &ContainerConfigurator,
        _container: &SharedContainer,
    ) -> Result<()> {
        Ok(())
    }

    fn load_extension(
        &self,
        config: &PhpArray,
        configurator: &ContainerConfigurator,
        container: &SharedContainer,
    ) -> Result<()> {
        {
            let mut c = lock(container);
            c.register_for_autoconfiguration(FACTORY)
                .add_tag("foundry.factory", PhpArray::new());
            c.register_for_autoconfiguration(STORY)
                .add_tag("foundry.story", PhpArray::new());
        }

        import(configurator, "../config/services.php")?;

        configure_instantiator(&array(config, "instantiator"), &mut lock(container))?;
        configure_faker(&array(config, "faker"), &mut lock(container))?;
        configure_global_state(&array(config, "global_state"), &lock(container))?;
        configure_makers(configurator, container, config)?;
        configure_persistence(container, configurator, config)?;
        configure_in_memory(configurator, container)?;
        configure_fixtures_story(&mut lock(container));
        configure_auto_refresh_with_lazy_objects(
            &mut lock(container),
            get(config, "enable_auto_refresh_with_lazy_objects"),
        )?;

        let mut c = lock(container);
        let classes = c.class_registry();
        c.register_attribute_for_autoconfiguration_with_reflector(
            AS_FOUNDRY_HOOK,
            Arc::new(
                move |definition: &Definition,
                      attribute: &AttributeMetadata,
                      reflector: &Reflector| {
                    as_foundry_hook(definition, attribute, reflector, &classes)
                },
            ),
            AttributeConfiguratorReflector::Typed(vec!["ReflectionMethod".to_owned()]),
        );
        drop(c);
        Ok(())
    }

    fn php_files(&self) -> Vec<(String, PhpFile)> {
        config::php_files()
    }
}

impl AbstractBundleSubclass for ZenstruckFoundryBundle {
    fn build(&self, container: &mut ContainerBuilder) -> Result<()> {
        // Rust only: the bundle's run-time classes get their Rust
        // constructors, as PHP's autoloader finds them once the bundle is
        // installed.
        let mut classes = (*container.class_registry()).clone();
        let run_time_classes = services::run_time_classes();
        classes.adopt_implementations(&run_time_classes);
        // fakerphp/faker's classes, which PHP autoloads when the
        // container is first used (compiling it loads none of them).
        for class in services::AUTOLOADED_CLASSES {
            if classes.class(class).is_none()
                && let Some(metadata) = run_time_classes.class(class)
            {
                classes.add_class((*metadata).clone());
            }
        }
        container.set_class_registry(Arc::new(classes));

        container.add_compiler_pass(
            Pass::new(ZenstruckFoundryBundlePass),
            PassType::BeforeOptimization,
            0,
        )?;
        container.add_compiler_pass(
            Pass::new(InMemoryCompilerPass),
            PassType::BeforeOptimization,
            0,
        )?;
        container.add_compiler_pass(
            Pass::new(AsFixtureStoryCompilerPass),
            PassType::BeforeOptimization,
            0,
        )?;

        if container
            .class_registry()
            .class(BEHAT_SERVICES_COMPILER_PASS)
            .is_some()
        {
            return Err(Error::logic(format!(
                "\"{BEHAT_SERVICES_COMPILER_PASS}\" (zenstruck/foundry-behat) is not ported."
            )));
        }
        Ok(())
    }

    /// `boot()`: boots Foundry with the application's configuration,
    /// when it is not booted yet.
    fn boot(&self, container: Option<&Arc<dyn ContainerInterface>>) -> Result<()> {
        if let Some(container) = container
            && !Configuration::is_booted()
        {
            let configuration = container
                .get(
                    ".zenstruck_foundry.configuration",
                    InvalidBehavior::Exception,
                )?
                .unwrap_or_default();
            Configuration::boot(Instance::Configuration(
                services::configuration_of(&configuration)
                    .map_err(|e| services::container_error(&e))?,
            ));
        }
        Ok(())
    }
}

/// `$container->addCompilerPass($this)`: the bundle's `process()`.
#[derive(Debug, Clone, Copy, Default)]
pub struct ZenstruckFoundryBundlePass;

impl CompilerPassInterface for ZenstruckFoundryBundlePass {
    fn class(&self) -> &str {
        CLASS
    }

    fn process(&mut self, container: &mut ContainerBuilder) -> Result<()> {
        // faker providers
        let providers: Vec<String> = container
            .find_tagged_service_ids("foundry.faker_provider", false)?
            .keys()
            .map(str::to_owned)
            .collect();
        for id in providers {
            container
                .get_definition(".zenstruck_foundry.faker")?
                .add_method_call(
                    "addProvider",
                    php_array![Reference::new(id.as_str())],
                    false,
                )?;
        }

        // events
        let mut i = 0;
        let hooks: Vec<(String, PhpArray)> = container
            .find_tagged_service_ids("foundry.hook", false)?
            .iter()
            .map(|(id, tags)| (id.to_owned(), tags.clone()))
            .collect();
        for (id, tags) in hooks {
            for tag in tags.values() {
                let tag = tag.as_array().cloned().unwrap_or_default();
                let event = string(get(&tag, "event"));
                let definition = container.set_definition(
                    &format!("foundry.hook.{event}.{i}"),
                    Definition::new(Some(HOOK_LISTENER_FILTER), PhpArray::new()),
                )?;
                definition
                    .set_argument(
                        0,
                        php_array![Reference::new(id.as_str()), get(&tag, "method").clone()],
                    )
                    .set_argument(1, get(&tag, "class").clone())
                    .add_tag(
                        "kernel.event_listener",
                        php_array!["event" => event.as_str()],
                    );

                i += 1;
            }
        }
        Ok(())
    }
}

fn import(configurator: &ContainerConfigurator, resource: &str) -> Result<()> {
    configurator.import(resource, None, IgnoreErrors::Bool(false), &Value::Null)
}

/// `configureGlobalState($values, $container)`.
fn configure_global_state(values: &PhpArray, container: &ContainerBuilder) -> Result<()> {
    let registry = container.class_registry();
    let values = PhpArray::list(values.values().map(|v| {
        let v = string(v);
        if registry.is_a(&v, STORY) {
            Value::from(v)
        } else {
            Value::from(Reference::new(v.as_str()))
        }
    }));

    container
        .get_definition(".zenstruck_foundry.story_registry")?
        .replace_argument(1, Value::Array(values))?;
    Ok(())
}

/// `configureInstantiator($config, $container)`.
fn configure_instantiator(config: &PhpArray, container: &mut ContainerBuilder) -> Result<()> {
    if get(config, "service").is_truthy() {
        container.set_alias(
            ".zenstruck_foundry.instantiator",
            string(get(config, "service")).as_str(),
        )?;
        return Ok(());
    }

    if !get(config, "use_constructor").is_truthy() {
        container
            .get_definition(".zenstruck_foundry.instantiator")?
            .set_factory(php_array![INSTANTIATOR, "withoutConstructor"]);
    }

    if get(config, "allow_extra_attributes").is_truthy() {
        container
            .get_definition(".zenstruck_foundry.instantiator")?
            .add_method_call("allowExtra", PhpArray::new(), true)?;
    }

    if get(config, "always_force_properties").is_truthy() {
        container
            .get_definition(".zenstruck_foundry.instantiator")?
            .add_method_call("alwaysForce", PhpArray::new(), true)?;
    }
    Ok(())
}

/// `configureFaker($config, $container)`.
fn configure_faker(config: &PhpArray, container: &mut ContainerBuilder) -> Result<()> {
    container.set_parameter("zenstruck_foundry.faker.seed", get(config, "seed").clone())?;
    container.set_parameter(
        "zenstruck_foundry.faker.manage_seed",
        get(config, "manage_seed").clone(),
    )?;

    if get(config, "service").is_truthy() {
        container.set_alias(
            ".zenstruck_foundry.faker",
            string(get(config, "service")).as_str(),
        )?;
        return Ok(());
    }

    let definition = container.get_definition(".zenstruck_foundry.faker")?;

    if get(config, "locale").is_truthy() {
        definition.add_argument(get(config, "locale").clone());
    }
    Ok(())
}

fn bundles(container: &SharedContainer) -> Result<PhpArray> {
    Ok(lock(container)
        .get_parameter("kernel.bundles")?
        .as_array()
        .cloned()
        .unwrap_or_default())
}

/// `configureMakers($configurator, $container, $config)`.
fn configure_makers(
    configurator: &ContainerConfigurator,
    container: &SharedContainer,
    config: &PhpArray,
) -> Result<()> {
    let bundles = bundles(container)?;

    if !bundles.contains_key(&Key::from("MakerBundle")) {
        return import(configurator, "../config/command_stubs.php");
    }

    if cfg!(not(feature = "maker")) {
        return Err(Error::logic(
            "MakerBundle needs the feature \"maker\" of php2rs-zenstruck-foundry.",
        ));
    }

    import(configurator, "../config/makers.php")?;

    let mut c = lock(container);
    let make_factory = array(config, "make_factory");
    c.get_definition(".zenstruck_foundry.maker.factory")?
        .set_argument(
            "$defaultNamespace",
            get(&make_factory, "default_namespace").clone(),
        )
        .set_argument("$addHints", get(&make_factory, "add_hints").clone());

    c.get_definition(".zenstruck_foundry.maker.story")?
        .set_argument(
            "$defaultNamespace",
            get(&array(config, "make_story"), "default_namespace").clone(),
        );

    let doctrine = bundles.contains_key(&Key::from("DoctrineBundle"));
    let mongo = bundles.contains_key(&Key::from("DoctrineMongoDBBundle"));

    if !doctrine {
        c.remove_definition(".zenstruck_foundry.maker.factory.orm_default_properties_guesser");
    }

    if !mongo {
        c.remove_definition(".zenstruck_foundry.maker.factory.odm_default_properties_guesser");
    }

    if !doctrine && !mongo {
        c.remove_definition(
            ".zenstruck_foundry.maker.factory.doctrine_scalar_fields_default_properties_guesser",
        );
    }

    c.get_definition(".zenstruck_foundry.maker.factory.generator")?
        .set_argument(
            "$forceProperties",
            get(&array(config, "instantiator"), "always_force_properties").clone(),
        );
    drop(c);
    Ok(())
}

/// `configurePersistence($container, $configurator, $config)`.
fn configure_persistence(
    container: &SharedContainer,
    configurator: &ContainerConfigurator,
    config: &PhpArray,
) -> Result<()> {
    let flush_once = get(&array(config, "persistence"), "flush_once").clone();
    if matches!(flush_once, Value::Bool(false)) {
        trigger_deprecation(
            "zenstruck/foundry",
            "2.5",
            "Not setting \"zenstruck_foundry.persistence.flush_once\" to true is deprecated. This option will be forced to true in 3.0",
        );
    }

    lock(container).set_parameter("zenstruck_foundry.persistence.flush_once", flush_once)?;

    let bundles = bundles(container)?;
    let doctrine = bundles.contains_key(&Key::from("DoctrineBundle"));
    let mongo = bundles.contains_key(&Key::from("DoctrineMongoDBBundle"));

    if doctrine || mongo {
        import(configurator, "../config/persistence.php")?;
    } else {
        return Ok(());
    }

    if doctrine {
        configure_orm(configurator, container, &array(config, "orm"))?;
    }

    if mongo {
        configure_mongo(configurator, container, &array(config, "mongo"))?;
    }
    Ok(())
}

/// `configureOrm($configurator, $container, $ormConfig)`.
fn configure_orm(
    configurator: &ContainerConfigurator,
    container: &SharedContainer,
    orm_config: &PhpArray,
) -> Result<()> {
    import(configurator, "../config/orm.php")?;

    let reset = array(orm_config, "reset");
    let c = lock(container);
    c.get_definition(".zenstruck_foundry.persistence.database_resetter.orm.abstract")?
        .replace_argument("$managers", get(&reset, "entity_managers").clone())?
        .replace_argument("$connections", get(&reset, "connections").clone())?;

    let mode = reset_database_mode(get(&reset, "mode")).unwrap_or_else(|| {
        trigger_deprecation(
            "zenstruck/foundry",
            "2.15",
            "Not setting a value for \"zenstruck_foundry.orm.reset.mode\" is deprecated. Its default value will change from \"schema\" to \"auto\" in 3.0.",
        );
        "schema".to_owned()
    });

    let configurations = get(&array(&reset, "migrations"), "configurations").clone();
    if mode == "schema" && configurations.is_truthy() {
        trigger_deprecation(
            "zenstruck/foundry",
            "2.15",
            "Setting \"zenstruck_foundry.orm.reset.migrations.configurations\" with the \"schema\" reset mode is deprecated and will throw in 3.0. These configurations are only used by the \"migrate\" reset mode.",
        );
    }

    let resetter = c.get_definition(ORM_RESETTER)?;
    resetter.set_class(Some(match mode.as_str() {
        "migrate" => MIGRATE_DATABASE_RESETTER,
        "auto" => AUTO_DATABASE_RESETTER,
        _ => SCHEMA_DATABASE_RESETTER,
    }));

    if mode == "auto" {
        resetter.replace_argument(
            "$dependencyFactory",
            Value::from(Reference::with_behavior(
                "doctrine.migrations.dependency_factory",
                InvalidBehavior::Null,
            )),
        )?;
    }

    if mode == "migrate" {
        resetter.replace_argument("$configurations", configurations)?;
    }
    drop(c);
    Ok(())
}

/// `configureMongo($configurator, $container, $mongoConfig)`.
fn configure_mongo(
    configurator: &ContainerConfigurator,
    container: &SharedContainer,
    mongo_config: &PhpArray,
) -> Result<()> {
    if cfg!(not(feature = "mongodb")) {
        return Err(Error::logic(
            "DoctrineMongoDBBundle needs the feature \"mongodb\" of php2rs-zenstruck-foundry.",
        ));
    }

    import(configurator, "../config/mongo.php")?;

    let managers = get(&array(mongo_config, "reset"), "document_managers").clone();
    lock(container)
        .get_definition(MONGO_RESETTER)?
        .replace_argument(0, managers)?;
    Ok(())
}

/// `configureInMemory($configurator, $container)`.
fn configure_in_memory(
    configurator: &ContainerConfigurator,
    container: &SharedContainer,
) -> Result<()> {
    import(configurator, "../config/in_memory.php")?;
    lock(container)
        .register_for_autoconfiguration(IN_MEMORY_REPOSITORY)
        .add_tag("foundry.in_memory.repository", PhpArray::new());
    Ok(())
}

/// `configureFixturesStory($container)`.
fn configure_fixtures_story(container: &mut ContainerBuilder) {
    let classes = container.class_registry();
    container.register_attribute_for_autoconfiguration_with_reflector(
        AS_FIXTURE,
        Arc::new(
            move |definition: &Definition, attribute: &AttributeMetadata, reflector: &Reflector| {
                as_fixture(definition, attribute, reflector, &classes)
            },
        ),
        AttributeConfiguratorReflector::Typed(vec!["ReflectionClass".to_owned()]),
    );
}

/// The classes `is_a()` sees: those of the service being made, else the
/// container's (`classes`, when the extension loaded).
fn class_registry(classes: &Arc<ClassRegistry>) -> Option<Arc<ClassRegistry>> {
    current_class_registry().or_else(|| Some(Arc::clone(classes)))
}

/// The `#[AsFixture]` configurator.
fn as_fixture(
    definition: &Definition,
    attribute: &AttributeMetadata,
    reflector: &Reflector,
    classes: &Arc<ClassRegistry>,
) -> Result<()> {
    let Reflector::Class(class) = reflector else {
        return Ok(());
    };
    let registry: Option<Arc<ClassRegistry>> = class_registry(classes);
    let is_story = registry.is_some_and(|r| class.name != STORY && r.is_a(&class.name, STORY));
    if !is_story {
        return Err(Error::logic(format!(
            "Only stories can be marked with \"{AS_FIXTURE}\" attribute, class \"{}\" is not a story.",
            class.name
        )));
    }

    definition.add_tag(
        "foundry.story.fixture",
        php_array![
            "name" => attribute_argument(attribute, 0, "name").unwrap_or(Value::Null),
            "groups" => attribute_argument(attribute, 1, "groups").unwrap_or_else(|| Value::from(PhpArray::new())),
        ],
    );
    Ok(())
}

/// The `#[AsFoundryHook]` configurator.
fn as_foundry_hook(
    definition: &Definition,
    attribute: &AttributeMetadata,
    reflector: &Reflector,
    classes: &Arc<ClassRegistry>,
) -> Result<()> {
    let Reflector::Method { class, method } = reflector else {
        return Ok(());
    };
    let registry = class_registry(classes);
    let parameter_type = (method.parameters.len() == 1)
        .then(|| method.parameters[0].type_.clone())
        .flatten()
        .filter(|t| !t.contains('|') && !t.contains('&'))
        .map(|t| t.trim_start_matches('?').to_owned());
    let event_type = parameter_type.filter(|t| {
        registry
            .as_ref()
            .is_some_and(|r| t == EVENT || r.is_a(t, EVENT))
    });
    let Some(event_type) = event_type else {
        return Err(Error::logic(format!(
            "In order to use \"{AS_FOUNDRY_HOOK}\" attribute, method \"{}::{}()\" must have a single parameter that is a subclass of \"{EVENT}\".",
            class.name, method.name
        )));
    };
    definition.add_tag(
        "foundry.hook",
        php_array![
            "class" => attribute_argument(attribute, 0, "objectClass").unwrap_or(Value::Null),
            "method" => method.name.as_str(),
            "event" => event_type.as_str(),
        ],
    );
    Ok(())
}

/// `configureAutoRefreshWithLazyObjects($container, $enableAutoRefreshWithLazyObjects)`.
fn configure_auto_refresh_with_lazy_objects(
    container: &mut ContainerBuilder,
    enable_auto_refresh_with_lazy_objects: &Value,
) -> Result<()> {
    container.set_parameter(
        "zenstruck_foundry.enable_auto_refresh_with_lazy_objects",
        if enable_auto_refresh_with_lazy_objects.is_null() {
            Value::Bool(false)
        } else {
            enable_auto_refresh_with_lazy_objects.clone()
        },
    )?;

    // PHP_VERSION_ID >= 80400
    if enable_auto_refresh_with_lazy_objects.is_null() {
        trigger_deprecation(
            "zenstruck/foundry",
            "2.7",
            "Not setting a value for \"zenstruck_foundry.enable_auto_refresh_with_lazy_objects\" is deprecated. This option will be forced to true in 3.0.",
        );
    }

    if container.has(".foundry.persistence.objects_tracker")
        && !enable_auto_refresh_with_lazy_objects.is_truthy()
    {
        container.remove_definition(".foundry.persistence.objects_tracker");
    }
    Ok(())
}

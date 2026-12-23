//! Foundry's test kernel: tests/Fixture/FoundryTestKernel.php and
//! tests/Fixture/TestKernel.php, with their bundles (`MakerBundle` from
//! php2rust-symfony-maker-bundle), on the classes PHP declared when `data/kernel.json` was recorded
//! (`scripts/record.sh kernel`), with the Rust constructors of the
//! services the tests make. [`kernel_test_case()`] is a `KernelTestCase`
//! (`KERNEL_CLASS` is `TestKernel`, upstream's phpunit.xml.dist). The
//! reset-database suite has a kernel of its own
//! ([`RESET_DATABASE_KERNEL_CLASS`]), on the same base.
//!
//! The environment is upstream's `.env`: an SQLite `DATABASE_URL`
//! (`hasORM()`), no DAMA bundle, no PHP 8.4 lazy objects. `MONGO_URL` is
//! empty (`hasMongo()`) but in the tests that `use RequiresMongo`, which
//! take it from the process's environment ([`globals_with_mongo()`]): the
//! other tests need no server.
//!
//! The first kernel of a configuration compiles its container and the next
//! ones load it from the process's [`ContainerCache`], as PHP loads the
//! file it dumped to the cache directory. PHP's tests have one
//! configuration per environment and process; here the cache directory
//! also names the features the test's variables turn on.
//!
//! The project directory is a directory under the system's temporary one,
//! with an empty file for each class PHP loaded from the package (the
//! mapping drivers find the entities and documents by their files; a
//! controller's file declares its class, for the attribute routes) and the
//! configuration files of `tests/Fixture/config`. The controllers and the
//! command are in [`app`].
//!
//! Upstream: zenstruck/foundry tests/Fixture/FoundryTestKernel.php tests/Fixture/TestKernel.php tests/Fixture/ResetDatabase/ResetDatabaseTestKernel.php

#![expect(
    clippy::disallowed_types,
    reason = "the kernel API shares bundles and the class registry (Arc), as PHP shares objects"
)]

pub mod app;
pub mod browser;
pub mod foundry_test;
pub mod own_process;
pub mod services;
mod timing;

use std::io::Write as _;
use std::path::Path;
use std::result::Result as StdResult;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, Once, PoisonError};
use std::{env, fs, io, process, thread};

use ::foundry::ZenstruckFoundryBundle;
use doctrine_bundle::DoctrineBundle;
use doctrine_mongodb_bundle::DoctrineMongoDBBundle;
use maker_bundle::MakerBundle;
use php_value::{Key, PhpArray, Value, php_array};
use serde_json::Value as Json;
use symfony_config::loader::LoaderInterface;
use symfony_config::{Error as ConfigError, composer};
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_dependency_injection::exception::{Error, ErrorKind, Result};
use symfony_dependency_injection::kernel::{
    AbstractKernel, BundleClasses, BundleInterface, ContainerCache, KernelInterface as _,
};
use symfony_dependency_injection::loader::configurator::ContainerConfigurator;
use symfony_dependency_injection::loader::{SharedContainer, lock};
use symfony_dependency_injection::{env_var_classes, recorded_classes, service_locator};
use symfony_doctrine_bridge::test::recorded_classes as doctrine_recorded_classes;
use symfony_dotenv::Globals;
use symfony_finder::fs::realpath;
use symfony_framework_bundle::FrameworkBundle;
use symfony_framework_bundle::dependency_injection::configuration::Platform;
use symfony_framework_bundle::kernel::{MicroAppKernel, MicroKernel, MicroKernelSubclass, micro};
use symfony_framework_bundle::test::{
    KernelTestCase, KernelTestCaseHooks, TestKernel as BootedKernel,
};
use symfony_http_kernel::kernel::{Kernel, KernelMethods as _};
use symfony_routing::loader::configurator::RoutingConfigurator;

use crate::fixture::documents;
use crate::fixture::reset_database::{
    DOCTRINE_MIDDLEWARE, MONGO_RESETTER_DECORATOR, ORM_RESETTER_DECORATOR,
};
use crate::fixture::stories::{GLOBAL_INVOKABLE_SERVICE, GLOBAL_STORY};

/// `data/kernel.json`.
pub static DATA: LazyLock<Json> = LazyLock::new(|| {
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/kernel.json"
    ))
    .expect("tests/data/kernel.json");
    serde_json::from_str(&text).expect("JSON")
});

/// Where `ROOT` is here: a directory under the system's temporary one.
pub static ROOT: LazyLock<String> = LazyLock::new(|| {
    let dir = env::temp_dir().join(format!("zenstruck-foundry-kernel-{}", process::id()));
    fs::create_dir_all(&dir).expect("root");
    let real = realpath(dir.to_string_lossy().as_bytes()).expect("realpath");
    String::from_utf8_lossy(&real).replace('\\', "/")
});

/// The kernel's project directory (`ROOT/project` in the recording).
pub fn project_dir() -> String {
    format!("{}/project", *ROOT)
}

/// `TestKernel::class`.
pub const KERNEL_CLASS: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\TestKernel";

/// `ResetDatabaseTestKernel::class`.
pub const RESET_DATABASE_KERNEL_CLASS: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\ResetDatabase\\ResetDatabaseTestKernel";

/// `ChangeCascadePersistOnLoadClassMetadataListener::class`.
pub const CASCADE_LISTENER: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineCascadeRelationship\\ChangeCascadePersistOnLoadClassMetadataListener";

/// The configuration files of `tests/Fixture/config` the kernel loads for
/// an environment other than `test`.
const CONFIGS: [(&str, &str); 15] = [
    (
        "always_force",
        include_str!("../fixture/config/always_force.yaml"),
    ),
    (
        "disable_flush_once",
        include_str!("../fixture/config/disable_flush_once.yaml"),
    ),
    (
        "enable_auto_refresh_with_lazy_objects",
        include_str!("../fixture/config/enable_auto_refresh_with_lazy_objects.yaml"),
    ),
    (
        "faker_custom_service",
        include_str!("../fixture/config/faker_custom_service.yaml"),
    ),
    (
        "faker_seed_env_var",
        include_str!("../fixture/config/faker_seed_env_var.yaml"),
    ),
    (
        "faker_seed_legacy_config",
        include_str!("../fixture/config/faker_seed_legacy_config.yaml"),
    ),
    (
        "faker_seed_not_managed",
        include_str!("../fixture/config/faker_seed_not_managed.yaml"),
    ),
    (
        "maker_jsonb",
        include_str!("../fixture/config/maker_jsonb.yaml"),
    ),
    (
        "maker_no_hints",
        include_str!("../fixture/config/maker_no_hints.yaml"),
    ),
    (
        "stories_as_fixture_unique",
        include_str!("../fixture/config/stories_as_fixture_unique.yaml"),
    ),
    (
        "stories_as_fixtures",
        include_str!("../fixture/config/stories_as_fixtures.yaml"),
    ),
    (
        "stories_as_fixtures_with_failure",
        include_str!("../fixture/config/stories_as_fixtures_with_failure.yaml"),
    ),
    (
        "story_fixture_and_global_state",
        include_str!("../fixture/config/story_fixture_and_global_state.yaml"),
    ),
    (
        "story_fixture_with_group_name_collision",
        include_str!("../fixture/config/story_fixture_with_group_name_collision.yaml"),
    ),
    (
        "story_fixture_with_name_collision",
        include_str!("../fixture/config/story_fixture_with_name_collision.yaml"),
    ),
];

/// The project directory and the vendor directory: an empty file for each
/// class PHP loaded (the mapping driver finds the entities by their files,
/// `FrameworkBundle` globs the validator's constraints), and the
/// configuration files.
fn write_project() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        for class in DATA["classes"].as_array().expect("classes") {
            let Some(file) = class["file"].as_str() else {
                continue;
            };
            let path = file.replace("ROOT", &ROOT);
            let path = Path::new(&path);
            fs::create_dir_all(path.parent().expect("directory")).expect("directory");
            fs::write(path, class_file(class, file)).expect("class file");
        }
        let config = format!("{}/tests/Fixture/config", project_dir());
        fs::create_dir_all(&config).expect("config");
        for (environment, contents) in CONFIGS {
            fs::write(format!("{config}/{environment}.yaml"), contents).expect("config file");
        }
        fs::write(format!("{}/composer.json", project_dir()), b"{}").expect("composer.json");
    });
}

/// What a class's file holds here: nothing, or the class's declaration for
/// a controller (`AttributeFileLoader::findClass()` reads it).
fn class_file(class: &Json, file: &str) -> String {
    if !file.contains("/tests/Fixture/App/Controller/") {
        return String::new();
    }
    let (namespace, name) = class["name"]
        .as_str()
        .and_then(|name| name.rsplit_once('\\'))
        .expect("a namespaced controller");
    format!("<?php\n\nnamespace {namespace};\n\nfinal class {name}\n{{\n}}\n")
}

/// The fixture classes, declared in the ORM's, the ODM's and persistence's
/// registries (their method bodies are the fixtures').
pub fn declare_fixture_classes() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        doctrine_recorded_classes::declare(
            &serde_json::json!({ "classes": DATA["orm_classes"] })
                .to_string()
                .replace("ROOT", &ROOT),
        )
        .expect("orm classes");
        services::register_id_generators();
        documents::declare();
    });
}

/// [`classes()`], read once.
static CLASSES: LazyLock<Arc<ClassRegistry>> = LazyLock::new(|| Arc::new(classes()));

/// The classes PHP declared, with the Rust constructors of the services
/// the tests make.
fn classes() -> ClassRegistry {
    let mut registry = recorded_classes::registry(&DATA["classes"], &ROOT);
    env_var_classes::register_classes(&mut registry);
    service_locator::register_classes(&mut registry);
    registry.adopt_implementations(&symfony_framework_bundle::run_time_classes());
    services::register_classes(&mut registry);
    registry
}

/// `vendor/composer/installed.php` of the recorded install.
fn install() {
    let versions = recorded_classes::installed_versions(&DATA["versions"]);
    composer::set_installed_versions(versions.iter().map(|(n, v)| (n.as_str(), v.as_deref())));
}

/// The PHP extensions and `OPENSSL_CIPHER_*` constants of the recording.
fn platform() -> Platform {
    Platform {
        extensions: DATA["platform"]["extensions"]
            .as_array()
            .expect("extensions")
            .iter()
            .filter_map(|e| e.as_str().map(str::to_owned))
            .collect(),
        openssl_ciphers: DATA["platform"]["openssl_ciphers"]
            .as_object()
            .expect("openssl_ciphers")
            .iter()
            .map(|(name, value)| (name.clone(), value.as_i64().expect("cipher")))
            .collect(),
        ..Platform::default()
    }
}

/// The compiled containers of the process's kernels.
static CONTAINERS: LazyLock<ContainerCache> = LazyLock::new(ContainerCache::new);

/// What the kernel reads from the environment.
#[derive(Debug, Clone, Copy)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one flag per method of FoundryTestKernel"
)]
struct Features {
    /// `FoundryTestKernel::hasORM()`.
    orm: bool,
    /// `FoundryTestKernel::hasMongo()`.
    mongo: bool,
    /// `FoundryTestKernel::usePHP84LazyObjects()` (PHP 8.4).
    php84_lazy_objects: bool,
}

impl Features {
    /// `(bool) getenv($name)` of each variable.
    fn new(globals: &Globals) -> Self {
        let is_set = |name: &str| {
            globals
                .getenv(name.as_bytes())
                .is_some_and(|value| !value.is_empty() && value != b"0")
        };
        Self {
            orm: is_set("DATABASE_URL"),
            mongo: is_set("MONGO_URL"),
            php84_lazy_objects: is_set("USE_PHP_84_LAZY_OBJECTS"),
        }
    }

    /// The features that are on, for the name of a directory.
    fn suffix(self) -> String {
        [
            (self.orm, "-orm"),
            (self.mongo, "-mongo"),
            (self.php84_lazy_objects, "-lazy_objects"),
        ]
        .into_iter()
        .filter_map(|(on, name)| on.then_some(name))
        .collect()
    }
}

/// `final class TestKernel extends FoundryTestKernel`, or
/// `final class ResetDatabaseTestKernel extends FoundryTestKernel`.
pub struct TestKernel {
    /// [`KERNEL_CLASS`] or [`RESET_DATABASE_KERNEL_CLASS`].
    class: &'static str,
    classes: Arc<ClassRegistry>,
    features: Features,
}

impl TestKernel {
    /// `FoundryTestKernel::configureContainer()`.
    fn configure_foundry_test_kernel(
        &self,
        container: &ContainerConfigurator,
        builder: &SharedContainer,
    ) -> Result<()> {
        // symfony/framework-bundle 8.1: neither the 6.4 nor the 7.3/7.4
        // branch applies.
        container.extension(
            "framework",
            php_array![
                "http_method_override" => false,
                "secret" => "S3CRET",
                "router" => php_array!["utf8" => true],
                "test" => true,
                "uid" => php_array!["default_uuid_version" => 7, "time_based_uuid_version" => 7],
            ],
            false,
        )?;

        let fixtures = "%kernel.project_dir%/tests/Fixture";
        if self.features.orm {
            // doctrine/doctrine-bundle 3.4.2 is installed: use_savepoints,
            // auto_generate_proxy_classes, auto_mapping and
            // controller_resolver.auto_mapping are unset; the database is
            // SQLite, so there is no EntityInAnotherSchema mapping.
            let doctrine_config = php_array![
                "dbal" => php_array!["url" => "%env(resolve:DATABASE_URL)%"],
                "orm" => php_array![
                    "mappings" => php_array![
                        "Entity" => php_array![
                            "is_bundle" => false,
                            "type" => "attribute",
                            "dir" => format!("{fixtures}/Entity"),
                            "prefix" => "Zenstruck\\Foundry\\Tests\\Fixture\\Entity",
                        ],
                        "Model" => php_array![
                            "is_bundle" => false,
                            "type" => "attribute",
                            "dir" => format!("{fixtures}/Model"),
                            "prefix" => "Zenstruck\\Foundry\\Tests\\Fixture\\Model",
                        ],
                    ],
                    "controller_resolver" => PhpArray::new(),
                ],
            ];
            container.extension("doctrine", doctrine_config, false)?;

            let mut c = lock(builder);
            c.register(CASCADE_LISTENER, Some(CASCADE_LISTENER))?
                .set_autowired(true)
                .set_autoconfigured(true);
            c.set_alias(
                "Zenstruck\\Foundry\\Persistence\\PersistenceManager",
                ".zenstruck_foundry.persistence_manager",
            )?
            .set_public(true);
        }

        if self.features.mongo {
            let mapping = |name: &str| {
                php_array![
                    "is_bundle" => false,
                    "type" => "attribute",
                    "dir" => format!("{fixtures}/{name}"),
                    "prefix" => format!("Zenstruck\\Foundry\\Tests\\Fixture\\{name}"),
                    "alias" => name,
                ]
            };
            container.extension(
                "doctrine_mongodb",
                php_array![
                    "connections" => php_array![
                        "default" => php_array!["server" => "%env(resolve:MONGO_URL)%"],
                    ],
                    "default_database" => "mongo",
                    "document_managers" => php_array![
                        "default" => php_array![
                            "auto_mapping" => true,
                            "mappings" => php_array![
                                "Document" => mapping("Document"),
                                "Model" => mapping("Model"),
                            ],
                        ],
                    ],
                ],
                false,
            )?;
        }

        lock(builder).register("logger", Some("Psr\\Log\\NullLogger"))?;
        Ok(())
    }

    /// `ResetDatabaseTestKernel::configureContainer()`, after its
    /// parent's (no migrations: `DATABASE_RESET_MODE` is `schema`).
    fn configure_reset_database_test_kernel(
        &self,
        container: &ContainerConfigurator,
        builder: &SharedContainer,
    ) -> Result<()> {
        container.extension(
            "zenstruck_foundry",
            php_array![
                "persistence" => php_array!["flush_once" => true],
                "enable_auto_refresh_with_lazy_objects" => self.features.php84_lazy_objects,
                "global_state" => PhpArray::list([
                    Value::from(GLOBAL_STORY.name),
                    Value::from(GLOBAL_INVOKABLE_SERVICE),
                ]),
                "orm" => php_array!["reset" => php_array!["mode" => "schema"]],
            ],
            false,
        )?;

        lock(builder).register(GLOBAL_INVOKABLE_SERVICE, Some(GLOBAL_INVOKABLE_SERVICE))?;

        register(builder, DOCTRINE_MIDDLEWARE)?;

        if self.features.orm {
            register(builder, ORM_RESETTER_DECORATOR)?;
        }

        if self.features.mongo {
            register(builder, MONGO_RESETTER_DECORATOR)?;
        }
        Ok(())
    }
}

/// `$c->register($class)->setAutowired(true)->setAutoconfigured(true)`.
fn register(builder: &SharedContainer, class: &str) -> Result<()> {
    lock(builder)
        .register(class, Some(class))?
        .set_autowired(true)
        .set_autoconfigured(true);
    Ok(())
}

/// The fixture services `TestKernel::configureContainer()` registers.
const FIXTURE_SERVICES: [&str; 6] = [
    "Zenstruck\\Foundry\\Tests\\Fixture\\Factories\\ArrayFactory",
    "Zenstruck\\Foundry\\Tests\\Fixture\\Factories\\Object1Factory",
    "Zenstruck\\Foundry\\Tests\\Fixture\\Stories\\ServiceStory",
    "Zenstruck\\Foundry\\Tests\\Fixture\\InMemory\\InMemoryAddressRepository",
    "Zenstruck\\Foundry\\Tests\\Fixture\\InMemory\\InMemoryContactRepository",
    "Zenstruck\\Foundry\\Tests\\Fixture\\Events\\FoundryEventListener",
];

/// The services `TestKernel::configureContainer()` registers with the ORM.
const ORM_SERVICES: [&str; 16] = [
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\DoctrineEventsSubscriber",
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\EntityForDoctrineEventsFactory",
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\OrmEntityListener",
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\EntityWithOrmEntityListenerFactory",
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\AsEntityListenerListener",
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\EntityWithAsEntityListenerFactory",
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\EntityWithoutAsEntityListenerFactory",
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\ChildEntityWithoutAsEntityListenerFactory",
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\ParentEntityForDoctrineEventsFactory",
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\ChildEntityForDoctrineEventsFactory",
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\ListenedEntityListener",
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\EntityWithListenedRelationListener",
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\ListenedEntityFactory",
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\EntityWithListenedRelationFactory",
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\EntityWithDeepListenedRelationFactory",
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\ParentOfListenedEntitiesFactory",
];

/// The services `TestKernel::configureContainer()` registers with MongoDB.
const MONGO_SERVICES: [&str; 3] = [
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\MongoDoctrineEventsListener",
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\DocumentForDoctrineEventsFactory",
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\DocumentWithListenedRelationFactory",
];

impl MicroKernelSubclass for TestKernel {
    fn class(&self) -> &'static str {
        self.class
    }

    fn platform(&self) -> Platform {
        platform()
    }

    fn get_project_dir(&self, _kernel: &MicroAppKernel<Self>) -> Result<String> {
        Ok(project_dir())
    }

    /// `getCacheDir()`, one for each set of features: they change the
    /// container, which the cache finds by its path.
    fn get_cache_dir(&self, kernel: &MicroAppKernel<Self>) -> Result<String> {
        Ok(format!(
            "{}{}",
            kernel.do_get_cache_dir()?,
            self.features.suffix()
        ))
    }

    fn container_cache(&self) -> Option<&ContainerCache> {
        Some(&CONTAINERS)
    }

    /// `FoundryTestKernel::registerBundles()`, then `TestKernel`'s
    /// (`MakerBundle`).
    fn register_bundles(
        &self,
        _kernel: &MicroAppKernel<Self>,
    ) -> Result<Vec<Arc<dyn BundleInterface>>> {
        let mut bundles: Vec<Arc<dyn BundleInterface>> =
            vec![Arc::new(FrameworkBundle::new(self.platform()))];
        if self.features.orm {
            bundles.push(Arc::new(DoctrineBundle::new()));
        }
        if self.features.mongo {
            bundles.push(Arc::new(DoctrineMongoDBBundle::new()));
        }
        bundles.push(Arc::new(ZenstruckFoundryBundle::bundle()));
        bundles.push(Arc::new(MakerBundle::bundle()));
        Ok(bundles)
    }

    fn boot(&self, kernel: &MicroAppKernel<Self>) -> Result<()> {
        let boot = timing::start(timing::Phase::Boot);
        kernel.parent_kernel_boot()?;
        boot.stop();
        Ok(())
    }

    /// `registerContainerConfiguration($loader)`, which a kernel calls
    /// when it compiles its container.
    fn register_container_configuration(
        &self,
        kernel: &MicroAppKernel<Self>,
        container: &SharedContainer,
        loader: &Arc<dyn LoaderInterface>,
    ) -> Result<()> {
        let configure = timing::start(timing::Phase::Configure);
        micro::register_container_configuration(kernel, container, loader)?;
        configure.stop();
        Ok(())
    }

    fn configure_container(
        &self,
        kernel: &MicroAppKernel<Self>,
        container: &ContainerConfigurator,
        loader: &Arc<dyn LoaderInterface>,
        builder: &SharedContainer,
    ) -> Result<()> {
        self.configure_foundry_test_kernel(container, builder)?;
        if self.class == RESET_DATABASE_KERNEL_CLASS {
            return self.configure_reset_database_test_kernel(container, builder);
        }

        container.extension(
            "zenstruck_foundry",
            php_array![
                "persistence" => php_array!["flush_once" => true],
                "enable_auto_refresh_with_lazy_objects" => self.features.php84_lazy_objects,
                "orm" => php_array!["reset" => php_array!["mode" => "schema"]],
            ],
            false,
        )?;

        let environment = kernel.get_environment();
        if environment != "test" {
            let file = format!("{}/tests/Fixture/config/{environment}.yaml", project_dir());
            loader.load(&Value::from(file), None).map_err(|e| {
                Error::new(
                    ErrorKind::Other(e.class().name().to_owned()),
                    String::from_utf8_lossy(e.get_message()).into_owned(),
                )
            })?;
        }

        for class in FIXTURE_SERVICES {
            register(builder, class)?;
        }

        if self.features.orm {
            for class in ORM_SERVICES {
                register(builder, class)?;
            }
        }

        if self.features.mongo {
            for class in MONGO_SERVICES {
                register(builder, class)?;
            }
        }

        for class in app::CONTROLLER_SERVICES {
            register(builder, class)?;
            lock(builder)
                .get_definition(class)?
                .add_tag("controller.service_arguments", PhpArray::new());
        }
        register(builder, app::UPDATE_GENERIC_MODEL_COMMAND)?;
        Ok(())
    }

    /// `FoundryTestKernel::configureRoutes()`.
    fn configure_routes(
        &self,
        _kernel: &MicroAppKernel<Self>,
        routes: &RoutingConfigurator,
    ) -> StdResult<(), ConfigError> {
        routes.import(
            format!("{}/tests/Fixture/App/Controller/*.php", project_dir()),
            Some("attribute"),
            false,
            &Value::Null,
        )?;
        Ok(())
    }

    /// symfony/console is installed.
    fn bundle_classes(&self) -> BundleClasses {
        BundleClasses::new().with(
            symfony_console_dependency_injection::CONSOLE_BUNDLE,
            symfony_console_dependency_injection::ConsoleBundle::required_bundles(),
            || Arc::new(symfony_console_dependency_injection::ConsoleBundle::bundle()),
        )
    }

    fn class_registry(&self) -> Option<Arc<ClassRegistry>> {
        Some(self.classes.clone())
    }
}

/// `new $class($environment, $debug)`, of one of the two kernel classes.
fn kernel(
    class: &'static str,
    environment: &str,
    debug: bool,
    globals: Arc<Mutex<Globals>>,
) -> Result<BootedKernel> {
    install();
    write_project();
    declare_fixture_classes();
    app::declare_controllers();
    let features = {
        #[expect(
            clippy::disallowed_methods,
            reason = "a failed test leaves nothing to undo"
        )]
        let globals = globals.lock().unwrap_or_else(PoisonError::into_inner);
        Features::new(&globals)
    };
    let kernel: BootedKernel = AbstractKernel::with_globals(
        environment,
        debug,
        Kernel::wrap(MicroKernel::new(TestKernel {
            class,
            classes: CLASSES.clone(),
            features,
        })),
        globals,
    )?;
    Ok(kernel)
}

/// The globals of a test: upstream's `.env`, loaded with `putenv()`
/// (tests/bootstrap.php), with `MONGO_URL` empty.
pub fn globals() -> Arc<Mutex<Globals>> {
    globals_with("")
}

/// The globals of a test that `use RequiresMongo`: `MONGO_URL` is the
/// process's.
pub fn globals_with_mongo() -> Arc<Mutex<Globals>> {
    globals_with(&mongo_url().unwrap_or_default())
}

/// The globals of a test that needs neither the ORM nor MongoDB:
/// `DATABASE_URL` and `MONGO_URL` are empty, as in upstream's CI job
/// without persistence.
pub fn globals_without_persistence() -> Arc<Mutex<Globals>> {
    let globals = globals_with("");
    set_env(&globals, "DATABASE_URL", "");
    globals
}

/// `getenv('MONGO_URL')` of the process, when it is set.
pub fn mongo_url() -> Option<String> {
    env::var("MONGO_URL").ok().filter(|url| !url.is_empty())
}

/// Whether the running test has to be skipped, as there is no MongoDB
/// server: says so on the process's standard error, which the test harness
/// does not capture (it hides the output of `eprintln!()` in a test that
/// passes).
///
/// # Panics
///
/// With `FOUNDRY_REQUIRE_MONGO=1`: a skipped test passes in Rust, so a run
/// that counts the MongoDB tests must not skip any.
pub fn skip_without_mongo() -> bool {
    if mongo_url().is_some() {
        return false;
    }
    let thread = thread::current();
    let test = thread.name().unwrap_or_default();
    assert!(
        env::var_os("FOUNDRY_REQUIRE_MONGO").is_none_or(|required| required != "1"),
        "{test} needs MongoDB (FOUNDRY_REQUIRE_MONGO=1), but there is no MONGO_URL"
    );
    writeln!(io::stderr(), "skipped: no MONGO_URL: {test}").expect("standard error");
    true
}

/// `RequiresMongo::_requiresMongo()`: skips the test without a server.
#[macro_export]
macro_rules! requires_mongo {
    () => {
        if $crate::kernel::skip_without_mongo() {
            return;
        }
    };
}

/// Sets the environment variable `name` of `globals`.
pub fn set_env(globals: &Mutex<Globals>, name: &str, value: &str) {
    let mut globals = globals.lock().expect("globals");
    globals.env.insert(name, Value::from(value));
    globals.server.insert(name, Value::from(value));
    globals.putenv(format!("{name}={value}").as_bytes());
    drop(globals);
}

/// The globals of a test, with this `MONGO_URL`.
fn globals_with(mongo_url: &str) -> Arc<Mutex<Globals>> {
    let mut php_globals = Globals::new();
    for (name, value) in DATA["env"].as_object().expect("env") {
        let value = if name == "MONGO_URL" {
            mongo_url
        } else {
            value.as_str().unwrap_or_default()
        };
        php_globals.env.insert(name.as_str(), Value::from(value));
        php_globals.server.insert(name.as_str(), Value::from(value));
        php_globals.putenv(format!("{name}={value}").as_bytes());
    }
    // The classes cannot change while the process runs, and not every class
    // a container names has a file here: a debug kernel would find the
    // compiled container stale.
    php_globals
        .server
        .insert("SYMFONY_DISABLE_RESOURCE_TRACKING", Value::from("1"));
    Arc::new(Mutex::new(php_globals))
}

/// A test class that extends `KernelTestCase`.
pub struct Hooks {
    class: &'static str,
    /// `getKernelClass()`.
    kernel_class: &'static str,
    globals: Arc<Mutex<Globals>>,
    /// The environment of the class's `bootKernel()` override
    /// (`['environment' => ...] + $options`).
    environment: Option<&'static str>,
}

impl KernelTestCaseHooks for Hooks {
    fn class(&self) -> &str {
        self.class
    }

    fn get_kernel_class(&self, _test: &KernelTestCase<Self>) -> Result<String> {
        Ok(self.kernel_class.to_owned())
    }

    fn create_kernel(
        &self,
        test: &KernelTestCase<Self>,
        options: &PhpArray,
    ) -> Result<BootedKernel> {
        let mut options = options.clone();
        if let Some(environment) = self.environment
            && !options.contains_key(&Key::from("environment"))
        {
            options.insert("environment", Value::from(environment));
        }
        test.do_create_kernel(&options)
    }

    fn new_kernel(
        &self,
        class: &str,
        environment: &str,
        debug: bool,
    ) -> Option<Result<BootedKernel>> {
        [KERNEL_CLASS, RESET_DATABASE_KERNEL_CLASS]
            .into_iter()
            .find(|kernel_class| *kernel_class == class)
            .map(|class| kernel(class, environment, debug, Arc::clone(&self.globals)))
    }
}

/// The `KernelTestCase` of the test class `class`, with `globals`, whose
/// `bootKernel()` boots the kernel `kernel_class` in `environment` by
/// default.
pub fn kernel_test_case_in(
    class: &'static str,
    kernel_class: &'static str,
    globals: Arc<Mutex<Globals>>,
    environment: Option<&'static str>,
) -> KernelTestCase<Hooks> {
    KernelTestCase::with_globals(
        Hooks {
            class,
            kernel_class,
            globals: Arc::clone(&globals),
            environment,
        },
        globals,
    )
}

/// One kernel test at a time: the kernels share the project directory and
/// its SQLite database, as PHPUnit runs one test at a time.
pub fn one_at_a_time() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    #[expect(
        clippy::disallowed_methods,
        reason = "a failed test leaves nothing to undo"
    )]
    let guard = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    guard
}

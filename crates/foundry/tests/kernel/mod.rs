//! Foundry's test kernel: tests/Fixture/FoundryTestKernel.php and
//! tests/Fixture/TestKernel.php, with their bundles, on the
//! classes PHP declared when `data/kernel.json` was recorded
//! (`scripts/record.sh kernel`), with the Rust constructors of the
//! services the tests make. [`kernel_test_case()`] is a `KernelTestCase`
//! (`KERNEL_CLASS` is `TestKernel`, upstream's phpunit.xml.dist). The
//! reset-database suite has a kernel of its own
//! ([`RESET_DATABASE_KERNEL_CLASS`]), on the same base.
//!
//! The environment is upstream's `.env`: an SQLite `DATABASE_URL`
//! (`hasORM()`) and a `MONGO_URL` (`hasMongo()`), no DAMA bundle, and no
//! PHP 8.4 lazy objects but in the auto-refresh tests. A test boots the
//! kernel with the layers it needs ([`Persistence`]), as a `.env.local`
//! that empties the other variable does. The tests with MongoDB need a
//! server: the environment variable `MONGODB_URI`.
//!
//! The kernel builds its container at each boot (PHP keeps it in its cache
//! directory). The project directory is a directory under the system's
//! temporary one, with an empty file for each class PHP loaded from the
//! package (the mapping driver finds the entities by their files) and the
//! configuration files of `tests/Fixture/config`.
//!
//! `configureRoutes()` adds the routes of the `App\Controller` attributes
//! by name (`fixture::app`): the fixture files are empty here.
//!
//! Upstream: zenstruck/foundry tests/Fixture/FoundryTestKernel.php tests/Fixture/TestKernel.php tests/Fixture/ResetDatabase/ResetDatabaseTestKernel.php

#![expect(
    clippy::disallowed_types,
    reason = "the kernel API shares bundles and the class registry (Arc), as PHP shares objects"
)]

pub mod foundry_test;
pub mod own_process;
pub mod reflected_classes;
pub mod services;

use std::cell::Cell;
use std::path::Path;
use std::result::Result as StdResult;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, Once, PoisonError};
use std::{env, fs, process};

use doctrine_bundle::DoctrineBundle;
use maker_bundle::MakerBundle;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value, php_array};
use php2rs_doctrine_mongodb_odm_bundle::DoctrineMongoDBBundle;
use php2rs_zenstruck_foundry::ZenstruckFoundryBundle;
use serde_json::Value as Json;
use symfony_config::loader::LoaderInterface;
use symfony_config::{Error as ConfigError, composer};
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_dependency_injection::exception::{Error, ErrorKind, Result};
use symfony_dependency_injection::kernel::{
    AbstractKernel, BundleClasses, BundleInterface, KernelInterface as _,
};
use symfony_dependency_injection::loader::configurator::ContainerConfigurator;
use symfony_dependency_injection::loader::{SharedContainer, lock};
use symfony_dependency_injection::{env_var_classes, recorded_classes, service_locator};
use symfony_doctrine_bridge::test::recorded_classes as doctrine_recorded_classes;
use symfony_dotenv::Globals;
use symfony_finder::fs::realpath;
use symfony_framework_bundle::FrameworkBundle;
use symfony_framework_bundle::dependency_injection::configuration::Platform;
use symfony_framework_bundle::kernel::{MicroAppKernel, MicroKernel, MicroKernelSubclass};
use symfony_framework_bundle::test::{
    KernelTestCase, KernelTestCaseHooks, TestKernel as BootedKernel,
};
use symfony_http_kernel::kernel::Kernel;
use symfony_routing::loader::configurator::RoutingConfigurator;

use crate::fixture::classes::EMBEDDABLE;
use crate::fixture::reset_database::{
    DOCTRINE_MIDDLEWARE, MONGO_RESETTER_DECORATOR, ORM_RESETTER_DECORATOR,
};
use crate::fixture::stories::{GLOBAL_INVOKABLE_SERVICE, GLOBAL_STORY};
use crate::fixture::{app, documents};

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
            fs::write(path, b"").expect("class file");
        }
        let config = format!("{}/tests/Fixture/config", project_dir());
        fs::create_dir_all(&config).expect("config");
        for (environment, contents) in CONFIGS {
            fs::write(format!("{config}/{environment}.yaml"), contents).expect("config file");
        }
        fs::write(format!("{}/composer.json", project_dir()), b"{}").expect("composer.json");
    });
}

/// The fixture classes, declared in the ORM's and persistence's
/// registries (their method bodies are the fixtures').
pub fn declare_orm_classes() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let (embeddable, classes): (Vec<&Json>, Vec<&Json>) = DATA["orm_classes"]
            .as_array()
            .expect("orm_classes")
            .iter()
            .partition(|class| class["name"] == EMBEDDABLE);
        for embeddable in embeddable {
            documents::declare_embeddable(embeddable, &ROOT);
        }
        doctrine_recorded_classes::declare(
            &serde_json::json!({ "classes": classes })
                .to_string()
                .replace("ROOT", &ROOT),
        )
        .expect("orm classes");
        documents::declare(DATA["document_classes"].as_array().expect("list"), &ROOT);
        services::register_id_generators();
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

/// The persistence layers that the environment enables: which of
/// `DATABASE_URL` and `MONGO_URL` is set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Persistence {
    /// Neither.
    None,
    /// Doctrine ORM.
    Orm,
    /// MongoDB ODM.
    Mongo,
    /// Both.
    OrmAndMongo,
}

thread_local! {
    /// The layers of the test that this thread runs.
    static PERSISTENCE: Cell<Persistence> = const { Cell::new(Persistence::Orm) };
}

impl Persistence {
    /// The layers of the running test (`getenv()`).
    pub fn current() -> Self {
        PERSISTENCE.get()
    }

    /// The layers that the globals of a test enable.
    fn of(globals: &Mutex<Globals>) -> Self {
        let globals = lock_globals(globals);
        let is_set = |name: &str| {
            globals
                .env
                .get(&Key::from(name))
                .is_some_and(Value::is_truthy)
        };
        match (is_set("DATABASE_URL"), is_set("MONGO_URL")) {
            (false, false) => Self::None,
            (true, false) => Self::Orm,
            (false, true) => Self::Mongo,
            (true, true) => Self::OrmAndMongo,
        }
    }

    /// Makes the layers of `globals` the ones of the test of this thread.
    pub fn start(globals: &Mutex<Globals>) {
        let persistence = Self::of(globals);
        PERSISTENCE.set(persistence);
        documents::use_documents(persistence == Self::Mongo);
    }

    /// `FoundryTestKernel::hasORM()`.
    pub const fn has_orm(self) -> bool {
        matches!(self, Self::Orm | Self::OrmAndMongo)
    }

    /// `FoundryTestKernel::hasMongo()`.
    pub const fn has_mongo(self) -> bool {
        matches!(self, Self::Mongo | Self::OrmAndMongo)
    }
}

/// `MONGO_URL`: the server of the environment variable `MONGODB_URI`.
fn mongo_url() -> String {
    env::var("MONGODB_URI").expect("MONGODB_URI: the tests with documents need a MongoDB server")
}

/// The variable of [`use_php84_lazy_objects()`].
pub const USE_PHP_84_LAZY_OBJECTS: &str = "USE_PHP_84_LAZY_OBJECTS";

/// `FoundryTestKernel::usePHP84LazyObjects()` (PHP 8.4).
fn use_php84_lazy_objects(globals: &Mutex<Globals>) -> bool {
    lock_globals(globals)
        .env
        .get(&Key::from(USE_PHP_84_LAZY_OBJECTS))
        .is_some_and(Value::is_truthy)
}

/// The globals of a test.
pub fn lock_globals(globals: &Mutex<Globals>) -> MutexGuard<'_, Globals> {
    #[expect(
        clippy::disallowed_methods,
        reason = "a failed test leaves nothing to undo"
    )]
    let guard = globals.lock().unwrap_or_else(PoisonError::into_inner);
    guard
}

/// `final class TestKernel extends FoundryTestKernel`, or
/// `final class ResetDatabaseTestKernel extends FoundryTestKernel`.
pub struct TestKernel {
    /// [`KERNEL_CLASS`] or [`RESET_DATABASE_KERNEL_CLASS`].
    class: &'static str,
    classes: Arc<ClassRegistry>,
    /// [`use_php84_lazy_objects()`].
    php84_lazy_objects: bool,
    /// `hasORM()` and `hasMongo()`.
    persistence: Persistence,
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

        if self.persistence.has_orm() {
            let fixtures = "%kernel.project_dir%/tests/Fixture";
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

        if self.persistence.has_mongo() {
            configure_mongo(container)?;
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
                "enable_auto_refresh_with_lazy_objects" => self.php84_lazy_objects,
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

        if self.persistence.has_orm() {
            register(builder, ORM_RESETTER_DECORATOR)?;
        }
        if self.persistence.has_mongo() {
            register(builder, MONGO_RESETTER_DECORATOR)?;
        }
        Ok(())
    }
}

/// The `doctrine_mongodb` configuration of
/// `FoundryTestKernel::configureContainer()`.
fn configure_mongo(container: &ContainerConfigurator) -> Result<()> {
    let mapping = |name: &str| {
        php_array![
            "is_bundle" => false,
            "type" => "attribute",
            "dir" => format!("%kernel.project_dir%/tests/Fixture/{name}"),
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
    )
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
    documents::MONGO_DOCTRINE_EVENTS_LISTENER,
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\DocumentForDoctrineEventsFactory",
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\DocumentWithListenedRelationFactory",
];

/// The controllers and the command `TestKernel::configureContainer()`
/// registers (the controllers tagged `controller.service_arguments`).
const CONTROLLERS: [&str; 4] = [
    app::DELETE_GENERIC_MODEL,
    app::UPDATE_GENERIC_MODEL,
    app::CREATE_CONTACT,
    app::HELLO_WORLD,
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

    /// `FoundryTestKernel::registerBundles()`, then `TestKernel`'s.
    fn register_bundles(
        &self,
        _kernel: &MicroAppKernel<Self>,
    ) -> Result<Vec<Arc<dyn BundleInterface>>> {
        let mut bundles: Vec<Arc<dyn BundleInterface>> =
            vec![Arc::new(FrameworkBundle::new(self.platform()))];
        if self.persistence.has_orm() {
            bundles.push(Arc::new(DoctrineBundle::new()));
        }
        if self.persistence.has_mongo() {
            bundles.push(Arc::new(DoctrineMongoDBBundle::new()));
        }
        bundles.push(Arc::new(ZenstruckFoundryBundle::bundle()));
        if self.class == KERNEL_CLASS {
            bundles.push(Arc::new(MakerBundle::bundle()));
        }
        Ok(bundles)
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
                "enable_auto_refresh_with_lazy_objects" => self.php84_lazy_objects,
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

        if self.persistence.has_orm() {
            for class in ORM_SERVICES {
                register(builder, class)?;
            }
        }

        if self.persistence.has_mongo() {
            for class in MONGO_SERVICES {
                register(builder, class)?;
            }
        }

        for class in CONTROLLERS {
            register(builder, class)?;
            lock(builder)
                .get_definition(class)?
                .add_tag("controller.service_arguments", PhpArray::new());
        }
        register(builder, app::UPDATE_GENERIC_MODEL_COMMAND)?;
        Ok(())
    }

    /// The `App\Controller` attribute routes.
    fn configure_routes(
        &self,
        _kernel: &MicroAppKernel<Self>,
        routes: &RoutingConfigurator,
    ) -> StdResult<(), ConfigError> {
        app::routes(routes)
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
    declare_orm_classes();
    let kernel: BootedKernel = AbstractKernel::with_globals(
        environment,
        debug,
        Kernel::wrap(MicroKernel::new(TestKernel {
            class,
            classes: CLASSES.clone(),
            php84_lazy_objects: use_php84_lazy_objects(&globals),
            persistence: Persistence::of(&globals),
        })),
        globals,
    )?;
    Ok(kernel)
}

/// The globals of a test with Doctrine ORM: upstream's `.env`, loaded with
/// `putenv()` (tests/bootstrap.php), with `MONGO_URL` empty.
pub fn globals() -> Arc<Mutex<Globals>> {
    globals_with(Persistence::Orm)
}

/// Whether the database of the tests is `SQLite`.
pub fn uses_sqlite() -> bool {
    env::var("FOUNDRY_DATABASE_URL").is_err()
}

/// The globals of a test with these persistence layers.
pub fn globals_with(persistence: Persistence) -> Arc<Mutex<Globals>> {
    let mut php_globals = Globals::new();
    for (name, value) in DATA["env"].as_object().expect("env") {
        let value = match name.as_str() {
            "DATABASE_URL" if !persistence.has_orm() => String::new(),
            "DATABASE_URL" => env::var("FOUNDRY_DATABASE_URL")
                .unwrap_or_else(|_| value.as_str().unwrap_or_default().to_owned()),
            "MONGO_URL" if persistence.has_mongo() => mongo_url(),
            _ => value.as_str().unwrap_or_default().to_owned(),
        };
        let value = value.as_str();
        php_globals.env.insert(name.as_str(), Value::from(value));
        php_globals.server.insert(name.as_str(), Value::from(value));
        php_globals.putenv(format!("{name}={value}").as_bytes());
    }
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

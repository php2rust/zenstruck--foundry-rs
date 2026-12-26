//! Upstream: zenstruck/foundry tests/Unit/ZenstruckFoundryBundleTest.php
//!
//! `loadExtension($config, ...)` runs as the bundle's extension runs it:
//! `load([$rawConfig])` processes the raw configuration with the bundle's
//! tree (`buildConfiguration()`'s), then calls `loadExtension()`. The
//! classes PHP declares are the recorded ones
//! (`data/extension.json`), with the fixture's `ExtendedGenerator`.

#![expect(
    clippy::disallowed_types,
    reason = "the container's class registry is shared as an Arc"
)]

use std::env::temp_dir;
use std::sync::{Arc, LazyLock};

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_doctrine_orm::object::construct;
use php2rs_doctrine_persistence::php_reflection::{ClassInfo, register_class};
use php2rs_zenstruck_foundry::ZenstruckFoundryBundle;
use php2rs_zenstruck_foundry::services::container_error;
use serde_json::Value as Json;
use symfony_config::composer::set_installed_versions;
use symfony_config::definition::builder::TreeBuilder;
use symfony_config::definition::exception::Class;
use symfony_config::definition::{
    ConfigurableInterface, DefinitionConfigurator, DefinitionFileLoader, Processor,
};
use symfony_config::{Error as ConfigError, FileLocator};
use symfony_dependency_injection::class_metadata::{ClassMetadata, ClassRegistry};
use symfony_dependency_injection::kernel::BundleInterface;
use symfony_dependency_injection::recorded_classes::registry;
use symfony_dependency_injection::{
    ContainerBuilder, Definition, InvalidBehavior, Reference, Result as DiResult,
};

use crate::fixture::classes::EXTENDED_GENERATOR;

static DATA: LazyLock<Json> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../data/extension.json")).expect("extension.json")
});

/// The recorded classes, with `ExtendedGenerator`.
static CLASSES: LazyLock<Arc<ClassRegistry>> = LazyLock::new(|| {
    register_class(ClassInfo::class(EXTENDED_GENERATOR).extends("Faker\\Generator"));
    let mut classes = registry(&DATA["classes"], "vendor:/");
    classes.add_class(
        ClassMetadata::class(EXTENDED_GENERATOR)
            .with_parent("Faker\\Generator")
            .with_constructor(|_| {
                construct(EXTENDED_GENERATOR, &[])
                    .map(Value::Object)
                    .map_err(|e| container_error(&e))
            }),
    );
    Arc::new(classes)
});

/// `OrmResetter::class`.
const ORM_RESETTER: &str = "Zenstruck\\Foundry\\ORM\\ResetDatabase\\OrmResetter";

/// `AutoDatabaseResetter::class`.
const AUTO_DATABASE_RESETTER: &str = "Zenstruck\\Foundry\\ORM\\ResetDatabase\\AutoDatabaseResetter";

/// `Instantiator::class`.
const INSTANTIATOR: &str = "Zenstruck\\Foundry\\Object\\Instantiator";

/// `setUp()`: the container.
fn set_up() -> ContainerBuilder {
    for (package, version) in DATA["versions"].as_object().expect("versions") {
        set_installed_versions([(package.as_str(), version.as_str())]);
    }
    let mut container = ContainerBuilder::new();
    container.set_class_registry(CLASSES.clone());
    let temp = temp_dir().to_string_lossy().into_owned();
    for (name, value) in [
        ("kernel.bundles", Value::Array(PhpArray::new())),
        ("kernel.bundles_metadata", Value::Array(PhpArray::new())),
        ("kernel.cache_dir", Value::from(temp.as_str())),
        ("kernel.build_dir", Value::from(temp.as_str())),
        ("kernel.root_dir", Value::from(temp.as_str())),
        ("kernel.project_dir", Value::from(temp.as_str())),
        ("kernel.environment", Value::from("test")),
        ("kernel.name", Value::from("kernel")),
        ("kernel.debug", Value::from(true)),
        (
            "kernel.container_class",
            Value::from("Symfony\\Component\\DependencyInjection\\Container"),
        ),
    ] {
        container.set_parameter(name, value).unwrap();
    }
    container
}

/// `$this->bundle->loadExtension(self::buildConfiguration($config), ...)`.
fn load_extension(config: &[PhpArray], container: &mut ContainerBuilder) -> DiResult<()> {
    ZenstruckFoundryBundle::bundle()
        .get_container_extension()?
        .expect("the bundle's extension")
        .load(config, container)
}

/// `buildConfiguration($config)`.
fn build_configuration(config: &[PhpArray]) -> Result<PhpArray, ConfigError> {
    let tree_builder = TreeBuilder::new("zenstruck_foundry")?;
    let definition_loader =
        DefinitionFileLoader::new(tree_builder.clone(), Arc::new(FileLocator::default()), None);
    let configurator =
        DefinitionConfigurator::new(tree_builder.clone(), definition_loader, b"", b"");
    ZenstruckFoundryBundle.configure(&configurator)?;

    Processor::new().process(
        &tree_builder.build_tree()?,
        &PhpArray::list(config.iter().cloned().map(Value::Array)),
    )
}

/// The factory `[Instantiator::class, $method]`.
fn instantiator_factory(method: &str) -> Value {
    Value::Array(php_array![INSTANTIATOR, method])
}

#[test]
fn faker_seed_default_value() {
    let mut container = set_up();

    load_extension(&[], &mut container).unwrap();

    assert!(container.has_parameter("zenstruck_foundry.faker.seed"));
    assert_eq!(
        Value::Null,
        container
            .get_parameter("zenstruck_foundry.faker.seed")
            .unwrap()
    );
}

#[test]
fn faker_seed_value_overridden() {
    let mut container = set_up();

    load_extension(
        &[php_array!["faker" => php_array!["seed" => 1234]]],
        &mut container,
    )
    .unwrap();

    assert!(container.has_parameter("zenstruck_foundry.faker.seed"));
    assert_eq!(
        Value::Int(1234),
        container
            .get_parameter("zenstruck_foundry.faker.seed")
            .unwrap()
    );
}

#[test]
fn container_has_default_faker_service_definition() {
    let mut container = set_up();

    load_extension(&[], &mut container).unwrap();

    assert!(container.has_definition(".zenstruck_foundry.faker"));
}

#[test]
fn default_faker_service_can_receive_a_locale_via_configuration() {
    let mut container = set_up();

    load_extension(
        &[php_array!["faker" => php_array!["locale" => "en_US"]]],
        &mut container,
    )
    .unwrap();

    assert!(container.has_parameter("zenstruck_foundry.faker.seed"));
    assert!(container.has_definition(".zenstruck_foundry.faker"));

    let definition = container
        .get_definition(".zenstruck_foundry.faker")
        .unwrap();

    assert_eq!(Value::from("en_US"), definition.argument(0).unwrap());
}

#[test]
fn faker_service_can_be_overridden_with_configuration() {
    let mut container = set_up();
    container
        .set_definition(
            EXTENDED_GENERATOR,
            Definition::new(Some(EXTENDED_GENERATOR), PhpArray::new()),
        )
        .unwrap();

    load_extension(
        &[php_array!["faker" => php_array!["service" => EXTENDED_GENERATOR]]],
        &mut container,
    )
    .unwrap();

    assert!(container.has_alias(".zenstruck_foundry.faker"));
    let service = container
        .get(".zenstruck_foundry.faker", InvalidBehavior::Exception)
        .unwrap()
        .expect("the service");
    assert_eq!(
        EXTENDED_GENERATOR,
        service.as_object().expect("an object").class()
    );
    assert!(container.has_parameter("zenstruck_foundry.faker.seed"));
}

#[test]
fn container_has_default_instanciator() {
    let mut container = set_up();

    load_extension(&[], &mut container).unwrap();

    assert!(container.has_definition(".zenstruck_foundry.instantiator"));
    let definition = container
        .get_definition(".zenstruck_foundry.instantiator")
        .unwrap();
    assert_eq!(
        instantiator_factory("withConstructor"),
        definition.factory()
    );
    assert!(definition.method_calls().is_empty());
}

#[test]
fn service_can_be_overridden_with_configuration() {
    let mut container = set_up();
    container
        .set_definition(
            EXTENDED_GENERATOR,
            Definition::new(Some(EXTENDED_GENERATOR), PhpArray::new()),
        )
        .unwrap();

    load_extension(
        &[php_array!["instantiator" => php_array!["service" => EXTENDED_GENERATOR]]],
        &mut container,
    )
    .unwrap();

    assert!(container.has_alias(".zenstruck_foundry.instantiator"));
    let service = container
        .get(
            ".zenstruck_foundry.instantiator",
            InvalidBehavior::Exception,
        )
        .unwrap()
        .expect("the service");
    assert_eq!(
        EXTENDED_GENERATOR,
        service.as_object().expect("an object").class()
    );
}

#[test]
fn create_instantiator_without_constructor_configuration() {
    let mut container = set_up();

    load_extension(
        &[php_array!["instantiator" => php_array!["use_constructor" => false]]],
        &mut container,
    )
    .unwrap();

    assert!(container.has_definition(".zenstruck_foundry.instantiator"));
    let definition = container
        .get_definition(".zenstruck_foundry.instantiator")
        .unwrap();
    assert_eq!(
        instantiator_factory("withoutConstructor"),
        definition.factory()
    );
    assert_eq!(PhpArray::new(), definition.method_calls());
}

#[test]
fn create_instantiator_without_constructor_and_with_extra_configuration() {
    let mut container = set_up();

    load_extension(
        &[php_array![
            "instantiator" => php_array!["use_constructor" => false, "allow_extra_attributes" => true],
        ]],
        &mut container,
    )
    .unwrap();

    assert!(container.has_definition(".zenstruck_foundry.instantiator"));
    let definition = container
        .get_definition(".zenstruck_foundry.instantiator")
        .unwrap();
    assert_eq!(
        instantiator_factory("withoutConstructor"),
        definition.factory()
    );
    assert_eq!(
        php_array![php_array!["allowExtra", PhpArray::new(), true]],
        definition.method_calls()
    );
}

#[test]
fn create_instantiator_without_constructor_and_with_extra_and_with_forced_properties_configuration()
{
    let mut container = set_up();

    load_extension(
        &[php_array![
            "instantiator" => php_array![
                "use_constructor" => false,
                "allow_extra_attributes" => true,
                "always_force_properties" => true,
            ],
        ]],
        &mut container,
    )
    .unwrap();

    assert!(container.has_definition(".zenstruck_foundry.instantiator"));
    let definition = container
        .get_definition(".zenstruck_foundry.instantiator")
        .unwrap();
    assert_eq!(
        instantiator_factory("withoutConstructor"),
        definition.factory()
    );
    assert_eq!(
        php_array![
            php_array!["allowExtra", PhpArray::new(), true],
            php_array!["alwaysForce", PhpArray::new(), true],
        ],
        definition.method_calls()
    );
}

#[test]
fn can_enable_auto_refresh_with_lazy_objects_if_at_leat_php84() {
    let mut container = set_up();
    let raw = [php_array!["enable_auto_refresh_with_lazy_objects" => true]];
    let config = build_configuration(&raw).unwrap();

    load_extension(&raw, &mut container).unwrap();

    assert_eq!(
        Some(&Value::Bool(true)),
        config.get(&"enable_auto_refresh_with_lazy_objects".into())
    );
}

#[test]
fn can_disable_auto_refresh_with_lazy_objects_if_at_leat_php84() {
    let mut container = set_up();
    let raw = [php_array!["enable_auto_refresh_with_lazy_objects" => false]];
    let config = build_configuration(&raw).unwrap();

    load_extension(&raw, &mut container).unwrap();

    assert_eq!(
        Some(&Value::Bool(false)),
        config.get(&"enable_auto_refresh_with_lazy_objects".into())
    );
}

#[test]
fn auto_reset_mode_uses_the_migrations_dependency_factory_if_available() {
    let mut container = set_up();
    container
        .set_parameter(
            "kernel.bundles",
            Value::Array(php_array![
                "DoctrineBundle" => "Doctrine\\Bundle\\DoctrineBundle\\DoctrineBundle",
            ]),
        )
        .unwrap();

    load_extension(
        &[php_array!["orm" => php_array!["reset" => php_array!["mode" => "auto"]]]],
        &mut container,
    )
    .unwrap();

    let definition = container.get_definition(ORM_RESETTER).unwrap();
    let dependency_factory = definition.argument("$dependencyFactory").unwrap();

    assert_eq!(Some(AUTO_DATABASE_RESETTER.to_owned()), definition.class());
    let reference = Reference::from_value(&dependency_factory).expect("a Reference");
    assert_eq!(
        "doctrine.migrations.dependency_factory",
        reference.to_string()
    );
    assert_eq!(InvalidBehavior::Null, reference.invalid_behavior());
}

#[test]
fn auto_reset_mode_cannot_be_used_with_migration_configurations() {
    let e = build_configuration(&[php_array![
        "orm" => php_array!["reset" => php_array![
            "mode" => "auto",
            "migrations" => php_array!["configurations" => php_array![
                concat!(env!("CARGO_MANIFEST_DIR"), "/tests/unit/zenstruck_foundry_bundle_test.rs"),
            ]],
        ]],
    ]])
    .unwrap_err();

    assert!(e.class().is_a(&Class::InvalidConfiguration), "{e:?}");
    assert!(
        String::from_utf8_lossy(e.get_message())
            .contains("\"migrations.configurations\" cannot be used with the \"auto\" reset mode"),
        "{e:?}"
    );
}

#[test]
fn invalid_reset_mode_is_rejected() {
    let e = build_configuration(&[php_array![
        "orm" => php_array!["reset" => php_array!["mode" => "invalid"]],
    ]])
    .unwrap_err();

    assert!(e.class().is_a(&Class::InvalidConfiguration), "{e:?}");
}

#[test]
fn configuration_default_values() {
    assert_eq!(
        php_array![
            "auto_refresh_proxies" => Value::Null,
            "enable_auto_refresh_with_lazy_objects" => Value::Null,
            "faker" => php_array![
                "locale" => Value::Null,
                "seed" => Value::Null,
                "manage_seed" => true,
                "service" => Value::Null,
            ],
            "instantiator" => php_array![
                "use_constructor" => true,
                "allow_extra_attributes" => false,
                "always_force_properties" => false,
                "service" => Value::Null,
            ],
            "global_state" => PhpArray::new(),
            "persistence" => php_array!["flush_once" => false],
            "orm" => php_array![
                "auto_persist" => true,
                "reset" => php_array![
                    "connections" => php_array!["default"],
                    "entity_managers" => php_array!["default"],
                    "mode" => Value::Null,
                    "migrations" => php_array![
                        "configurations" => PhpArray::new(),
                    ],
                ],
            ],
            "mongo" => php_array![
                "auto_persist" => true,
                "reset" => php_array![
                    "document_managers" => php_array!["default"],
                ],
            ],
            "make_factory" => php_array![
                "default_namespace" => "Factory",
                "add_hints" => true,
            ],
            "make_story" => php_array![
                "default_namespace" => "Story",
            ],
        ],
        build_configuration(&[]).unwrap()
    );
}

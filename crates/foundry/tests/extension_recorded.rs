//! Replays `data/extension.json` (`oracle/recorders/extension.php`,
//! `scripts/record.sh extension`): the extension of
//! `ZenstruckFoundryBundle` on each recorded case ("load": `load()` only;
//! "compile": the bundle's `build()`, `load()` and `compile()`), and the
//! definitions, aliases and parameters it leaves, or the exception,
//! compared with PHP's.
//!
//! The class registry is the recorded one: what PHP's reflection says of
//! the classes the port names, on the oracle's install. The recorder's
//! `/work` is this checkout; the migration configuration files are named
//! relative to the working directory (`/work` there, the crate here), so
//! `Cargo.toml` exists in both.
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "the container's class registry is shared as an Arc"
)]

use std::sync::{Arc, LazyLock};

use php2rs_compatibility_tools::value::vectors::decode;
use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_zenstruck_foundry::ZenstruckFoundryBundle;
use serde_json::{Value as Json, json};
use symfony_config::composer::set_installed_versions;
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_dependency_injection::compiler::{Pass, ResolveChildDefinitionsPass};
use symfony_dependency_injection::kernel::BundleInterface;
use symfony_dependency_injection::recorded_classes::registry;
use symfony_dependency_injection::{ContainerBuilder, Result};

use crate::dump::{difference, dump_container};

static DATA: LazyLock<Json> = LazyLock::new(|| {
    serde_json::from_str(include_str!("data/extension.json")).expect("extension.json")
});

/// The recorded classes.
static CLASSES: LazyLock<Arc<ClassRegistry>> =
    LazyLock::new(|| Arc::new(registry(&DATA["classes"], "vendor:/")));

/// The recorder's checkout.
const PHP_ROOT: &str = "/work";

/// This checkout.
const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// The installed versions the tree asks Composer about.
fn installed() {
    let versions = DATA["versions"].as_object().expect("versions");
    for (package, version) in versions {
        set_installed_versions([(package.as_str(), version.as_str())]);
    }
}

/// The kernel parameters the extension reads.
fn container(bundles: Value) -> Result<ContainerBuilder> {
    let mut container = ContainerBuilder::new();
    container.set_class_registry(CLASSES.clone());
    for (name, value) in [
        ("kernel.debug", Value::from(false)),
        ("kernel.bundles", bundles),
        ("kernel.bundles_metadata", Value::from(PhpArray::new())),
        ("kernel.cache_dir", Value::from("/tmp/cache")),
        ("kernel.build_dir", Value::from("/tmp/build")),
        ("kernel.environment", Value::from("test")),
        ("kernel.project_dir", Value::from(ROOT)),
    ] {
        container.set_parameter(name, value)?;
    }
    Ok(container)
}

fn build(mode: &str, bundles: Value, configs: &[PhpArray]) -> Result<ContainerBuilder> {
    let mut container = container(bundles)?;
    let bundle = ZenstruckFoundryBundle::bundle();
    if mode == "compile" {
        bundle.build(&mut container)?;
    }
    if let Some(extension) = bundle.get_container_extension()? {
        extension.load(configs, &mut container)?;
    }
    if mode == "compile" {
        let config = container.get_compiler_pass_config();
        config.set_optimization_passes(vec![Pass::new(ResolveChildDefinitionsPass::new())]);
        config.set_removing_passes(Vec::new());
        container.compile(false)?;
    }
    Ok(container)
}

/// The dump with this checkout written as the recorder's.
fn outcome(result: Result<ContainerBuilder>) -> Json {
    let json = match result {
        Ok(container) => dump_container(&container),
        Err(e) => json!(["throws", e.class(), e.message()]),
    };
    let text = json.to_string().replace(ROOT, PHP_ROOT);
    serde_json::from_str(&text).expect("json")
}

#[test]
fn extension_builds_containers_as_in_php() {
    installed();
    let mut failures = Vec::new();
    let cases = DATA["cases"].as_array().expect("cases");
    for case in cases {
        let name = case[0].as_str().expect("name");
        let mode = case[1].as_str().expect("mode");
        let bundles = decode(&case[2]).expect("bundles");
        let Value::Array(configs) = decode(&case[3]).expect("configs") else {
            panic!("{name}: configs");
        };
        let configs: Vec<PhpArray> = configs
            .values()
            .map(|c| c.as_array().cloned().expect("a config array"))
            .collect();
        let actual = outcome(build(mode, bundles, &configs));
        if let Some(d) = difference(name, &case[4], &actual) {
            failures.push(d);
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} cases differ:\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n")
    );
}

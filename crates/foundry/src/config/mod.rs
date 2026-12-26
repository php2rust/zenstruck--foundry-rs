//! Foundry's service files (`config/*.php`): each file is embedded under
//! [`CONFIG_DIR`] (see [`symfony_finder::embedded`]) and its Rust port is
//! what the `PhpFileLoader` that loads it runs.
//!
//! `makers.php` (loaded only when symfony/maker-bundle is a bundle of the
//! kernel) needs the feature `maker`, and `mongo.php` (only with
//! `DoctrineMongoDBBundle`) the feature `mongodb`: without them, the bundle
//! refuses those kernels.
//!
//! Upstream: none

mod command_stubs;
mod in_memory;
mod makers;
mod mongo;
mod orm;
mod persistence;
mod services;

use std::sync::{MutexGuard, PoisonError};

pub use mongo::MONGO_RESETTER;
pub use orm::ORM_RESETTER;
use symfony_dependency_injection::class_metadata::ClassKind;
use symfony_dependency_injection::loader::{
    ConfigArguments, ConfigCallable, PhpFile, SharedContainer,
};
use symfony_dependency_injection::{ContainerBuilder, Result};
use symfony_finder::embedded;

/// `vendor/zenstruck/foundry/config`, relative to the embedded vendor
/// directory.
pub const CONFIG_DIR: &str = "zenstruck/foundry/config";

type Configure = fn(&ConfigArguments) -> Result<()>;

/// The service files and their ports.
const FILES: &[(&str, Configure)] = &[
    ("command_stubs.php", command_stubs::configure),
    ("in_memory.php", in_memory::configure),
    ("makers.php", makers::configure),
    ("mongo.php", mongo::configure),
    ("orm.php", orm::configure),
    ("persistence.php", persistence::configure),
    ("services.php", services::configure),
];

/// The service files, embedded, with their Rust ports: each file's URL
/// (`vendor://zenstruck/foundry/config/<name>.php`) and the port, for
/// `PhpFileLoader::register()`.
pub fn php_files() -> Vec<(String, PhpFile)> {
    FILES
        .iter()
        .map(|&(name, configure)| {
            (
                embedded::embed(&format!("{CONFIG_DIR}/{name}"), b""),
                PhpFile::callable(ConfigCallable::new(configure)),
            )
        })
        .collect()
}

#[expect(
    clippy::disallowed_methods,
    reason = "the container holds plain data, so a panic while it is locked leaves it usable"
)]
fn lock(container: &SharedContainer) -> MutexGuard<'_, ContainerBuilder> {
    container.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `class_exists($class)` through the container's class registry.
fn class_exists(container: &SharedContainer, class: &str) -> bool {
    lock(container)
        .class_registry()
        .class(class)
        .is_some_and(|c| matches!(c.kind, ClassKind::Class | ClassKind::Enum))
}

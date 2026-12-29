//! Port of zenstruck/foundry: factories of arrays, objects and persisted
//! objects, with the bundle's configuration and the parts that
//! symfony/ux-live-component's test kernel and tests use.
//!
//! Upstream: none

pub mod anonymous_factory_generator;
mod array_factory;
pub mod command;
pub mod config;
pub mod configuration;
pub mod dependency_injection;
pub mod exception;
pub mod factory;
pub mod factory_collection;
pub mod factory_registry;
pub mod faker_adapter;
pub mod functions;
pub mod in_memory;
pub mod lazy_value;
#[cfg(feature = "maker")]
pub mod maker;
#[cfg(feature = "mongodb")]
pub mod mongo;
pub mod object;
mod object_factory;
pub mod orm;
pub mod persistence;
pub mod phpunit;
mod poison;
pub mod services;
pub mod story;
mod symfony_console;
pub mod test;
pub mod zenstruck_foundry_bundle;

pub use zenstruck_foundry_bundle::ZenstruckFoundryBundle;

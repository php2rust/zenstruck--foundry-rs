//! Port of zenstruck/foundry: the parts that symfony/ux-live-component's
//! test kernel and tests use.
//!
//! Upstream: none

pub mod config;
pub mod configuration;
pub mod dependency_injection;
pub mod exception;
pub mod faker_adapter;
pub mod lazy_value;
pub mod object;
pub mod orm;
pub mod persistence;
mod poison;
pub mod services;
pub mod test;
pub mod zenstruck_foundry_bundle;

pub use zenstruck_foundry_bundle::ZenstruckFoundryBundle;

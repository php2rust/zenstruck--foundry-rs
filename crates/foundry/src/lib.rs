//! Port of zenstruck/foundry: the parts that symfony/ux-live-component's
//! test kernel uses.
//!
//! Upstream: none

pub mod config;
pub mod dependency_injection;
pub mod zenstruck_foundry_bundle;

pub use zenstruck_foundry_bundle::ZenstruckFoundryBundle;

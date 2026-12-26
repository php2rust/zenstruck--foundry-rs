//! The integration tests (`tests/Integration/`), on Foundry's test kernel
//! (`crate::kernel`).
//!
//! Upstream: none

mod array_factory_test;
mod attribute;
mod bundle_boot_test;
mod command;
mod data_provider;
mod events_test;
mod faker;
mod force_factories_trait_usage;
pub mod in_memory;
mod maker;
mod mongo;
mod object_factory_test;
mod orm;
pub mod persistence;
mod reset_database;
mod service_story_test;
mod web_test_case;

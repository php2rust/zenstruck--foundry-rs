//! The `Zenstruck\Foundry\Persistence` namespace.
//!
//! Upstream: none

pub mod doctrine_events_scope;
pub mod event;
pub mod functions;
pub mod initialize_tracked_ghosts_before_flush_listener;
pub mod persist_mode;
pub mod persisted_objects_tracker;
pub mod persistence_manager;
pub mod persistence_strategy;
pub mod persistent_object_factory;
pub mod proxy_generator;
pub mod relationship;
pub mod repository_assertions;
pub mod repository_class;
pub mod repository_decorator;
pub mod reset_database;

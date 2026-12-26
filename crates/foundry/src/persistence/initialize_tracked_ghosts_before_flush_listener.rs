//! Port of `InitializeTrackedGhostsBeforeFlushListener`: loads the tracked
//! lazy ghosts of an object manager before it computes its changes.
//!
//! PHP keeps the event managers with this listener in a static `\WeakMap`;
//! here the event manager itself says whether it has the listener.
//!
//! Upstream: zenstruck/foundry src/Persistence/InitializeTrackedGhostsBeforeFlushListener.php

#![expect(
    clippy::disallowed_types,
    reason = "a listener is shared by the event managers (Arc)"
)]

use std::any::Any;
use std::sync::Arc;

use php2rs_doctrine_event_manager::{
    EventArgs, EventListener, EventManagerInterface, ListenerError, undefined_method,
};
use php2rs_doctrine_orm::event::ManagerEventArgs;
use php2rs_doctrine_orm::object::EntityObject;

use super::persisted_objects_tracker::PersistedObjectsTracker;
use crate::configuration::Configuration;

/// `Zenstruck\Foundry\Persistence\InitializeTrackedGhostsBeforeFlushListener`.
#[derive(Debug, Clone, Copy, Default)]
pub struct InitializeTrackedGhostsBeforeFlushListener;

impl InitializeTrackedGhostsBeforeFlushListener {
    /// `InitializeTrackedGhostsBeforeFlushListener::class`.
    pub const CLASS: &'static str =
        "Zenstruck\\Foundry\\Persistence\\InitializeTrackedGhostsBeforeFlushListener";

    /// `registerTo($eventManager, $eventName)`.
    pub fn register_to(event_manager: &dyn EventManagerInterface, event_name: &str) {
        let registered = event_manager
            .get_listeners(event_name)
            .iter()
            .any(|(_, listener)| listener.class() == Self::CLASS);
        if !registered {
            event_manager.add_event_listener(&[event_name], Arc::new(Self));
        }
    }

    /// `preFlush($args)`.
    fn pre_flush(args: &ManagerEventArgs) -> Result<(), ListenerError> {
        if !Configuration::is_booted() {
            return Ok(());
        }

        let om = args.get_object_manager();

        for object in PersistedObjectsTracker::tracked_objects() {
            let Some(entity) = object
                .downcast_ref::<EntityObject>()
                .filter(|entity| entity.is_uninitialized_lazy_object())
            else {
                continue;
            };

            // contains() only checks the identity map: it does not initialize the ghost
            if om.contains(&object)? {
                entity.initialize()?;
            }
        }
        Ok(())
    }
}

impl EventListener for InitializeTrackedGhostsBeforeFlushListener {
    fn call(&self, event_name: &str, event_args: &dyn EventArgs) -> Result<(), ListenerError> {
        if event_name != "preFlush" {
            return Err(undefined_method(Self::CLASS, event_name));
        }
        (event_args as &dyn Any)
            .downcast_ref::<ManagerEventArgs>()
            .map_or(Ok(()), Self::pre_flush)
    }

    fn class(&self) -> &str {
        Self::CLASS
    }
}

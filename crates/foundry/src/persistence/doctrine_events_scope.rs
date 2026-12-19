//! Port of `DoctrineEventsScope`: the listener classes disabled during a
//! single root `create()`, and their restorations, replayed after the
//! root flush.
//!
//! The scope calls `PersistenceManager::disableDoctrineEvents()` through
//! [`DisableDoctrineEvents`], which `PersistenceManager` implements (and a
//! test stubs, as PHPUnit's `createStub()` does).
//!
//! Upstream: zenstruck/foundry src/Persistence/DoctrineEventsScope.php

#![expect(
    clippy::disallowed_types,
    reason = "the persistence manager is a shared object (Arc), as PHP shares objects"
)]

use std::sync::{Arc, Mutex, MutexGuard};
use std::{fmt, mem};

use php_value::Thrown;
use php2rust_doctrine_event_manager::{EventListener, EventManagerInterface};

use crate::poison::ignore_poison;

/// A restoration: `callable(): void`.
pub type Restorer = Box<dyn FnOnce() + Send>;

/// `PersistenceManager::disableDoctrineEvents($entityClass,
/// $disabledClasses)`: disables the listeners (all of them for an empty
/// list) and gives what restores them.
pub trait DisableDoctrineEvents: Send + Sync {
    /// `disableDoctrineEvents($entityClass, $disabledClasses)`.
    ///
    /// # Errors
    ///
    /// What disabling the listeners throws.
    fn disable_doctrine_events(
        &self,
        entity_class: &str,
        disabled_classes: &[String],
    ) -> Result<Restorer, Thrown>;
}

/// The listeners removed from each event, in order.
pub(crate) type RemovedListeners = Vec<(String, Arc<dyn EventListener>)>;

/// Removes the listeners of the classes `disabled_classes` (all of them
/// for an empty list) from every event but `kept_events`.
pub(crate) fn remove_listeners(
    event_manager: &dyn EventManagerInterface,
    disabled_classes: &[String],
    kept_events: &[&str],
) -> RemovedListeners {
    let mut removed = Vec::new();

    for (event_name, listeners) in event_manager.get_all_listeners() {
        if kept_events.contains(&event_name.as_str()) {
            continue;
        }

        for (_, listener) in listeners {
            if disabled_classes.is_empty()
                || disabled_classes
                    .iter()
                    .any(|class| class == listener.class())
            {
                event_manager.remove_event_listener(&[&event_name], &listener);
                removed.push((event_name.clone(), listener));
            }
        }
    }

    removed
}

/// Adds the listeners [`remove_listeners`] removed again.
pub(crate) fn restore_listeners(
    event_manager: &dyn EventManagerInterface,
    removed: RemovedListeners,
) {
    for (event_name, listener) in removed {
        event_manager.add_event_listener(&[&event_name], listener);
    }
}

/// The scope's properties.
#[derive(Default)]
struct State {
    /// `null` = disabling not requested, `[]` = disable all.
    disabled_classes: Option<Vec<String>>,
    restorers: Vec<Restorer>,
    registered: Vec<String>,
    open: bool,
}

/// `Zenstruck\Foundry\Persistence\DoctrineEventsScope`.
pub struct DoctrineEventsScope {
    persistence_manager: Arc<dyn DisableDoctrineEvents>,
    state: Mutex<State>,
}

impl fmt::Debug for DoctrineEventsScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DoctrineEventsScope")
            .field("open", &self.is_open())
            .finish_non_exhaustive()
    }
}

impl DoctrineEventsScope {
    /// `new DoctrineEventsScope($persistenceManager)`.
    #[must_use]
    pub fn new(persistence_manager: Arc<dyn DisableDoctrineEvents>) -> Self {
        Self {
            persistence_manager,
            state: Mutex::new(State {
                open: true,
                ..State::default()
            }),
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(ignore_poison)
    }

    /// `isOpen()`.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.state().open
    }

    /// `disable($entityClass, $disabledClasses)`: merges the given
    /// listener classes into the scope (`None`: nothing requested, an
    /// empty list: all), then disables all the accumulated classes for
    /// the entity class.
    ///
    /// # Errors
    ///
    /// What disabling the listeners throws; the registration can then be
    /// retried.
    pub fn disable(
        &self,
        entity_class: &str,
        disabled_classes: Option<&[String]>,
    ) -> Result<(), Thrown> {
        let mut state = self.state();

        state.disabled_classes = match (disabled_classes, state.disabled_classes.take()) {
            (None, current) => current,
            (Some(requested), None) => Some(requested.to_vec()),
            (Some(requested), Some(current)) if requested.is_empty() || current.is_empty() => {
                Some(Vec::new())
            }
            (Some(requested), Some(current)) => {
                let mut merged: Vec<String> = Vec::with_capacity(current.len() + requested.len());
                for class in current.into_iter().chain(requested.iter().cloned()) {
                    if !merged.contains(&class) {
                        merged.push(class);
                    }
                }
                Some(merged)
            }
        };

        let Some(disabled) = state.disabled_classes.clone() else {
            return Ok(());
        };

        let mut sorted_classes = disabled.clone();
        sorted_classes.sort();
        let key = format!("{entity_class}\0{}", sorted_classes.join("\0"));
        if state.registered.contains(&key) {
            return Ok(());
        }

        let persistence_manager = Arc::clone(&self.persistence_manager);
        drop(state);
        let restorer = persistence_manager.disable_doctrine_events(entity_class, &disabled)?;

        {
            let mut state = self.state();
            state.restorers.push(restorer);
            // marked only after success, so a failed registration can be retried
            state.registered.push(key);
        }
        Ok(())
    }

    /// `close()`: restores the listeners, in the reverse order.
    pub fn close(&self) {
        let restorers = {
            let mut state = self.state();
            state.open = false;
            state.registered.clear();
            mem::take(&mut state.restorers)
        };

        // reverse order: when the same class was disabled twice with different lists,
        // restoration must go through the intermediate state before the original one
        for restore in restorers.into_iter().rev() {
            restore();
        }
    }
}

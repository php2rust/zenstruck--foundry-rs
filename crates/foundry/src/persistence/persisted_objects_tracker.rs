//! Port of `PersistedObjectsTracker`: resets the objects the factories
//! persisted as lazy ghosts, which load their state again when they are
//! next used.
//!
//! The tracked objects are static in PHP ("to be kept between two
//! `kernel.reset` events"); they are per thread here, as
//! [`Configuration`]'s instance is. `\WeakMap` is a list of weak
//! handles, in insertion order.
//!
//! `registerPreFlushGhostInitializer()` (and its listener,
//! `InitializeTrackedGhostsBeforeFlushListener`) is not called: the ports'
//! managers know native lazy objects, for which upstream's strategies
//! register nothing.
//!
//! Upstream: zenstruck/foundry src/Persistence/PersistedObjectsTracker.php

#![expect(
    clippy::disallowed_types,
    reason = "the tracker is shared by the container and the event dispatcher (Arc), as PHP shares objects"
)]

use std::cell::RefCell;
use std::slice;
use std::sync::{Arc, Weak};

use php_value::value::same_object;
use php_value::{Object, PhpArray, PhpObject, Thrown, Value};
use symfony_event_dispatcher::dependency_injection::CallableObject;
use symfony_event_dispatcher::{
    Callable, EventDispatcherInterface, EventObject, Throwable, UndefinedMethod,
};

use super::event::AfterPersist;
use crate::configuration::Configuration;
use crate::object::doctrine_object::{is_uninitialized_lazy_object, reset_as_lazy_ghost};

/// An entry of `self::$trackedObjects`: the object and its identifier.
struct Tracked {
    object: Weak<dyn PhpObject>,
    id: PhpArray,
}

impl Tracked {
    /// Whether the entry is of `object`.
    fn is(&self, object: &Object) -> bool {
        self.object
            .upgrade()
            .is_some_and(|known| same_object(&known, object))
    }
}

thread_local! {
    /// `private static \WeakMap $trackedObjects`.
    static TRACKED_OBJECTS: RefCell<Vec<Tracked>> = const { RefCell::new(Vec::new()) };
}

/// `self::$trackedObjects[$object] ?? null`.
fn tracked_id(object: &Object) -> Option<PhpArray> {
    TRACKED_OBJECTS.with_borrow(|tracked| {
        tracked
            .iter()
            .find(|entry| entry.is(object))
            .map(|entry| entry.id.clone())
    })
}

/// `unset(self::$trackedObjects[$object])`.
fn untrack(object: &Object) {
    TRACKED_OBJECTS.with_borrow_mut(|tracked| {
        tracked.retain(|entry| entry.object.strong_count() > 0 && !entry.is(object));
    });
}

/// `self::$trackedObjects[$object] = $id`.
fn track(object: &Object, id: PhpArray) {
    TRACKED_OBJECTS.with_borrow_mut(|tracked| {
        if let Some(entry) = tracked.iter_mut().find(|entry| entry.is(object)) {
            entry.id = id;
        } else {
            tracked.push(Tracked {
                object: Arc::downgrade(object),
                id,
            });
        }
    });
}

/// `Zenstruck\Foundry\Persistence\PersistedObjectsTracker`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PersistedObjectsTracker;

impl PersistedObjectsTracker {
    /// `PersistedObjectsTracker::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\Persistence\\PersistedObjectsTracker";

    /// The tracker as a service: a listener of its events, with the
    /// `refresh()` that `kernel.reset` calls.
    #[must_use]
    pub fn service() -> Value {
        CallableObject::new(Arc::new(Self))
            .with_methods(&["refresh"], |method, _arguments| {
                method
                    .eq_ignore_ascii_case("refresh")
                    .then(|| Self::refresh().map(|()| Value::Null))
            })
            .into_value()
    }

    /// `refresh()`.
    ///
    /// # Errors
    ///
    /// What resetting an object throws.
    pub fn refresh() -> Result<(), Thrown> {
        if !Configuration::is_booted() {
            return Ok(());
        }

        for (object, id) in tracked_with_ids() {
            reset_object_as_lazy_ghost(&object, id)?;
        }
        Ok(())
    }

    /// `afterPersistHook($event)`.
    ///
    /// # Errors
    ///
    /// What [`Self::add()`] throws.
    pub fn after_persist_hook(event: &AfterPersist) -> Result<(), Thrown> {
        if event.factory.definition.is_proxy_factory() || !event.factory.is_autorefresh_enabled()? {
            return Ok(());
        }

        Self::add(slice::from_ref(&event.object))
    }

    /// `add(...$objects)`.
    ///
    /// # Errors
    ///
    /// What booting Foundry, the mapping or resetting an object throws.
    pub fn add(objects: &[Object]) -> Result<(), Thrown> {
        for object in objects {
            let configuration = Configuration::instance()?;
            let persistence = configuration.persistence()?;

            // ie: in-memory objects in a kernel without their persistence strategy
            if !persistence.has_persistence_for(object)? {
                continue;
            }

            if let Some(id) = tracked_id(object).filter(|id| !id.is_empty()) {
                reset_object_as_lazy_ghost(object, id)?;

                continue;
            }

            track(object, persistence.get_identifier_values(object)?);
        }
        Ok(())
    }

    /// `PersistedObjectsTracker::reset()`.
    pub fn reset() {
        drop(TRACKED_OBJECTS.take());
    }

    /// `PersistedObjectsTracker::countObjects()`.
    #[must_use]
    pub fn count_objects() -> usize {
        TRACKED_OBJECTS.with_borrow(|tracked| {
            tracked
                .iter()
                .filter(|entry| entry.object.strong_count() > 0)
                .count()
        })
    }

    /// `PersistedObjectsTracker::trackedObjects()`.
    #[must_use]
    pub fn tracked_objects() -> Vec<Object> {
        tracked_with_ids()
            .into_iter()
            .map(|(object, _)| object)
            .collect()
    }
}

/// The tracked objects that have an identifier, with it: a snapshot, as
/// initializing a ghost changes the map.
fn tracked_with_ids() -> Vec<(Object, PhpArray)> {
    TRACKED_OBJECTS.with_borrow(|tracked| {
        tracked
            .iter()
            .filter(|entry| !entry.id.is_empty())
            .filter_map(|entry| Some((entry.object.upgrade()?, entry.id.clone())))
            .collect()
    })
}

/// `resetObjectAsLazyGhost($object, $id)`.
fn reset_object_as_lazy_ghost(object: &Object, id: PhpArray) -> Result<(), Thrown> {
    if is_uninitialized_lazy_object(object) {
        return Ok(());
    }

    // resetAsLazyGhost() destroys the object's state: capture it so it can be
    // restored if the database row no longer exists when the ghost initializes
    let snapshot = object.properties();
    reset_as_lazy_ghost(object, move |object| {
        // prevent some weird recursion in some edge cases, caused by kernel.reset
        untrack(object);

        Configuration::instance()?
            .persistence()?
            .autorefresh(object, &id, Some(&snapshot))?;

        track(object, id.clone());
        Ok(())
    })
}

impl Callable for PersistedObjectsTracker {
    fn class(&self) -> &'static str {
        Self::CLASS
    }

    /// `refresh()` and `afterPersistHook($event)`.
    fn call(
        &self,
        method: &str,
        event: &mut dyn EventObject,
        _event_name: &str,
        _dispatcher: &dyn EventDispatcherInterface,
    ) -> Result<(), Throwable> {
        if method.eq_ignore_ascii_case("refresh") {
            return Ok(Self::refresh()?);
        }
        if !method.eq_ignore_ascii_case("afterPersistHook") {
            return Err(UndefinedMethod::error(Self::CLASS, method));
        }
        match event.downcast_ref::<AfterPersist>() {
            Some(event) => Ok(Self::after_persist_hook(event)?),
            None => Err(Box::new(Thrown::new(
                "TypeError",
                format!(
                    "{}::afterPersistHook(): Argument #1 ($event) must be of type Zenstruck\\Foundry\\Persistence\\Event\\AfterPersist, {} given",
                    Self::CLASS,
                    event.class()
                ),
                0,
            ))),
        }
    }
}

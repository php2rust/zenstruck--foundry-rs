//! Port of `PersistedObjectsTracker`: the objects that Foundry persisted
//! or found.
//!
//! [`PersistedObjectsTracker::refresh()`] makes each of them an uninitialized
//! lazy ghost, which loads itself again from the database at its next use
//! (auto-refresh).
//!
//! PHP's static `\WeakMap` belongs to the process; here it belongs to the
//! thread, as [`Configuration`]'s instance does. PHP's garbage collector
//! frees objects that hold each other; Rust does not, so such objects stay
//! in the map until [`PersistedObjectsTracker::reset()`].
//!
//! Upstream: zenstruck/foundry src/Persistence/PersistedObjectsTracker.php

#![expect(
    clippy::disallowed_types,
    reason = "the map holds weak references to PHP objects, which are shared (Arc)"
)]

use std::cell::RefCell;
use std::sync::{Arc, Mutex, Weak};

use php2rs_compatibility_tools::value::value::same_object;
use php2rs_compatibility_tools::value::{Object, PhpArray, PhpObject, Thrown};
use php2rs_doctrine_orm::object::EntityObject;
use symfony_event_dispatcher::{
    Callable, EventDispatcherInterface, EventObject, Throwable, UndefinedMethod,
};

use super::event::AfterPersist;
use crate::configuration::Configuration;
use crate::poison::ignore_poison;

/// A tracked object, with its identifier values.
type Tracked = (Weak<dyn PhpObject>, PhpArray);

thread_local! {
    /// `self::$trackedObjects`.
    static TRACKED_OBJECTS: RefCell<Vec<Tracked>> = const { RefCell::new(Vec::new()) };
}

/// `Zenstruck\Foundry\Persistence\PersistedObjectsTracker`.
#[derive(Debug, Clone, Copy, Default)]
pub struct PersistedObjectsTracker;

/// Whether `weak` is a reference to `object`.
fn refers_to(weak: &Weak<dyn PhpObject>, object: &Object) -> bool {
    weak.upgrade()
        .is_some_and(|tracked| same_object(&tracked, object))
}

/// `self::$trackedObjects[$object] ?? null`.
fn tracked_id(object: &Object) -> Option<PhpArray> {
    TRACKED_OBJECTS.with_borrow(|tracked| {
        tracked
            .iter()
            .find(|(weak, _)| refers_to(weak, object))
            .map(|(_, id)| id.clone())
    })
}

/// `unset(self::$trackedObjects[$object])`.
fn untrack(object: &Object) {
    TRACKED_OBJECTS.with_borrow_mut(|tracked| tracked.retain(|(weak, _)| !refers_to(weak, object)));
}

/// `self::$trackedObjects[$object] = $id`.
fn track(object: &Object, id: PhpArray) {
    TRACKED_OBJECTS.with_borrow_mut(|tracked| {
        if let Some((_, known)) = tracked.iter_mut().find(|(weak, _)| refers_to(weak, object)) {
            *known = id;
        } else {
            tracked.push((Arc::downgrade(object), id));
        }
    });
}

/// The live objects with their identifier values.
fn entries() -> Vec<(Object, PhpArray)> {
    TRACKED_OBJECTS.with_borrow_mut(|tracked| {
        tracked.retain(|(weak, _)| weak.strong_count() > 0);
        tracked
            .iter()
            .filter_map(|(weak, id)| weak.upgrade().map(|object| (object, id.clone())))
            .collect()
    })
}

impl PersistedObjectsTracker {
    /// `PersistedObjectsTracker::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\Persistence\\PersistedObjectsTracker";

    /// `refresh()`: makes each tracked object an uninitialized lazy ghost.
    ///
    /// # Errors
    ///
    /// PHP's error for an object that is being initialized.
    #[expect(clippy::unused_self, reason = "upstream's instance method")]
    pub fn refresh(self) -> Result<(), Thrown> {
        if !Configuration::is_booted() {
            return Ok(());
        }

        for (object, id) in entries() {
            if !id.is_empty() {
                reset_object_as_lazy_ghost(&object, id)?;
            }
        }
        Ok(())
    }

    /// `afterPersistHook($event)`.
    ///
    /// # Errors
    ///
    /// What [`Self::add()`] throws.
    pub fn after_persist_hook(self, event: &AfterPersist) -> Result<(), Thrown> {
        if event.factory.definition.is_proxy_factory() || !event.factory.is_autorefresh_enabled()? {
            return Ok(());
        }

        self.add([&event.object])
    }

    /// `add(...$objects)`.
    ///
    /// # Errors
    ///
    /// What booting Foundry or the mapping throws.
    #[expect(
        clippy::unused_self,
        clippy::should_implement_trait,
        reason = "upstream's instance method"
    )]
    pub fn add<'a>(self, objects: impl IntoIterator<Item = &'a Object>) -> Result<(), Thrown> {
        for object in objects {
            let configuration = Configuration::instance()?;
            let persistence = configuration.persistence()?;
            // ie: in-memory objects in a kernel without their persistence strategy
            if !persistence.has_persistence_for(object)? {
                continue;
            }

            // a flush could occur once the object is reset as an uninitialized lazy ghost:
            // its object manager must not compute a changeset from it
            persistence.register_pre_flush_ghost_initializer(object.class())?;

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
        // the objects are dropped once the map is free again
        drop(TRACKED_OBJECTS.take());
    }

    /// `PersistedObjectsTracker::countObjects()`.
    #[must_use]
    pub fn count_objects() -> usize {
        entries().len()
    }

    /// `PersistedObjectsTracker::trackedObjects()`.
    #[must_use]
    pub fn tracked_objects() -> Vec<Object> {
        entries()
            .into_iter()
            .filter(|(_, id)| !id.is_empty())
            .map(|(object, _)| object)
            .collect()
    }
}

/// `resetObjectAsLazyGhost($object, $id)`.
fn reset_object_as_lazy_ghost(object: &Object, id: PhpArray) -> Result<(), Thrown> {
    let Some(entity) = object.downcast_ref::<EntityObject>() else {
        return Ok(());
    };
    if entity.is_uninitialized_lazy_object() {
        return Ok(());
    }

    // reset_as_lazy_ghost() destroys the object's state: capture it so it can be
    // restored if the database row no longer exists when the ghost initializes
    let snapshot = Mutex::new(entity.magic_serialize());
    entity.reset_as_lazy_ghost(move |object| {
        // prevent some weird recursion in some edge cases, caused by kernel.reset
        untrack(object);

        let captured = snapshot.lock().unwrap_or_else(ignore_poison).clone();
        Configuration::instance()?
            .persistence()?
            .autorefresh(object, &id, captured.as_ref())?;

        // PHP frees the initializer, with the objects that the snapshot holds
        drop(snapshot.lock().unwrap_or_else(ignore_poison).take());

        track(object, id.clone());
        Ok(())
    })
}

impl Callable for PersistedObjectsTracker {
    fn class(&self) -> &'static str {
        Self::CLASS
    }

    fn call(
        &self,
        method: &str,
        event: &mut dyn EventObject,
        _event_name: &str,
        _dispatcher: &dyn EventDispatcherInterface,
    ) -> Result<(), Throwable> {
        match method {
            "refresh" => Ok(self.refresh()?),
            "afterPersistHook" => match event.downcast_ref::<AfterPersist>() {
                Some(event) => Ok(self.after_persist_hook(event)?),
                None => Err(Box::new(Thrown::new(
                    "TypeError",
                    format!(
                        "{}::afterPersistHook(): Argument #1 ($event) must be of type Zenstruck\\Foundry\\Persistence\\Event\\AfterPersist, {} given",
                        Self::CLASS,
                        event.class()
                    ),
                    0,
                ))),
            },
            _ => Err(UndefinedMethod::error(Self::CLASS, method)),
        }
    }
}

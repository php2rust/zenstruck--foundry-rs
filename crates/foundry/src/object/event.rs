//! Port of the events a factory dispatches around the instantiation of an
//! object, and of `HookListenerFilter`, the listener of an
//! `#[AsFoundryHook]` method.
//!
//! `Event` is an interface of PHP's, which the events here and
//! [`AfterPersist`] implement; [`object_class_name_of()`] calls its
//! method on a dispatched event.
//!
//! Upstream: zenstruck/foundry src/Object/Event/Event.php src/Object/Event/BeforeInstantiate.php src/Object/Event/AfterInstantiate.php src/Object/Event/HookListenerFilter.php

use std::fmt;

use php_value::{Object, PhpArray, Thrown};
use symfony_event_dispatcher::dependency_injection::callable_of;
use symfony_event_dispatcher::{
    Callable, EventDispatcherInterface, EventObject, Object as ListenerObject, Throwable,
    UndefinedMethod,
};

use crate::factory::Factory;
use crate::persistence::event::AfterPersist;

/// `Zenstruck\Foundry\Object\Event\Event`.
const EVENT: &str = "Zenstruck\\Foundry\\Object\\Event\\Event";

/// `Zenstruck\Foundry\Object\Event\Event`: an event of Foundry.
pub trait Event: EventObject {
    /// `objectClassName()`.
    fn object_class_name(&self) -> &str;
}

/// `Zenstruck\Foundry\Object\Event\BeforeInstantiate`: its listeners
/// change the parameters.
#[derive(Debug)]
pub struct BeforeInstantiate {
    /// `$parameters`.
    pub parameters: PhpArray,
    /// `$objectClass`.
    pub object_class: String,
    /// `$factory`.
    pub factory: Factory,
}

impl EventObject for BeforeInstantiate {
    fn class(&self) -> &'static str {
        "Zenstruck\\Foundry\\Object\\Event\\BeforeInstantiate"
    }
}

impl Event for BeforeInstantiate {
    fn object_class_name(&self) -> &str {
        &self.object_class
    }
}

/// `Zenstruck\Foundry\Object\Event\AfterInstantiate`.
#[derive(Debug)]
pub struct AfterInstantiate {
    /// `$object`.
    pub object: Object,
    /// `$parameters`.
    pub parameters: PhpArray,
    /// `$factory`.
    pub factory: Factory,
}

impl EventObject for AfterInstantiate {
    fn class(&self) -> &'static str {
        "Zenstruck\\Foundry\\Object\\Event\\AfterInstantiate"
    }
}

impl Event for AfterInstantiate {
    fn object_class_name(&self) -> &str {
        self.object.class()
    }
}

/// `$event->objectClassName()`, `None` when `$event` is not an `Event`.
#[must_use]
pub fn object_class_name_of(event: &dyn EventObject) -> Option<&str> {
    event
        .downcast_ref::<BeforeInstantiate>()
        .map(Event::object_class_name)
        .or_else(|| {
            event
                .downcast_ref::<AfterInstantiate>()
                .map(Event::object_class_name)
        })
        .or_else(|| {
            event
                .downcast_ref::<AfterPersist>()
                .map(Event::object_class_name)
        })
}

/// `Zenstruck\Foundry\Object\Event\HookListenerFilter`: calls a listener
/// for the objects of one class, or of any class.
pub struct HookListenerFilter {
    listener: ListenerObject,
    method: String,
    object_class: Option<String>,
}

impl fmt::Debug for HookListenerFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HookListenerFilter")
            .field("listener", &self.listener.class())
            .field("method", &self.method)
            .field("object_class", &self.object_class)
            .finish()
    }
}

impl HookListenerFilter {
    /// `HookListenerFilter::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\Object\\Event\\HookListenerFilter";

    /// `new HookListenerFilter($listener, $objectClass)`, `$listener`
    /// being `[$object, 'method']`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` when the listener is not callable.
    pub fn new(listener: &PhpArray, object_class: Option<String>) -> Result<Self, Thrown> {
        let object = listener.get(&0.into()).and_then(callable_of);
        let method = listener
            .get(&1.into())
            .and_then(php_value::Value::to_php_string);
        match (object, method) {
            (Some(listener), Some(method)) => Ok(Self {
                listener,
                method: method.to_string_lossy().into_owned(),
                object_class,
            }),
            _ => Err(Thrown::new(
                "InvalidArgumentException",
                "Listener must be a callable, \"array\" given.",
                0,
            )),
        }
    }
}

impl Callable for HookListenerFilter {
    fn class(&self) -> &'static str {
        Self::CLASS
    }

    /// `__invoke($event)`.
    fn call(
        &self,
        method: &str,
        event: &mut dyn EventObject,
        event_name: &str,
        dispatcher: &dyn EventDispatcherInterface,
    ) -> Result<(), Throwable> {
        if !method.eq_ignore_ascii_case("__invoke") {
            return Err(UndefinedMethod::error(Self::CLASS, method));
        }

        let Some(event_class) = object_class_name_of(event) else {
            return Err(Box::new(Thrown::new(
                "TypeError",
                format!(
                    "{}::__invoke(): Argument #1 ($event) must be of type {EVENT}, {} given",
                    Self::CLASS,
                    event.class()
                ),
                0,
            )));
        };

        if self
            .object_class
            .as_deref()
            .is_some_and(|object_class| object_class != event_class)
        {
            return Ok(());
        }

        self.listener
            .call(&self.method, event, event_name, dispatcher)
    }
}

//! `tests/Fixture/Events/`: the factory and the event listener of
//! `EventsTest`.
//!
//! Upstream: zenstruck/foundry tests/Fixture/Events/FactoryWithEventListeners.php tests/Fixture/Events/FoundryEventListener.php tests/Fixture/Entity/EntityForEventListeners.php

use php2rs_compatibility_tools::value::{Object, Thrown, Value, php_array};
use php2rs_zenstruck_foundry::factory::{Attributes, Factory, FactoryDefinition, FactoryKind};
use php2rs_zenstruck_foundry::object::event::{AfterInstantiate, BeforeInstantiate};
use php2rs_zenstruck_foundry::persistence::event::AfterPersist;
use symfony_event_dispatcher::{
    Callable, EventDispatcherInterface, EventObject, Throwable, UndefinedMethod,
};

use super::edge_cases::promoting_constructor;
use super::{entity, prop, s, text};

/// `EntityForEventListeners::class`.
const ENTITY_FOR_EVENT_LISTENERS: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\EntityForEventListeners";

/// `FoundryEventListener::class`.
pub const FOUNDRY_EVENT_LISTENER: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Events\\FoundryEventListener";

/// Declares the entity's constructor.
pub fn register() {
    promoting_constructor(ENTITY_FOR_EVENT_LISTENERS, &["name"]);
}

/// `...\Events\FactoryWithEventListeners`.
#[derive(Debug, Default)]
pub struct FactoryWithEventListeners;

impl FactoryDefinition for FactoryWithEventListeners {
    fn factory_class(&self) -> &'static str {
        "Zenstruck\\Foundry\\Tests\\Fixture\\Events\\FactoryWithEventListeners"
    }

    fn kind(&self) -> FactoryKind {
        FactoryKind::PersistentObject
    }

    fn class(&self) -> &'static str {
        ENTITY_FOR_EVENT_LISTENERS
    }

    fn defaults(&self) -> Result<Attributes, Thrown> {
        Ok(Attributes::Array(php_array![
            "name" => Factory::faker()?.sentence(6, true),
        ]))
    }
}

/// `...\Events\FoundryEventListener`: every method appends the event's
/// short name to the name of an `EntityForEventListeners`, then its own
/// suffix.
#[derive(Debug)]
pub struct FoundryEventListener;

/// `$event->object->name = "{$this->name($event->object->name, $event)}$suffix"`,
/// for an `EntityForEventListeners`.
fn rename(object: &Object, event_name: &str, suffix: &str) {
    if object.instance_of(ENTITY_FOR_EVENT_LISTENERS) {
        let name = format!("{}\n{event_name}{suffix}", text(&prop(object, "name")));
        entity(object).set("name", s(&name));
    }
}

impl Callable for FoundryEventListener {
    fn class(&self) -> &'static str {
        FOUNDRY_EVENT_LISTENER
    }

    fn call(
        &self,
        method: &str,
        event: &mut dyn EventObject,
        _event_name: &str,
        _dispatcher: &dyn EventDispatcherInterface,
    ) -> Result<(), Throwable> {
        let suffix = match method {
            "beforeInstantiate" | "afterInstantiate" | "afterPersist" => "",
            "beforeInstantiateWithFoundryAttribute"
            | "afterInstantiateWithFoundryAttribute"
            | "afterPersistWithFoundryAttribute" => " with Foundry attribute",
            "globalBeforeInstantiate" | "globalAfterInstantiate" | "globalAfterPersist" => {
                " global"
            }
            _ => return Err(UndefinedMethod::error(FOUNDRY_EVENT_LISTENER, method)),
        };

        if let Some(event) = event.downcast_mut::<BeforeInstantiate>() {
            if event.object_class == ENTITY_FOR_EVENT_LISTENERS {
                let name = event
                    .parameters
                    .get(&"name".into())
                    .map_or_else(String::new, text);
                let name = format!("{name}\nBeforeInstantiate{suffix}");
                event.parameters.insert("name", Value::from(name));
            }
        } else if let Some(event) = event.downcast_ref::<AfterInstantiate>() {
            rename(&event.object, "AfterInstantiate", suffix);
        } else if let Some(event) = event.downcast_ref::<AfterPersist>() {
            rename(&event.object, "AfterPersist", suffix);
        }
        Ok(())
    }
}

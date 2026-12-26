//! Port of `AfterPersist`, the event a factory dispatches once its object
//! is persisted.
//!
//! Upstream: zenstruck/foundry src/Persistence/Event/AfterPersist.php

use php2rs_compatibility_tools::value::{Object, PhpArray};
use symfony_event_dispatcher::EventObject;

use crate::factory::Factory;
use crate::object::event::Event;

/// `Zenstruck\Foundry\Persistence\Event\AfterPersist`.
#[derive(Debug)]
pub struct AfterPersist {
    /// `$object`.
    pub object: Object,
    /// `$parameters`.
    pub parameters: PhpArray,
    /// `$factory`.
    pub factory: Factory,
}

impl EventObject for AfterPersist {
    fn class(&self) -> &'static str {
        "Zenstruck\\Foundry\\Persistence\\Event\\AfterPersist"
    }
}

impl Event for AfterPersist {
    fn object_class_name(&self) -> &str {
        self.object.class()
    }
}

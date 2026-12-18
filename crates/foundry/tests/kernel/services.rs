//! The Rust constructors of the fixture services the test kernel makes:
//! PHP's container runs `new $class(...)`, a Rust container calls these.
//!
//! Upstream: zenstruck/foundry tests/Fixture/InMemory/InMemoryAddressRepository.php tests/Fixture/InMemory/InMemoryContactRepository.php tests/Fixture/DoctrineCascadeRelationship/ChangeCascadePersistOnLoadClassMetadataListener.php tests/Fixture/DoctrineCascadeRelationship/DoctrineCascadeRelationshipMetadata.php

#![expect(
    clippy::disallowed_types,
    reason = "listeners are shared by the container and the event manager (Arc)"
)]

use std::any::Any;
use std::sync::{Arc, Mutex, PoisonError};

use doctrine_bundle::services::orm::ListenerObject;
use php_value::{PhpArray, Value};
use php2rust_doctrine_event_manager::{EventArgs, EventListener, ListenerError, undefined_method};
use php2rust_doctrine_orm::event::LoadClassMetadataEventArgs;
use symfony_dependency_injection::class_metadata::{ClassMetadata, ClassRegistry};
use symfony_dependency_injection::exception::Result;

use super::CASCADE_LISTENER;

/// `DoctrineCascadeRelationshipMetadata`: whether a relationship cascades
/// the persist operation (and removes orphans).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoctrineCascadeRelationshipMetadata {
    /// `$class`.
    pub class: String,
    /// `$field`.
    pub field: String,
    /// `$cascade`.
    pub cascade: bool,
    /// `$orphanRemoval`.
    pub orphan_removal: bool,
}

/// `ChangeCascadePersistOnLoadClassMetadataListener`: changes the
/// "cascade persist" value of the relationships of its metadata when
/// Doctrine loads their class's mapping.
#[derive(Debug, Default)]
pub struct ChangeCascadePersistOnLoadClassMetadataListener {
    metadata: Mutex<Vec<DoctrineCascadeRelationshipMetadata>>,
}

impl ChangeCascadePersistOnLoadClassMetadataListener {
    /// `withMetadata($metadata)`.
    pub fn with_metadata(&self, metadata: Vec<DoctrineCascadeRelationshipMetadata>) {
        *self.metadata.lock().unwrap_or_else(PoisonError::into_inner) = metadata;
    }

    /// `loadClassMetadata($eventArgs)`.
    fn load_class_metadata(&self, event_args: &LoadClassMetadataEventArgs) {
        let class_metadata = event_args.get_class_metadata();
        let name = class_metadata.read().name.clone();

        for metadatum in self
            .metadata
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
        {
            if name == metadatum.class {
                let mut class_metadata = class_metadata.write();
                if let Some(mapping) = class_metadata
                    .association_mappings
                    .get_mut(&metadatum.field)
                {
                    mapping.cascade = if metadatum.cascade {
                        vec!["persist".to_owned()]
                    } else {
                        Vec::new()
                    };

                    if metadatum.orphan_removal {
                        mapping.orphan_removal = true;
                    }
                }
            }
        }
    }
}

impl EventListener for ChangeCascadePersistOnLoadClassMetadataListener {
    fn call(&self, event_name: &str, event_args: &dyn EventArgs) -> Result<(), ListenerError> {
        match event_name {
            "loadClassMetadata" => {
                if let Some(event_args) =
                    (event_args as &dyn Any).downcast_ref::<LoadClassMetadataEventArgs>()
                {
                    self.load_class_metadata(event_args);
                }
                Ok(())
            }
            _ => Err(undefined_method(CASCADE_LISTENER, event_name)),
        }
    }

    fn class(&self) -> &str {
        CASCADE_LISTENER
    }
}

/// Sets the constructor of `class`.
fn add(
    registry: &mut ClassRegistry,
    class: &str,
    constructor: impl Fn(&PhpArray) -> Result<Value> + Send + Sync + 'static,
) {
    let metadata = registry
        .class(class)
        .map_or_else(|| ClassMetadata::class(class), |c| (*c).clone())
        .with_constructor(constructor);
    registry.add_class(metadata);
}

/// `public static function _class(): string { return $target; }` of the
/// in-memory repository `class`.
fn in_memory_repository(registry: &mut ClassRegistry, class: &str, target: &str) {
    let Some(metadata) = registry.class(class) else {
        return;
    };
    let mut metadata = (*metadata).clone();
    for method in &mut metadata.methods {
        if method.name == "_class" {
            method.returns = Some(Value::from(target));
        }
    }
    registry.add_class(metadata);
}

/// Adds the constructors of the fixture services to `registry`.
pub fn register_classes(registry: &mut ClassRegistry) {
    in_memory_repository(
        registry,
        "Zenstruck\\Foundry\\Tests\\Fixture\\InMemory\\InMemoryAddressRepository",
        "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\Address",
    );
    in_memory_repository(
        registry,
        "Zenstruck\\Foundry\\Tests\\Fixture\\InMemory\\InMemoryContactRepository",
        "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\Contact",
    );
    add(registry, CASCADE_LISTENER, |_| {
        let listener: Arc<dyn EventListener> =
            Arc::new(ChangeCascadePersistOnLoadClassMetadataListener::default());
        Ok(ListenerObject::value(CASCADE_LISTENER, &[], listener))
    });
}

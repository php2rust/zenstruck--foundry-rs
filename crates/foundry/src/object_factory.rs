//! Port of `ObjectFactory`: a factory of objects
//! ([`FactoryKind::Object`], and what `PersistentObjectFactory`
//! inherits): instantiation with hooks, the instantiator, reused objects.
//!
//! Not ported: proxies (`ProxyGenerator::unwrap()` leaves an object as it
//! is).
//!
//! [`FactoryKind::Object`]: crate::factory::FactoryKind::Object
//!
//! Upstream: zenstruck/foundry src/ObjectFactory.php

#![expect(
    clippy::disallowed_types,
    reason = "hooks are shared by a factory's clones (Arc), as PHP clones share them"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_doctrine_persistence::php_reflection::{ReflectionProperty, class_info};

use crate::configuration::Configuration;
use crate::factory::{
    AfterInstantiate, Attributes, BeforeInstantiate, Factory, OBJECT_FACTORY, debug_type, ordered,
};
use crate::object::event;
use crate::object::hydrator::Hydrator;
use crate::object::instantiator::InstantiatorCallable;

/// The types `ReflectionNamedType::isBuiltin()` is true for.
const BUILTIN_TYPES: &[&str] = &[
    "int", "float", "string", "bool", "array", "mixed", "iterable", "object", "callable", "null",
    "void", "never", "false", "true", "static",
];

impl Factory {
    /// `ObjectFactory::create($attributes)`.
    pub(crate) fn object_create(&self, attributes: Attributes) -> Result<Object, Thrown> {
        let mut parameters = self.normalize_attributes(attributes)?;

        for hook in ordered(&self.before_instantiate) {
            parameters = hook(parameters, self.class(), self)?;
        }

        let parameters = self.normalize_parameters(&parameters)?;

        let object = self.instantiator()?.invoke(&parameters, self.class())?;

        for hook in ordered(&self.after_instantiate) {
            hook(&object, &parameters, self)?;
        }

        Ok(object)
    }

    /// `instantiateWith($instantiator)`.
    #[must_use]
    pub fn instantiate_with(&self, instantiator: impl Into<InstantiatorCallable>) -> Self {
        let mut clone = self.clone();
        clone.instantiator = Some(instantiator.into());
        clone
    }

    /// `instantiator()`.
    ///
    /// # Errors
    ///
    /// `FoundryNotBooted`.
    pub fn instantiator(&self) -> Result<InstantiatorCallable, Thrown> {
        match &self.instantiator {
            Some(instantiator) => Ok(instantiator.clone()),
            None => Ok(Configuration::instance()?.instantiator.clone()),
        }
    }

    /// `beforeInstantiate($callback, $priority)`.
    #[must_use]
    pub fn before_instantiate(&self, callback: BeforeInstantiate, priority: i64) -> Self {
        let mut clone = self.clone();
        clone
            .before_instantiate
            .entry(priority)
            .or_default()
            .push(callback);
        clone
    }

    /// `afterInstantiate($callback, $priority)`.
    #[must_use]
    pub fn after_instantiate(&self, callback: AfterInstantiate, priority: i64) -> Self {
        let mut clone = self.clone();
        clone
            .after_instantiate
            .entry(priority)
            .or_default()
            .push(callback);
        clone
    }

    /// `reuse(...$objects)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` for a factory, PHP's `TypeError`
    /// for a value that is not an object.
    pub fn reuse(&self, objects: &[Value]) -> Result<Self, Thrown> {
        if objects.is_empty() {
            return Ok(self.clone());
        }

        let mut clone = self.clone();

        for (position, object) in objects.iter().enumerate() {
            let Value::Object(object) = object else {
                return Err(Thrown::new(
                    "TypeError",
                    format!(
                        "{OBJECT_FACTORY}::reuse(): Argument #{} must be of type object, {} given",
                        position + 1,
                        debug_type(object)
                    ),
                    0,
                ));
            };

            // ProxyGenerator::unwrap($object, withAutoRefresh: false): no proxies here

            if Self::of_object(object).is_some() {
                return Err(Thrown::new(
                    "InvalidArgumentException",
                    "Cannot reuse a factory.",
                    0,
                ));
            }

            let class = object.class().to_owned();
            match clone
                .reused_objects
                .iter_mut()
                .find(|(known, _)| *known == class)
            {
                Some(slot) => slot.1 = object.clone(),
                None => clone.reused_objects.push((class, object.clone())),
            }
        }

        Ok(clone)
    }

    /// `hydrator()`.
    ///
    /// # Errors
    ///
    /// `FoundryNotBooted`.
    pub fn hydrator(&self) -> Result<Hydrator, Thrown> {
        Ok(match self.instantiator()? {
            InstantiatorCallable::Instantiator(instantiator) => instantiator.hydrator().clone(),
            InstantiatorCallable::Callable(_) => Hydrator::default(),
        })
    }

    /// `ObjectFactory::normalizeParameter($field, $value)`: propagates the
    /// "reused" objects to a factory in the attributes.
    pub(crate) fn object_normalize_parameter(
        &self,
        field: &str,
        value: Value,
    ) -> Result<Value, Thrown> {
        let mut value = value;

        if let Some(factory) = Self::of(&value)
            && factory.kind().is_object()
        {
            let mut factory = factory.clone();

            // propagate "reused" objects
            for (class, item) in &self.reused_objects {
                // "reused" item in the target factory have priority, if they are of the same type
                if !factory
                    .reused_objects
                    .iter()
                    .any(|(known, _)| known == class)
                {
                    factory = factory.reuse(&[Value::Object(item.clone())])?;
                }
            }

            value = factory.value();
        }

        self.factory_normalize_parameter(field, value)
    }

    /// `normalizeReusedAttributes()`: the properties of the class whose
    /// type a reused object has.
    pub(crate) fn normalize_reused_attributes(&self) -> PhpArray {
        let mut attributes = PhpArray::new();

        if self.reused_objects.is_empty() {
            return attributes;
        }

        for property in properties(self.class()) {
            let Some(ty) = property.get_type() else {
                continue;
            };
            let type_name = ty.get_name();

            // a union or intersection type is not a \ReflectionNamedType
            if type_name.contains(['|', '&'])
                || BUILTIN_TYPES.contains(&type_name.to_ascii_lowercase().as_str())
            {
                continue;
            }

            if let Some((_, object)) = self
                .reused_objects
                .iter()
                .find(|(class, _)| class.eq_ignore_ascii_case(type_name))
            {
                attributes.insert(property.get_name(), Value::Object(object.clone()));
                continue;
            }

            // test if reused object is a subclass of the property's type
            if let Some((_, object)) = self
                .reused_objects
                .iter()
                .find(|(_, object)| object.instance_of(type_name))
            {
                attributes.insert(property.get_name(), Value::Object(object.clone()));
            }
        }

        attributes
    }

    /// `ObjectFactory::initializeInternal()`: dispatches Foundry's events,
    /// when there is an event dispatcher.
    pub(crate) fn object_initialize_internal(self) -> Result<Self, Thrown> {
        if !Configuration::is_booted() || !Configuration::instance()?.has_event_dispatcher() {
            return Ok(self);
        }

        Ok(self
            .before_instantiate(
                Arc::new(|parameters, object_class, used_factory| {
                    let mut hook = event::BeforeInstantiate {
                        parameters,
                        object_class: object_class.to_owned(),
                        factory: used_factory.clone(),
                    };
                    Configuration::dispatch(&mut hook)?;

                    Ok(hook.parameters)
                }),
                0,
            )
            .after_instantiate(
                Arc::new(|object, parameters, used_factory| {
                    Configuration::dispatch(&mut event::AfterInstantiate {
                        object: object.clone(),
                        parameters: parameters.clone(),
                        factory: used_factory.clone(),
                    })
                }),
                0,
            ))
    }

    /// `reusedObjects()`.
    #[must_use]
    pub fn reused_objects(&self) -> Vec<Object> {
        self.reused_objects
            .iter()
            .map(|(_, object)| object.clone())
            .collect()
    }
}

/// `(new \ReflectionClass($class))->getProperties()`: the properties the
/// class declares, then those of its parents that are not private.
fn properties(class: &str) -> Vec<ReflectionProperty> {
    let mut properties: Vec<ReflectionProperty> = Vec::new();
    let mut current = class_info(class);
    let mut depth = 0;
    while let Some(info) = current {
        for property in info.properties() {
            if properties
                .iter()
                .any(|known| known.get_name() == property.name())
            {
                continue;
            }
            let Ok(reflection) = ReflectionProperty::new(info.name(), property.name()) else {
                continue;
            };
            if depth > 0 && reflection.is_private() {
                continue;
            }
            properties.push(reflection);
        }
        depth += 1;
        current = info.parent().filter(|_| depth < 64).and_then(class_info);
    }
    properties
}

//! The stories of `tests/Fixture/Stories/`: each PHP story class is a
//! [`StoryClass`] and its [`Story`].
//!
//! Upstream: zenstruck/foundry tests/Fixture/Stories/ServiceStory.php tests/Fixture/Stories/EntityStory.php tests/Fixture/Stories/EntityPoolStory.php tests/Fixture/Stories/ObjectStory.php tests/Fixture/Stories/PersistenceDisabledStory.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by its factories (Arc)"
)]

use std::sync::Arc;

use foundry::factory::{Attributes, Factory};
use foundry::story::{Story, StoryClass, StoryObject};
use php_value::{PhpArray, Thrown, Value, php_array};

use super::factories::{GenericEntityFactory, Object1Factory};

/// `ServiceStory::class`.
pub const SERVICE_STORY: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Stories\\ServiceStory";

/// `$object->$method(...$arguments)` on a PHP object of another package.
fn call_method(value: &Value, method: &str) -> Result<Value, Thrown> {
    value
        .as_object()
        .and_then(|object| object.call_method(method, &[]))
        .unwrap_or_else(|| {
            Err(Thrown::new(
                "Error",
                format!(
                    "Call to undefined method {}::{method}()",
                    value.debug_type()
                ),
                0,
            ))
        })
}

/// `GenericEntityFactory::createOne($attributes)`.
fn generic_entity(attributes: PhpArray) -> Result<Value, Thrown> {
    Factory::create_one(
        Arc::new(GenericEntityFactory),
        Attributes::Array(attributes),
    )
}

/// `final class ServiceStory extends Story`: a story service, with the
/// router.
pub struct ServiceStory {
    /// `RouterInterface $router`.
    pub router: Value,
}

impl Story for ServiceStory {
    fn build(&self, story: &StoryObject) -> Result<(), Thrown> {
        let host = call_method(&call_method(&self.router, "getContext")?, "getHost")?;
        story.add_state("foo", generic_entity(php_array!["prop1" => host])?, None)?;
        Ok(())
    }
}

/// `final class EntityStory extends Story`.
struct EntityStory;

impl Story for EntityStory {
    fn build(&self, story: &StoryObject) -> Result<(), Thrown> {
        story.add_state(
            "foo",
            generic_entity(php_array!["prop1" => "foo"])?,
            Some("pool"),
        )?;
        story.add_state(
            "bar",
            generic_entity(php_array!["prop1" => "bar"])?,
            Some("pool"),
        )?;
        story.add_state("int", Value::Int(12), None)?;
        story.add_state("float", Value::Float(12.12), None)?;
        story.add_state("string", Value::from("dummyString"), None)?;
        story.add_state("bool", Value::Bool(true), None)?;
        story.add_state(
            "array",
            Value::Array(PhpArray::list(vec![
                Value::Int(12),
                Value::from("dummyString"),
                Value::Array(PhpArray::list(vec![Value::Bool(true), Value::Float(12.12)])),
            ])),
            None,
        )?;
        story.add_state("null", Value::Null, None)?;
        Ok(())
    }
}

/// `EntityStory::class`.
pub const ENTITY_STORY: StoryClass = StoryClass {
    name: "Zenstruck\\Foundry\\Tests\\Fixture\\Stories\\EntityStory",
    new: || Ok(Box::new(EntityStory)),
};

/// `final class EntityPoolStory extends Story`.
struct EntityPoolStory;

impl Story for EntityPoolStory {
    fn build(&self, story: &StoryObject) -> Result<(), Thrown> {
        let class = ENTITY_POOL_STORY.name;
        story.add_state(
            "foo",
            generic_entity(php_array!["prop1" => "foo"])?,
            Some(class),
        )?;
        story.add_to_pool(
            class,
            Value::Array(PhpArray::list(Factory::create_many(
                Arc::new(GenericEntityFactory),
                2,
                Attributes::default(),
            )?)),
        )?;

        // story can access its own state
        story.add_state("foo2", story.get_state("foo")?, Some(class))?;

        // story can access its own pool
        story.add_state(
            "random-from-own-pool",
            ENTITY_POOL_STORY.get_random(class)?,
            None,
        )?;
        Ok(())
    }
}

/// `EntityPoolStory::class`.
pub const ENTITY_POOL_STORY: StoryClass = StoryClass {
    name: "Zenstruck\\Foundry\\Tests\\Fixture\\Stories\\EntityPoolStory",
    new: || Ok(Box::new(EntityPoolStory)),
};

/// `final class ObjectStory extends Story`.
struct ObjectStory;

impl Story for ObjectStory {
    fn build(&self, story: &StoryObject) -> Result<(), Thrown> {
        story.add_state(
            "foo",
            Factory::create_one(Arc::new(Object1Factory::default()), Attributes::default())?,
            Some("pool"),
        )?;
        Ok(())
    }
}

/// `ObjectStory::class`.
pub const OBJECT_STORY: StoryClass = StoryClass {
    name: "Zenstruck\\Foundry\\Tests\\Fixture\\Stories\\ObjectStory",
    new: || Ok(Box::new(ObjectStory)),
};

/// `final class PersistenceDisabledStory extends Story`.
struct PersistenceDisabledStory;

impl Story for PersistenceDisabledStory {
    fn build(&self, story: &StoryObject) -> Result<(), Thrown> {
        let entity = Factory::new(Arc::new(GenericEntityFactory), Attributes::default())?
            .without_persisting()
            .create(Attributes::default())?;
        story.add_state("foo", entity, Some("pool"))?;
        Ok(())
    }
}

/// `PersistenceDisabledStory::class`.
pub const PERSISTENCE_DISABLED_STORY: StoryClass = StoryClass {
    name: "Zenstruck\\Foundry\\Tests\\Fixture\\Stories\\PersistenceDisabledStory",
    new: || Ok(Box::new(PersistenceDisabledStory)),
};

//! The stories of `tests/Fixture/Stories/`: each PHP story class is a
//! [`StoryClass`] and its [`Story`].
//!
//! Upstream: zenstruck/foundry tests/Fixture/Stories/ServiceStory.php tests/Fixture/Stories/EntityStory.php tests/Fixture/Stories/EntityPoolStory.php tests/Fixture/Stories/DocumentStory.php tests/Fixture/Stories/DocumentPoolStory.php tests/Fixture/Stories/ObjectStory.php tests/Fixture/Stories/PersistenceDisabledStory.php tests/Fixture/Stories/GlobalStory.php tests/Fixture/Stories/GlobalInvokableService.php tests/Fixture/Stories/Fixtures/FixtureStory.php tests/Fixture/Stories/Fixtures/FixtureInGroupStory.php tests/Fixture/Stories/Fixtures/FixtureUsingAnotherFixtureStory.php tests/Fixture/Stories/Fixtures/FailingFixtureStory.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by its factories (Arc)"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value, php_array};
use php2rs_zenstruck_foundry::factory::{Attributes, Factory, FactoryDefinition};
use php2rs_zenstruck_foundry::persistence::functions::persist;
use php2rs_zenstruck_foundry::story::{Story, StoryClass, StoryObject};

use super::documents::{GLOBAL_DOCUMENT, GenericDocumentFactory};
use super::factories::{GenericEntityFactory, Object1Factory};
use crate::kernel::Persistence;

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

/// `build()` of `EntityStory` and of `DocumentStory`; the entities, but not
/// the documents, are in the pool `$pool`.
fn build_model_story(
    story: &StoryObject,
    factory: &Arc<dyn FactoryDefinition>,
    pool: Option<&str>,
) -> Result<(), Thrown> {
    for prop1 in ["foo", "bar"] {
        let object = Factory::create_one(
            Arc::clone(factory),
            Attributes::Array(php_array!["prop1" => prop1]),
        )?;
        story.add_state(prop1, object, pool)?;
    }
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

/// `build()` of `EntityPoolStory` and of `DocumentPoolStory` (`$class`).
fn build_model_pool_story(
    story: &StoryObject,
    factory: &Arc<dyn FactoryDefinition>,
    class: &StoryClass,
) -> Result<(), Thrown> {
    let pool = class.name;
    let object = Factory::create_one(
        Arc::clone(factory),
        Attributes::Array(php_array!["prop1" => "foo"]),
    )?;
    story.add_state("foo", object, Some(pool))?;
    story.add_to_pool(
        pool,
        Value::Array(PhpArray::list(Factory::create_many(
            Arc::clone(factory),
            2,
            Attributes::default(),
        )?)),
    )?;

    // story can access its own state
    story.add_state("foo2", story.get_state("foo")?, Some(pool))?;

    // story can access its own pool
    story.add_state("random-from-own-pool", class.get_random(pool)?, None)?;
    Ok(())
}

/// A story of generic entities or documents: its class, name and `build()`.
macro_rules! model_story {
    ($constant:ident, $story:ident, $build:expr) => {
        #[doc = concat!("`final class ", stringify!($story), " extends Story`.")]
        struct $story;

        impl Story for $story {
            fn build(&self, story: &StoryObject) -> Result<(), Thrown> {
                let build: fn(&StoryObject) -> Result<(), Thrown> = $build;
                build(story)
            }
        }

        #[doc = concat!("`", stringify!($story), "::class`.")]
        pub const $constant: StoryClass = StoryClass {
            name: concat!(
                "Zenstruck\\Foundry\\Tests\\Fixture\\Stories\\",
                stringify!($story)
            ),
            new: || Ok(Box::new($story)),
        };
    };
}

/// `GenericEntityFactory::class`.
fn entities() -> Arc<dyn FactoryDefinition> {
    Arc::new(GenericEntityFactory)
}

/// `GenericDocumentFactory::class`.
fn documents() -> Arc<dyn FactoryDefinition> {
    Arc::new(GenericDocumentFactory)
}

model_story!(ENTITY_STORY, EntityStory, |story| {
    build_model_story(story, &entities(), Some("pool"))
});
model_story!(ENTITY_POOL_STORY, EntityPoolStory, |story| {
    build_model_pool_story(story, &entities(), &ENTITY_POOL_STORY)
});
model_story!(DOCUMENT_STORY, DocumentStory, |story| {
    build_model_story(story, &documents(), None)
});
model_story!(DOCUMENT_POOL_STORY, DocumentPoolStory, |story| {
    build_model_pool_story(story, &documents(), &DOCUMENT_POOL_STORY)
});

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

/// `GlobalEntity::class`.
pub const GLOBAL_ENTITY: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\GlobalEntity";

/// `final class GlobalStory extends Story`.
struct GlobalStory;

impl Story for GlobalStory {
    fn build(&self, story: &StoryObject) -> Result<(), Thrown> {
        let add = |class: &str, name: &str, pool: &str, array: &str| -> Result<(), Thrown> {
            let object = Value::Object(persist(class, Attributes::default())?);
            story.add_state(name, object.clone(), Some(pool))?;
            story.add_state(array, Value::Array(PhpArray::list(vec![object])), None)?;
            Ok(())
        };
        if Persistence::current().has_orm() {
            add(
                GLOBAL_ENTITY,
                "globalEntity",
                "globalEntities",
                "globalEntitiesArray",
            )?;
        }
        if Persistence::current().has_mongo() {
            add(
                GLOBAL_DOCUMENT,
                "globalDocument",
                "globalDocuments",
                "globalDocumentsArray",
            )?;
        }
        Ok(())
    }
}

/// `GlobalStory::class`.
pub const GLOBAL_STORY: StoryClass = StoryClass {
    name: "Zenstruck\\Foundry\\Tests\\Fixture\\Stories\\GlobalStory",
    new: || Ok(Box::new(GlobalStory)),
};

/// `GlobalInvokableService::class`.
pub const GLOBAL_INVOKABLE_SERVICE: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Stories\\GlobalInvokableService";

/// `final class GlobalInvokableService`.
#[derive(Debug)]
pub struct GlobalInvokableService;

impl PhpObject for GlobalInvokableService {
    fn class(&self) -> &str {
        GLOBAL_INVOKABLE_SERVICE
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        name.eq_ignore_ascii_case("__invoke").then(|| {
            if Persistence::current().has_orm() {
                persist(GLOBAL_ENTITY, Attributes::default())?;
            }
            if Persistence::current().has_mongo() {
                persist(GLOBAL_DOCUMENT, Attributes::default())?;
            }
            Ok(Value::Null)
        })
    }
}

/// `GenericEntityFactory::createOne(['prop1' => $prop1])`.
fn generic_entity_with_prop1(prop1: &str) -> Result<(), Thrown> {
    generic_entity(php_array!["prop1" => prop1]).map(drop)
}

/// A story of `tests/Fixture/Stories/Fixtures/`: its name and `build()`.
macro_rules! fixture_story {
    ($constant:ident, $story:ident, $build:expr) => {
        #[doc = concat!("`#[AsFixture] final class ", stringify!($story), " extends Story`.")]
        struct $story;

        impl Story for $story {
            fn build(&self, _story: &StoryObject) -> Result<(), Thrown> {
                let build: fn() -> Result<(), Thrown> = $build;
                build()
            }
        }

        #[doc = concat!("`", stringify!($story), "::class`.")]
        pub const $constant: StoryClass = StoryClass {
            name: concat!(
                "Zenstruck\\Foundry\\Tests\\Fixture\\Stories\\Fixtures\\",
                stringify!($story)
            ),
            new: || Ok(Box::new($story)),
        };
    };
}

fixture_story!(FIXTURE_STORY, FixtureStory, || {
    generic_entity_with_prop1("fixture-story")
});
fixture_story!(FIXTURE_IN_GROUP_STORY, FixtureInGroupStory, || {
    generic_entity_with_prop1("fixture-story-for-group")
});
fixture_story!(
    FIXTURE_USING_ANOTHER_FIXTURE_STORY,
    FixtureUsingAnotherFixtureStory,
    || {
        generic_entity_with_prop1("fixture-using-another-fixture")?;

        FIXTURE_STORY.load().map(drop)
    }
);
fixture_story!(FAILING_FIXTURE_STORY, FailingFixtureStory, || {
    generic_entity_with_prop1("failing-fixture")?;

    Err(Thrown::new(
        "RuntimeException",
        "This story fails after persisting an entity.",
        0,
    ))
});

/// The fixture stories the test kernel makes as services.
pub const FIXTURE_STORIES: [StoryClass; 4] = [
    FIXTURE_STORY,
    FIXTURE_IN_GROUP_STORY,
    FIXTURE_USING_ANOTHER_FIXTURE_STORY,
    FAILING_FIXTURE_STORY,
];

/// Declares the stories that are named by a string.
pub fn register() {
    GLOBAL_STORY.declare();
    for story in FIXTURE_STORIES {
        story.declare();
    }
}

/// `ServiceStory`: a story with dependencies, which only the container
/// makes.
pub const SERVICE_STORY_CLASS: StoryClass = StoryClass {
    name: SERVICE_STORY,
    new: || {
        Err(Thrown::new(
            "ArgumentCountError",
            format!(
                "Too few arguments to function {SERVICE_STORY}::__construct(), 0 passed and exactly 1 expected"
            ),
            0,
        ))
    },
};

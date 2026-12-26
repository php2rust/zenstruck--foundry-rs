//! Upstream: zenstruck/foundry tests/Integration/Persistence/StoryTest.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by its factories (Arc)"
)]

use std::collections::BTreeSet;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_zenstruck_foundry::factory::{Factory, FactoryDefinition};
use php2rs_zenstruck_foundry::story::StoryClass;
use rstest::rstest;

use super::generic_factory_test_case::ok;
use crate::fixture::classes::{GENERIC_ENTITY, GENERIC_MODEL, OBJECT1};
use crate::fixture::documents::GenericDocumentFactory;
use crate::fixture::factories::GenericEntityFactory;
use crate::fixture::stories::{
    DOCUMENT_POOL_STORY, DOCUMENT_STORY, ENTITY_POOL_STORY, ENTITY_STORY, OBJECT_STORY,
    PERSISTENCE_DISABLED_STORY,
};
use crate::fixture::{call, object, prop, text};
use crate::kernel::Persistence;
use crate::kernel::foundry_test::{KernelTest, TestClass, Traits};

/// `StoryTest` (`use Factories, ResetDatabase;`).
fn test_with(persistence: Persistence) -> KernelTest {
    KernelTest::start(&TestClass::with_persistence(
        "Zenstruck\\Foundry\\Tests\\Integration\\Persistence\\StoryTest",
        Traits::FactoriesAndResetDatabase,
        persistence,
    ))
}

/// The test with Doctrine ORM.
fn test() -> KernelTest {
    test_with(Persistence::Orm)
}

/// The test of a data set, with the persistence layer of `story`.
fn test_of(story: &StoryClass) -> KernelTest {
    test_with(if story.name.contains("Document") {
        Persistence::Mongo
    } else {
        Persistence::Orm
    })
}

/// `$value->getProp1()`.
fn prop1(value: &Value) -> String {
    text(&call(&object(value), "getProp1", &[]))
}

/// `[12, 'dummyString', [true, 12.12]]`.
fn array() -> Value {
    Value::Array(PhpArray::list(vec![
        Value::Int(12),
        Value::from("dummyString"),
        Value::Array(PhpArray::list(vec![Value::Bool(true), Value::Float(12.12)])),
    ]))
}

/// `GenericEntityFactory::class`.
fn generic_entity_factory() -> Arc<dyn FactoryDefinition> {
    Arc::new(GenericEntityFactory)
}

/// `GenericDocumentFactory::class`.
fn generic_document_factory() -> Arc<dyn FactoryDefinition> {
    Arc::new(GenericDocumentFactory)
}

/// `storiesProvider()`.
#[rstest]
#[case::entity_story(ENTITY_STORY, generic_entity_factory())]
#[case::document_story(DOCUMENT_STORY, generic_document_factory())]
fn stories_only_loaded_once(
    #[case] story: StoryClass,
    #[case] factory: Arc<dyn FactoryDefinition>,
) {
    let _test = test_of(&story);
    let none = PhpArray::new();

    ok(ok(Factory::repository(&factory)).assert().empty(&none));

    ok(story.load());
    ok(story.load());
    ok(story.load());

    ok(ok(Factory::repository(&factory)).assert().count(2, &none));
}

#[rstest]
#[case::entity_story(ENTITY_STORY, generic_entity_factory())]
#[case::document_story(DOCUMENT_STORY, generic_document_factory())]
fn can_access_story_state(#[case] story: StoryClass, #[case] _factory: Arc<dyn FactoryDefinition>) {
    let _test = test_of(&story);

    assert_eq!("foo", prop1(&ok(story.get("foo"))));
    assert_eq!("bar", prop1(&ok(story.get("bar"))));
    assert_eq!(Value::Int(12), ok(story.get("int")));
    assert_eq!(Value::Float(12.12), ok(story.get("float")));
    assert_eq!(Value::from("dummyString"), ok(story.get("string")));
    assert_eq!(Value::Bool(true), ok(story.get("bool")));
    assert_eq!(array(), ok(story.get("array")));
    assert!(ok(story.get("null")).is_null());
}

/// `$story::$name()`: `__callStatic()`, which is `get($name)`.
#[rstest]
#[case::entity_story(ENTITY_STORY, generic_entity_factory())]
#[case::document_story(DOCUMENT_STORY, generic_document_factory())]
fn can_access_story_state_with_magic_call(
    #[case] story: StoryClass,
    #[case] _factory: Arc<dyn FactoryDefinition>,
) {
    let _test = test_of(&story);

    assert_eq!("foo", prop1(&ok(story.get("foo"))));
    assert_eq!("bar", prop1(&ok(story.get("bar"))));
    assert_eq!(Value::Int(12), ok(story.get("int")));
    assert_eq!(Value::Float(12.12), ok(story.get("float")));
    assert_eq!(Value::from("dummyString"), ok(story.get("string")));
    assert_eq!(Value::Bool(true), ok(story.get("bool")));
    assert_eq!(array(), ok(story.get("array")));
    assert!(ok(story.get("null")).is_null());
}

/// `$story::load()->$name()`: `__call()`, which is `getState($name)`.
#[rstest]
#[case::entity_story(ENTITY_STORY, generic_entity_factory())]
#[case::document_story(DOCUMENT_STORY, generic_document_factory())]
fn can_access_story_state_with_magic_call_on_instance(
    #[case] story: StoryClass,
    #[case] _factory: Arc<dyn FactoryDefinition>,
) {
    let _test = test_of(&story);
    let state = |name: &str| ok(ok(story.load()).get_state(name));

    assert_eq!("foo", prop1(&state("foo")));
    assert_eq!("bar", prop1(&state("bar")));
    assert_eq!(Value::Int(12), state("int"));
    assert_eq!(Value::Float(12.12), state("float"));
    assert_eq!(Value::from("dummyString"), state("string"));
    assert_eq!(Value::Bool(true), state("bool"));
    assert_eq!(array(), state("array"));
    assert!(state("null").is_null());
}

#[rstest]
#[case::entity_story(ENTITY_STORY, generic_entity_factory())]
#[case::document_story(DOCUMENT_STORY, generic_document_factory())]
fn cannot_access_invalid_object(
    #[case] story: StoryClass,
    #[case] _factory: Arc<dyn FactoryDefinition>,
) {
    let _test = test_of(&story);

    let e = story.get("invalid").expect_err("an exception");
    assert_eq!("InvalidArgumentException", e.class);
}

/// `poolStoriesProvider()`.
#[rstest]
#[case::entity_pool_story(ENTITY_POOL_STORY)]
#[case::document_pool_story(DOCUMENT_POOL_STORY)]
fn can_get_random_object_set_from_pool(#[case] story: StoryClass) {
    let _test = test_of(&story);

    let objects = ok(story.get_random_set(story.name, 2));

    assert_eq!(2, objects.len());
}

#[rstest]
#[case::entity_pool_story(ENTITY_POOL_STORY)]
#[case::document_pool_story(DOCUMENT_POOL_STORY)]
fn can_get_random_object_from_pool(#[case] story: StoryClass) {
    let _test = test_of(&story);
    let mut ids = Vec::new();
    let unique = |ids: &[Value]| {
        ids.iter()
            .map(|id| format!("{id:?}"))
            .collect::<BTreeSet<_>>()
            .len()
    };

    while 50 != ids.len() && 3 != unique(&ids) {
        let object = object(&ok(story.get_random(story.name)));
        assert!(object.instance_of(GENERIC_MODEL));
        ids.push(prop(&object, "id"));
    }

    assert_eq!(3, unique(&ids));
}

#[rstest]
#[case::entity_pool_story(ENTITY_POOL_STORY)]
#[case::document_pool_story(DOCUMENT_POOL_STORY)]
fn can_get_random_object_range_from_pool(#[case] story: StoryClass) {
    let _test = test_of(&story);
    let mut counts = Vec::new();

    while 3 != counts.iter().collect::<BTreeSet<_>>().len() {
        counts.push(ok(story.get_random_range(story.name, 0, 2)).len());
    }

    assert_eq!(3, counts.iter().collect::<BTreeSet<_>>().len());
    assert!(counts.contains(&0));
    assert!(counts.contains(&1));
    assert!(counts.contains(&2));
    assert!(!counts.contains(&3));
    assert!(!counts.contains(&4));
}

#[rstest]
#[case::entity_pool_story(ENTITY_POOL_STORY)]
#[case::document_pool_story(DOCUMENT_POOL_STORY)]
fn story_can_access_its_own_pool(#[case] story: StoryClass) {
    let _test = test_of(&story);

    let item = object(&ok(story.get("random-from-own-pool")));

    assert!(item.instance_of(GENERIC_MODEL));

    assert!(["foo", "default1"].contains(&text(&call(&item, "getProp1", &[])).as_str()));
}

#[test]
fn can_use_story_with_simple_object() {
    let _test = test();

    ok(OBJECT_STORY.load());
    assert!(object(&ok(OBJECT_STORY.get("foo"))).instance_of(OBJECT1));
}

#[test]
fn can_use_story_with_persistence_disabled() {
    let _test = test();

    ok(PERSISTENCE_DISABLED_STORY.load());
    assert!(object(&ok(PERSISTENCE_DISABLED_STORY.get("foo"))).instance_of(GENERIC_ENTITY));
}

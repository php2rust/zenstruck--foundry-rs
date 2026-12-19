//! Upstream: zenstruck/foundry tests/Integration/ResetDatabase/OrmEdgeCaseWithTraitsTest.php tests/Integration/ResetDatabase/OrmEdgeCaseTestCase.php

use foundry::factory::Attributes;
use foundry::persistence::functions::{flush_after, persistent_factory, repository};
use php_value::{PhpArray, Value, php_array};

use super::{assert_global_entities, test_class};
use crate::fixture::classes::RELATIONSHIP_WITH_GLOBAL_ENTITY;
use crate::fixture::stories::{GLOBAL_ENTITY, GLOBAL_STORY};
use crate::fixture::{call, object};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::KernelTest;

#[test]
fn it_can_use_flush_after_and_entity_from_global_state() {
    let _test = KernelTest::start(&test_class(
        "Zenstruck\\Foundry\\Tests\\Integration\\ResetDatabase\\OrmEdgeCaseWithTraitsTest",
    ));
    let relationship_with_global_entity_factory = ok(persistent_factory(
        RELATIONSHIP_WITH_GLOBAL_ENTITY,
        Attributes::default(),
    ));
    let global_entities_count =
        i64::try_from(ok(repository(GLOBAL_ENTITY).count(&PhpArray::new()))).expect("a count");

    ok(flush_after(|| {
        relationship_with_global_entity_factory.create(Attributes::Array(
            php_array!["globalEntity" => GLOBAL_STORY.get("globalEntity")?],
        ))
    }));

    // assert no extra GlobalEntity have been created
    assert_global_entities(global_entities_count);

    let relationships = repository(RELATIONSHIP_WITH_GLOBAL_ENTITY);
    ok(relationships.assert().count(1, &PhpArray::new()));

    let global_entity = || ok(GLOBAL_STORY.get("globalEntity"));
    let get_global_entity =
        |entity: Option<Value>| call(&object(&entity.expect("an entity")), "getGlobalEntity", &[]);
    let entity = ok(relationships.first("id")).map(Value::Object);
    assert!(global_entity().identical(&get_global_entity(entity)));

    let entity = ok(relationships.last("id")).map(Value::Object);
    assert!(global_entity().identical(&get_global_entity(entity)));
}

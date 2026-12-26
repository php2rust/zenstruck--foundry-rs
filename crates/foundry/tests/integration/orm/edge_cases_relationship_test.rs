//! Upstream: zenstruck/foundry tests/Integration/ORM/EdgeCasesRelationshipTest.php
//!
//! `#[UsingRelationships]` gives no data sets in the recorded
//! environment: each test runs once, on the mapping of the fixtures.

#![expect(
    clippy::disallowed_types,
    reason = "hooks are shared by a factory's clones (Arc)"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Value, php_array};
use php2rs_doctrine_orm::collection_object as collection;
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_zenstruck_foundry::factory::{Attributes, Factory};
use php2rs_zenstruck_foundry::factory_collection::Sequence;
use php2rs_zenstruck_foundry::persistence::functions::refresh;
use php2rs_zenstruck_foundry::persistence::persistent_object_factory::PRIORITY_SCHEDULE_FOR_INSERT;

use super::edge_case::{
    assert_collection_count, assert_count, assert_same, create, entity_manager, factory, many, with,
};
use crate::fixture::edge_cases::edge_case;
use crate::fixture::{assert_throws, call, entity, object, prop, s, text};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// `EdgeCasesRelationshipTest` (`use Factories, RequiresORM, ResetDatabase;`).
fn test() -> KernelTest {
    KernelTest::new(
        "Zenstruck\\Foundry\\Tests\\Integration\\ORM\\EdgeCasesRelationshipTest",
        Traits::FactoriesAndResetDatabase,
    )
}

/// `$object->$getter()`.
fn get(object: &Object, getter: &str) -> Value {
    call(object, getter, &[])
}

#[test]
fn inversed_relationship_mandatory() {
    let _test = test();
    let owning_side_entity_factory =
        factory(edge_case!("RichDomainMandatoryRelationship\\OwningSide"));
    let inversed_side_entity_factory =
        factory(edge_case!("RichDomainMandatoryRelationship\\InversedSide"));

    let inversed_side_entity = create(
        &inversed_side_entity_factory,
        php_array!["relations" => many(&owning_side_entity_factory, 2)],
    );

    assert_collection_count(2, &get(&inversed_side_entity, "getRelations"));
    assert_count(&owning_side_entity_factory, 2);
    assert_count(&inversed_side_entity_factory, 1);
}

#[test]
fn inverse_one_to_one_with_non_nullable_inverse_side() {
    let _test = test();
    let owning_side_factory = factory(edge_case!(
        "InversedOneToOneWithNonNullableOwning\\OwningSide"
    ));
    let inverse_side_factory = factory(edge_case!(
        "InversedOneToOneWithNonNullableOwning\\InverseSide"
    ));

    let inverse_side = create(
        &inverse_side_factory,
        php_array!["owningSide" => owning_side_factory.value()],
    );

    assert_count(&owning_side_factory, 1);
    assert_count(&inverse_side_factory, 1);

    let owning_side = object(&get(&inverse_side, "getOwningSide"));
    assert_same(&inverse_side, &prop(&owning_side, "inverseSide"));
}

#[test]
fn inverse_one_to_one_with_both_nullable() {
    let _test = test();
    let owning_side_factory = factory(edge_case!("InversedOneToOneWithSetter\\OwningSide"));
    let inverse_side_factory = factory(edge_case!("InversedOneToOneWithSetter\\InverseSide"));

    let inverse_side = create(
        &inverse_side_factory,
        php_array!["owningSide" => owning_side_factory.value()],
    );

    assert_count(&owning_side_factory, 1);
    assert_count(&inverse_side_factory, 1);

    let owning_side = object(&get(&inverse_side, "getOwningSide"));
    assert_same(&inverse_side, &prop(&owning_side, "inverseSide"));
}

#[test]
fn inverse_one_to_one_with_one_to_many() {
    let _test = test();
    let inverse_side_factory = factory(edge_case!("InversedOneToOneWithOneToMany\\InverseSide"));
    let owning_side_factory = factory(edge_case!("InversedOneToOneWithOneToMany\\OwningSide"));
    // "with()" attribute emulates what would be found in the "defaults()" method in a real factory
    let item_factory = with(
        &factory(edge_case!("InversedOneToOneWithOneToMany\\Item")),
        php_array!["owningSide" => owning_side_factory.value()],
    );

    let inverse_side = create(
        &inverse_side_factory,
        php_array![
            "owningSide" => with(
                &owning_side_factory,
                php_array!["items" => many(&item_factory, 2)],
            ).value(),
        ],
    );

    assert_count(&owning_side_factory, 1);
    assert_count(&inverse_side_factory, 1);
    assert_count(&item_factory, 2);

    let owning_side = object(&get(&inverse_side, "getOwningSide"));
    assert_same(&inverse_side, &prop(&owning_side, "inverseSide"));
    assert_collection_count(2, &get(&owning_side, "getItems"));
}

#[test]
fn many_to_many_to_self_referencing_inverse_side() {
    let _test = test();
    let owning_side_factory = factory(edge_case!("ManyToOneToSelfReferencing\\OwningSide"));
    let inverse_side_factory = factory(edge_case!(
        "ManyToOneToSelfReferencing\\SelfReferencingInverseSide"
    ));

    create(
        &owning_side_factory,
        php_array!["inverseSide" => inverse_side_factory.value()],
    );

    assert_count(&owning_side_factory, 1);
    assert_count(&inverse_side_factory, 1);
}

#[test]
fn indexed_one_to_many() {
    let _test = test();
    let parent_factory = factory(edge_case!("IndexedOneToMany\\ParentEntity"));
    let child_factory = factory(edge_case!("IndexedOneToMany\\Child"));

    let child = with(
        &child_factory,
        php_array!["language" => "en", "parent" => parent_factory.value()],
    );
    let parent = create(&parent_factory, php_array!["items" => many(&child, 1)]);

    assert_count(&parent_factory, 1);
    assert_count(&child_factory, 1);

    let items = get(&parent, "getItems");
    assert!(!ok(run_now(collection::get(&items, "en"))).is_null());
}

/// `assertSame($expected, $collection->toArray())`.
#[track_caller]
fn assert_array(expected: &PhpArray, collection: &Value) {
    let array = ok(run_now(collection::to_array(collection)));
    assert!(Value::Array(expected.clone()).identical(&Value::Array(array)));
}

#[test]
fn indexed_one_to_many_hydrated_from_many_to_one_side() {
    let _test = test();
    let parent_factory = factory(edge_case!("IndexedOneToMany\\ParentEntity"));
    let child_factory = factory(edge_case!("IndexedOneToMany\\Child"));

    let parent = create(&parent_factory, PhpArray::new());
    let child = create(
        &child_factory,
        php_array!["language" => "en", "parent" => Value::Object(parent.clone())],
    );

    assert_array(
        &php_array!["en" => Value::Object(child)],
        &get(&parent, "getItems"),
    );
}

#[test]
fn one_to_many_indexed_by_id_not_yet_initialized() {
    let _test = test();
    let parent_factory = factory(edge_case!("IndexedByUninitializedId\\ParentEntity"));
    let child_factory = factory(edge_case!("IndexedByUninitializedId\\Child"));

    let children = child_factory.with(Attributes::Array(
        php_array!["parent" => parent_factory.value()],
    ));
    let parent = create(
        &parent_factory,
        php_array!["items" => ok(children.many(2)).value()],
    );

    assert_count(&child_factory, 2);
    let items = ok(run_now(collection::to_array(&get(&parent, "getItems"))));
    assert_eq!(2, items.len());
}

#[test]
fn one_to_many_indexed_by_id_not_yet_initialized_hydrated_from_many_to_one_side() {
    let _test = test();
    let parent = create(
        &factory(edge_case!("IndexedByUninitializedId\\ParentEntity")),
        PhpArray::new(),
    );
    let child = create(
        &factory(edge_case!("IndexedByUninitializedId\\Child")),
        php_array!["parent" => Value::Object(parent.clone())],
    );

    let items = ok(run_now(collection::to_array(&get(&parent, "getItems"))));
    let child = Value::Object(child);
    assert!(items.values().any(|item| item.identical(&child)));
}

#[test]
fn inverse_collection_not_initialized_in_constructor() {
    let _test = test();

    let child = create(
        &factory(edge_case!("UninitializedOneToMany\\Child")),
        php_array![
            "parent" => factory(edge_case!("UninitializedOneToMany\\ParentEntity")).value(),
        ],
    );

    let parent = object(&prop(&child, "parent"));
    assert_array(
        &PhpArray::list(vec![Value::Object(child)]),
        &prop(&parent, "items"),
    );
}

/// The keys of `$product->getTranslations()`.
fn translation_keys(product: &Object) -> Vec<String> {
    ok(run_now(collection::to_array(&get(
        product,
        "getTranslations",
    ))))
    .iter()
    .map(|(key, _)| String::from_utf8_lossy(&key.bytes()).into_owned())
    .collect()
}

/// `reloadIndexedByJoinColumnProduct($product)`.
///
/// Ground truth: the keys Doctrine itself gives when loading the collection from the database.
fn reload_indexed_by_join_column_product(product: &Object) -> Object {
    let em = entity_manager();
    let om = em.as_object_manager();
    ok(om.clear());

    ok(om.find(product.class(), &prop(product, "id"))).expect("the product")
}

#[test]
fn one_to_many_indexed_by_join_column() {
    let _test = test();
    let language_factory = factory(edge_case!("IndexedByJoinColumn\\Language"));
    let ca = create(&language_factory, php_array!["id" => "ca"]);
    let en = create(&language_factory, php_array!["id" => "en"]);

    let translations = factory(edge_case!("IndexedByJoinColumn\\ProductTranslation")).sequence(
        Sequence::array(php_array![
            php_array!["language" => Value::Object(ca)],
            php_array!["language" => Value::Object(en)],
        ]),
    );
    let product = create(
        &factory(edge_case!("IndexedByJoinColumn\\Product")),
        php_array!["translations" => ok(translations).value()],
    );

    assert_eq!(["ca", "en"], *translation_keys(&product));
    assert_eq!(
        ["ca", "en"],
        *translation_keys(&reload_indexed_by_join_column_product(&product))
    );
}

#[test]
fn one_to_many_indexed_by_join_column_hydrated_from_many_to_one_side() {
    let _test = test();
    let language = create(
        &factory(edge_case!("IndexedByJoinColumn\\Language")),
        php_array!["id" => "ca"],
    );
    let product = create(
        &factory(edge_case!("IndexedByJoinColumn\\Product")),
        PhpArray::new(),
    );

    let translation = create(
        &factory(edge_case!("IndexedByJoinColumn\\ProductTranslation")),
        php_array![
            "product" => Value::Object(product.clone()),
            "language" => Value::Object(language),
        ],
    );

    assert_array(
        &php_array!["ca" => Value::Object(translation)],
        &get(&product, "getTranslations"),
    );
    assert_eq!(
        ["ca"],
        *translation_keys(&reload_indexed_by_join_column_product(&product))
    );
}

#[test]
fn inversed_one_to_one_can_be_used_after_other_relationship() {
    let _test = test();
    let inverse_side_factory = factory(edge_case!("InversedOneToOneWithManyToOne\\InverseSide"));
    let owning_side_factory = factory(edge_case!("InversedOneToOneWithManyToOne\\OwningSide"));
    let item_factory = factory(edge_case!("InversedOneToOneWithManyToOne\\Item"));

    let inverse_side = create(
        &inverse_side_factory,
        php_array![
            "mandatoryField" => "foo",
            "owningSide" => owning_side_factory.value(),
            "item" => item_factory.value(),
        ],
    );

    assert_count(&inverse_side_factory, 1);
    assert_count(&owning_side_factory, 1);
    assert_count(&item_factory, 1);

    let owning_side = object(&prop(&inverse_side, "owningSide"));
    assert_same(&inverse_side, &prop(&owning_side, "inverseSide"));
    assert!(!prop(&inverse_side, "item").is_null());
}

#[test]
fn inverse_one_to_one_with_custom_id() {
    let _test = test();
    let owning_side_factory = factory(edge_case!(
        "InversedOneToOneWithoutAutoGeneratedId\\OwningSide"
    ));
    let inverse_side_factory = factory(edge_case!(
        "InversedOneToOneWithoutAutoGeneratedId\\InverseSide"
    ));

    let inverse_side = create(
        &inverse_side_factory,
        php_array!["owningSide" => owning_side_factory.value()],
    );

    assert_count(&owning_side_factory, 1);
    assert_count(&inverse_side_factory, 1);

    let owning_side = object(&prop(&inverse_side, "owningSide"));
    assert_same(&inverse_side, &prop(&owning_side, "inverseSide"));
}

#[test]
fn after_instantiate_flushing_using_current_object_in_relationship_one_to_one() {
    let _test = test();
    let owning_side_factory = factory(edge_case!("OneToManyWithUnionType\\OwningSideEntity"));
    let has_one_to_many_with_union_type_factory = factory(edge_case!(
        "OneToManyWithUnionType\\HasOneToManyWithUnionType"
    ));

    let has_one_to_many = create(
        &has_one_to_many_with_union_type_factory,
        php_array!["collection" => many(&owning_side_factory, 2)],
    );

    assert_count(&owning_side_factory, 2);
    assert_count(&has_one_to_many_with_union_type_factory, 1);

    let collection = prop(&has_one_to_many, "collection");
    assert_collection_count(2, &collection);
    assert!(object(&collection).instance_of("Doctrine\\Common\\Collections\\Collection"));
}

#[test]
fn inverse_one_to_one_without_nullable_throws() {
    let _test = test();
    let owning_side_factory = factory(edge_case!("InversedOneToOneWithoutNullable\\OwningSide"));
    let inverse_side_factory = factory(edge_case!("InversedOneToOneWithoutNullable\\InverseSide"));

    assert_throws(
        inverse_side_factory.create(Attributes::Array(
            php_array!["owningSide" => owning_side_factory.value()],
        )),
        "InvalidArgumentException",
        "Cannot handle inverse OneToOne relationship: both \"Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\EdgeCases\\InversedOneToOneWithoutNullable\\InverseSide::$owningSide\" and \"Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\EdgeCases\\InversedOneToOneWithoutNullable\\OwningSide::$inverseSide\" are not nullable",
    );
}

#[test]
fn inverse_one_to_one_without_types_throws() {
    let _test = test();
    let owning_side_factory = factory(edge_case!("InversedOneToOneWithoutNullable\\OwningSide"));
    let inverse_side_factory = factory(edge_case!("InversedOneToOneWithoutNullable\\InverseSide"));

    assert_throws(
        inverse_side_factory.create(Attributes::Array(
            php_array!["owningSideNotTyped" => owning_side_factory.value()],
        )),
        "InvalidArgumentException",
        "Cannot handle inverse OneToOne relationship: cannot determine types of \"Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\EdgeCases\\InversedOneToOneWithoutNullable\\InverseSide::$owningSideNotTyped\" and \"Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\EdgeCases\\InversedOneToOneWithoutNullable\\OwningSide::$inverseSideNotTyped\"",
    );
}

#[test]
fn after_instantiate_flushing_using_current_object_in_relationship_inverse_one_to_one() {
    let _test = test();
    let owning_side_factory = factory(edge_case!(
        "InversedOneToOneWithNonNullableOwning\\OwningSide"
    ));
    let inverse_side_factory = factory(edge_case!(
        "InversedOneToOneWithNonNullableOwning\\InverseSide"
    ));

    let nested_factory = inverse_side_factory.clone();
    let owning_side = create(
        &owning_side_factory.after_instantiate(
            Arc::new(move |o, _, _| {
                nested_factory.create(Attributes::Array(
                    php_array!["owningSide" => Value::Object(o.clone())],
                ))?;
                Ok(())
            }),
            0,
        ),
        PhpArray::new(),
    );

    assert_count(&owning_side_factory, 1);
    assert_count(&inverse_side_factory, 1);

    let inverse_side = object(&prop(&owning_side, "inverseSide"));
    assert_same(&owning_side, &get(&inverse_side, "getOwningSide"));
}

#[test]
fn it_can_find_and_object_with_ulid_as_id() {
    let _test = test();

    let inverse_side = create(
        &factory(edge_case!("ManyToOneWithAutoGeneratedUlid\\InverseSide")),
        PhpArray::new(),
    );
    let owning_side_factory = factory(edge_case!("ManyToOneWithAutoGeneratedUlid\\OwningSide"));
    let criteria = php_array!["inverseSide" => Value::Object(inverse_side)];

    ok(ok(owning_side_factory.many(2)).create(Attributes::Array(criteria.clone())));
    ok(Factory::random(owning_side_factory.definition(), &criteria));
}

/// `EntityWithLifecycleCallback`.
const ENTITY_WITH_LIFECYCLE_CALLBACK: &str = edge_case!("EntityWithLifecycleCallback");

#[test]
fn it_works_with_doctrine_lifecycle_callbacks() {
    let _test = test();

    let entity = create(
        &factory(ENTITY_WITH_LIFECYCLE_CALLBACK),
        php_array!["prop2" => "foo"],
    );
    assert_eq!(s("pre-persist"), prop(&entity, "prop1"));

    let entity = ok(refresh(&entity));
    assert_eq!(s("pre-persist"), prop(&entity, "prop1"));
}

#[test]
fn after_persist_hook_occur_before_pre_persist_lifecycle_callback() {
    let _test = test();

    let created = create(
        &factory(ENTITY_WITH_LIFECYCLE_CALLBACK).after_instantiate(
            Arc::new(|e, _, _| {
                // if not set, the prePersist lifecycle callback will throw
                entity(e).set("prop2", s("foo"));
                Ok(())
            }),
            0,
        ),
        PhpArray::new(),
    );

    assert_eq!(s("foo"), prop(&created, "prop2"));
}

#[test]
fn it_can_declare_after_instantiate_properties_that_occur_after_pre_persist() {
    let _test = test();

    let created = create(
        &factory(ENTITY_WITH_LIFECYCLE_CALLBACK).after_instantiate(
            Arc::new(|e, _, _| {
                let prop1 = format!("{} - after instantiate", text(&prop(e, "prop1")));
                entity(e).set("prop1", s(&prop1));
                Ok(())
            }),
            PRIORITY_SCHEDULE_FOR_INSERT - 1, // after prePersist
        ),
        php_array!["prop2" => "foo"],
    );

    assert_eq!(
        s("pre-persist - after instantiate"),
        prop(&created, "prop1")
    );
}

#[test]
fn inherited_one_to_one_private_property_are_correctly_found() {
    const CHILD: &str = edge_case!("InheritedPrivatePropertyOneToOne\\Child");
    const OTHER: &str = edge_case!("InheritedPrivatePropertyOneToOne\\Other");
    let _test = test();
    let child_entity_factory = factory(CHILD);
    let other_entity_factory = factory(OTHER);

    let entity = create(
        &child_entity_factory,
        php_array!["owning" => other_entity_factory.value()],
    );
    assert!(entity.instance_of(CHILD));

    let entity = create(
        &other_entity_factory,
        php_array!["owning" => child_entity_factory.value()],
    );
    assert!(entity.instance_of(OTHER));
}

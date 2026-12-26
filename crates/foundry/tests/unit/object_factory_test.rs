//! Upstream: zenstruck/foundry tests/Unit/ObjectFactoryTest.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::{Object, PhpArray, Value, php_array};
use php2rs_doctrine_orm::object::construct;
use php2rs_zenstruck_foundry::factory::{Attributes, Factory};
use php2rs_zenstruck_foundry::factory_collection::{Generator, Iterable, Sequence};
use php2rs_zenstruck_foundry::functions::{factory, get, object as create_object, set};
use php2rs_zenstruck_foundry::lazy_value::force;
use php2rs_zenstruck_foundry::object::instantiator::{
    Callable, Instantiator, InstantiatorCallable, Parameter, static_method,
};
use rstest::rstest;
use symfony_deprecation_contracts::collect;

use crate::fixture::classes::OBJECT1;
use crate::fixture::factories::{Object1Factory, Object2Factory, SimpleObjectFactory};
use crate::fixture::{
    assert_throws, attributes, call, create_one, factories, new, new_with, object, objects, prop,
    s, text,
};

fn prop1(object: &Object) -> String {
    text(&call(object, "getProp1", &[]))
}

fn prop2(object: &Object) -> String {
    text(&call(object, "getProp2", &[]))
}

fn prop3(object: &Object) -> Value {
    call(object, "getProp3", &[])
}

/// The three props overridden.
fn overrides() -> Attributes {
    attributes(php_array![
        "prop1" => "override1",
        "prop2" => "override2",
        "prop3" => "override3",
    ])
}

/// The three props overridden, with an extra attribute.
fn overrides_with_extra() -> Attributes {
    attributes(php_array![
        "prop1" => "override1",
        "prop2" => "override2",
        "prop3" => "override3",
        "extra" => "value",
    ])
}

fn create(factory: &Factory, attributes: Attributes) -> Object {
    factory.create_object(attributes).unwrap()
}

#[test]
fn defaults() {
    let _foundry = factories();

    let object = create_one::<Object1Factory>(Attributes::default());

    assert_eq!("value1-constructor", prop1(&object));
    assert_eq!("default-constructor", prop2(&object));
    assert_eq!(Value::Null, prop3(&object));
}

#[test]
fn named_constructor_defaults() {
    let _foundry = factories();

    let object = create(
        &new::<Object1Factory>().instantiate_with(Instantiator::named_constructor("factory")),
        Attributes::default(),
    );

    assert_eq!("value1-named-constructor", prop1(&object));
    assert_eq!("default-named-constructor", prop2(&object));
    assert_eq!(Value::Null, prop3(&object));
}

#[test]
fn default_instantiator_and_hydrator() {
    let _foundry = factories();

    let object = create_one::<Object1Factory>(overrides());

    assert_eq!("override1-constructor", prop1(&object));
    assert_eq!("override2-constructor", prop2(&object));
    assert_eq!(Value::from("override3-setter"), prop3(&object));
}

#[test]
fn without_constructor_instantiator() {
    let _foundry = factories();

    let object = create(
        &new::<Object1Factory>().instantiate_with(Instantiator::without_constructor()),
        overrides(),
    );

    assert_eq!("override1-setter", prop1(&object));
    assert_eq!("override2-setter", prop2(&object));
    assert_eq!(Value::from("override3-setter"), prop3(&object));
}

#[test]
fn with_closure_factory_constructor() {
    let _foundry = factories();

    let object = create(
        &new::<Object1Factory>().instantiate_with(Instantiator::use_callable(Callable::closure(
            vec![Parameter::required("prop1")],
            |arguments| construct(OBJECT1, &arguments[..1]).map(Value::Object),
        ))),
        overrides(),
    );

    assert_eq!("override1-constructor", prop1(&object));
    assert_eq!("override2-setter", prop2(&object));
    assert_eq!(Value::from("override3-setter"), prop3(&object));
}

#[test]
fn with_method_factory_constructor() {
    let _foundry = factories();

    let object = create(
        &new::<Object1Factory>().instantiate_with(Instantiator::use_callable(
            static_method(OBJECT1, "factory").unwrap(),
        )),
        overrides(),
    );

    assert_eq!("override1-named-constructor", prop1(&object));
    assert_eq!("override2-named-constructor", prop2(&object));
    assert_eq!(Value::from("override3-setter"), prop3(&object));
}

#[test]
fn with_named_constructor_instantiator() {
    let _foundry = factories();

    let object = create(
        &new::<Object1Factory>().instantiate_with(Instantiator::named_constructor("factory")),
        overrides(),
    );

    assert_eq!("override1-named-constructor", prop1(&object));
    assert_eq!("override2-named-constructor", prop2(&object));
    assert_eq!(Value::from("override3-setter"), prop3(&object));
}

#[test]
fn with_extra_and_force_mode_without_constructor() {
    let _foundry = factories();

    let object = create(
        &new::<Object1Factory>().instantiate_with(
            Instantiator::without_constructor()
                .allow_extra(&[])
                .always_force(&[]),
        ),
        overrides_with_extra(),
    );

    assert_eq!("override1", prop1(&object));
    assert_eq!("override2", prop2(&object));
    assert_eq!(Value::from("override3"), prop3(&object));
}

#[test]
fn can_use_force_helper_to_force_a_single_property() {
    let _foundry = factories();

    let object = create(
        &new::<Object1Factory>().instantiate_with(Instantiator::without_constructor()),
        attributes(php_array!["prop1" => force(s("override1"))]),
    );

    assert_eq!("override1", prop1(&object));
}

#[test]
fn force_helper_used_in_constructor_does_not_throw() {
    let _foundry = factories();

    let object = create(
        &new::<Object1Factory>(),
        attributes(php_array!["prop1" => force(s("override1"))]),
    );

    assert_eq!("override1-constructor", prop1(&object));
}

#[test]
fn force_helper_used_in_named_constructor_does_not_throw() {
    let _foundry = factories();

    let object = create(
        &new::<Object1Factory>().instantiate_with(Instantiator::named_constructor("factory")),
        attributes(php_array!["prop1" => force(s("override1"))]),
    );

    assert_eq!("override1-named-constructor", prop1(&object));
}

#[test]
fn with_configured_hydrator() {
    let _foundry = factories();

    let object = create(
        &new::<Object1Factory>().instantiate_with(
            Instantiator::without_constructor()
                .allow_extra(&["extra"])
                .always_force(&["prop2"]),
        ),
        overrides_with_extra(),
    );

    assert_eq!("override1-setter", prop1(&object));
    assert_eq!("override2", prop2(&object));
    assert_eq!(Value::from("override3-setter"), prop3(&object));
}

#[test]
fn with_hydration_disabled() {
    let _foundry = factories();

    let object = create(
        &new::<Object1Factory>()
            .instantiate_with(Instantiator::with_constructor().disable_hydration()),
        overrides_with_extra(),
    );

    assert_eq!("override1-constructor", prop1(&object));
    assert_eq!("override2-constructor", prop2(&object));
    assert_eq!(Value::Null, prop3(&object));
}

#[test]
fn with_custom_instantiator_callable() {
    let _foundry = factories();

    let object = create(
        &new::<Object1Factory>().instantiate_with(InstantiatorCallable::callable(|_, _| {
            construct(OBJECT1, &[s("custom")])
        })),
        overrides_with_extra(),
    );

    assert_eq!("custom-constructor", prop1(&object));
    assert_eq!("default-constructor", prop2(&object));
    assert_eq!(Value::Null, prop3(&object));
}

#[test]
fn before_instantiate_hook() {
    let _foundry = factories();

    let object = create(
        &new::<Object1Factory>().before_instantiate(
            Arc::new(|parameters: PhpArray, class: &str, _: &Factory| {
                assert_eq!(php_array!["prop1" => "value1"], parameters);
                assert_eq!(OBJECT1, class);

                Ok(php_array![
                    "prop1" => "custom1",
                    "prop2" => "custom2",
                    "prop3" => "custom3",
                ])
            }),
            0,
        ),
        Attributes::default(),
    );

    assert_eq!("custom1-constructor", prop1(&object));
    assert_eq!("custom2-constructor", prop2(&object));
    assert_eq!(Value::from("custom3-setter"), prop3(&object));
}

#[test]
fn after_instantiate_hook() {
    let _foundry = factories();

    let object = create(
        &new::<Object1Factory>().after_instantiate(
            Arc::new(|object: &Object, parameters: &PhpArray, _: &Factory| {
                assert_eq!(&php_array!["prop1" => "value1"], parameters);
                call(object, "setProp3", &[s("custom3")]);
                Ok(())
            }),
            0,
        ),
        Attributes::default(),
    );

    assert_eq!("value1-constructor", prop1(&object));
    assert_eq!("default-constructor", prop2(&object));
    assert_eq!(Value::from("custom3-setter"), prop3(&object));
}

#[test]
fn create_anonymous_factory() {
    let _foundry = factories();

    let object = create(
        &factory(OBJECT1, attributes(php_array!["prop1" => "value1"])).unwrap(),
        attributes(php_array!["prop2" => "value2"]),
    );

    assert_eq!("value1-constructor", prop1(&object));
    assert_eq!("value2-constructor", prop2(&object));
    assert_eq!(Value::Null, prop3(&object));

    let object = create(
        &factory(OBJECT1, attributes(php_array!["prop1" => "value1"])).unwrap(),
        attributes(php_array!["prop2" => "value2"]),
    );

    assert_eq!("value1-constructor", prop1(&object));
    assert_eq!("value2-constructor", prop2(&object));
    assert_eq!(Value::Null, prop3(&object));

    let object = create_object(
        OBJECT1,
        attributes(php_array!["prop1" => "value1", "prop2" => "value2"]),
    )
    .unwrap();

    assert_eq!("value1-constructor", prop1(&object));
    assert_eq!("value2-constructor", prop2(&object));
    assert_eq!(Value::Null, prop3(&object));
}

#[test]
fn object_factories_are_converted() {
    let _foundry = factories();

    let object = create_one::<Object2Factory>(Attributes::default());

    assert_eq!(
        "value1-constructor",
        prop1(&self::object(&prop(&object, "object")))
    );
}

#[test]
fn can_create_many() {
    let _foundry = factories();

    let created = objects(
        &Factory::create_many(
            Arc::new(Object1Factory::default()),
            3,
            Attributes::callable(|i| Ok(php_array!["prop1" => format!("value{i}")])),
        )
        .unwrap(),
    );

    assert_eq!(3, created.len());
    assert_eq!("value1-constructor", prop1(&created[0]));
    assert_eq!("value2-constructor", prop1(&created[1]));
    assert_eq!("value3-constructor", prop1(&created[2]));

    let created = objects(
        &new_with::<Object1Factory>(Attributes::callable(|i| {
            Ok(php_array!["prop1" => format!("value{i}")])
        }))
        .many(3)
        .unwrap()
        .create(Attributes::default())
        .unwrap(),
    );

    assert_eq!(3, created.len());
    assert_eq!("value1-constructor", prop1(&created[0]));
    assert_eq!("value2-constructor", prop1(&created[1]));
    assert_eq!("value3-constructor", prop1(&created[2]));
}

#[test]
fn set_and_get_functions() {
    let _foundry = factories();

    let object = construct(OBJECT1, &[s("value")]).unwrap();

    assert_eq!(s("value-constructor"), get(&object, "prop1").unwrap());

    set(&object, "prop1", &s("new-value")).unwrap();

    assert_eq!(s("new-value"), get(&object, "prop1").unwrap());
}

/// `['prop1' => "foo{$i}", 'prop2' => "bar{$i}"]`.
fn foo_bar(i: i64) -> Value {
    Value::Array(php_array!["prop1" => format!("foo{i}"), "prop2" => format!("bar{i}")])
}

/// `sequenceDataProvider()`: 'sequence as array'.
fn sequence_as_array() -> Sequence {
    Sequence::array(php_array![foo_bar(1), foo_bar(2)])
}

/// 'sequence as callable which returns array'.
fn sequence_as_callable_which_returns_array() -> Sequence {
    Sequence::callable(|| Ok(Iterable::Array(PhpArray::list((1..=2).map(foo_bar)))))
}

/// 'sequence as iterable which returns generator'.
fn sequence_as_iterable_which_returns_generator() -> Sequence {
    Sequence::callable(|| {
        Ok(Iterable::Generator(Generator::new(
            (1..=2).map(|i| Ok(foo_bar(i))),
        )))
    })
}

/// `[new Object1('foo1', 'bar1'), new Object1('foo2', 'bar2')]`.
fn foo_bar_objects() -> Value {
    Value::Array(php_array![
        Value::Object(construct(OBJECT1, &[s("foo1"), s("bar1")]).unwrap()),
        Value::Object(construct(OBJECT1, &[s("foo2"), s("bar2")]).unwrap()),
    ])
}

#[rstest]
#[case::sequence_as_array(sequence_as_array())]
#[case::sequence_as_callable_which_returns_array(sequence_as_callable_which_returns_array())]
#[case::sequence_as_iterable_which_returns_generator(sequence_as_iterable_which_returns_generator())]
fn can_create_sequence(#[case] sequence: Sequence) {
    let _foundry = factories();

    assert!(loose_equals(
        &foo_bar_objects(),
        &Value::Array(PhpArray::list(
            Factory::create_sequence(Arc::new(Object1Factory::default()), sequence).unwrap()
        )),
    ));
}

#[test]
fn can_use_sequence_with_associative_array() {
    let _foundry = factories();

    assert!(loose_equals(
        &foo_bar_objects(),
        &Value::Array(PhpArray::list(
            Factory::create_sequence(
                Arc::new(Object1Factory::default()),
                Sequence::array(php_array![
                    "object 1" => foo_bar(1),
                    "object 2" => foo_bar(2),
                ]),
            )
            .unwrap()
        )),
    ));
}

#[test]
fn distribute() {
    let _foundry = factories();

    let created = objects(
        &new::<SimpleObjectFactory>()
            .distribute("prop1", &[s("foo"), s("bar")])
            .unwrap()
            .create(Attributes::default())
            .unwrap(),
    );

    assert_eq!(2, created.len());
    assert_eq!(s("foo"), prop(&created[0], "prop1"));
    assert_eq!(s("bar"), prop(&created[1], "prop1"));
}

#[test]
fn distribute_on_factory_collection() {
    let _foundry = factories();

    let created = objects(
        &new::<SimpleObjectFactory>()
            .many(2)
            .unwrap()
            .distribute("prop1", &[s("foo"), s("bar")])
            .unwrap()
            .create(Attributes::default())
            .unwrap(),
    );

    assert_eq!(2, created.len());
    assert_eq!(s("foo"), prop(&created[0], "prop1"));
    assert_eq!(s("bar"), prop(&created[1], "prop1"));
}

#[test]
fn providing_invalid_values_number_to_distribute_throws() {
    let _foundry = factories();

    assert_throws(
        new::<SimpleObjectFactory>()
            .many(2)
            .unwrap()
            .distribute("prop1", &[s("foo")]),
        "InvalidArgumentException",
        "",
    );
}

#[test]
#[ignore = "markTestIncomplete()"]
fn as_data_provider() {}

/// `array_column($objects, 'prop1')`.
fn column(values: &Value) -> Vec<Value> {
    values
        .as_array()
        .expect("an array")
        .values()
        .map(|value| prop(&object(value), "prop1"))
        .collect()
}

#[test]
fn create_helpers_called_on_an_instance_keep_the_state() {
    let _foundry = factories();

    let ((), _deprecations) = collect(|| {
        let factory =
            new::<SimpleObjectFactory>().with(attributes(php_array!["prop1" => "from-state"]));

        assert_eq!(
            s("from-state"),
            prop(&object(&factory.call("createOne", &[]).unwrap()), "prop1")
        );
        assert_eq!(
            vec![s("from-state"), s("from-state")],
            column(&factory.call("createMany", &[Value::Int(2)]).unwrap())
        );
        assert_eq!(
            vec![s("from-state"), s("from-state")],
            column(
                &factory
                    .call("createRange", &[Value::Int(2), Value::Int(2)])
                    .unwrap()
            )
        );
        assert_eq!(
            vec![s("from-state")],
            column(
                &factory
                    .call(
                        "createSequence",
                        &[Value::Array(php_array![PhpArray::new()])]
                    )
                    .unwrap()
            )
        );
    });
}

#[test]
fn create_helpers_called_on_an_instance_are_deprecated() {
    let _foundry = factories();

    let (_, deprecations) =
        collect(|| new::<SimpleObjectFactory>().call("createMany", &[Value::Int(1)]));

    assert!(deprecations.iter().any(|deprecation| {
        String::from_utf8_lossy(&deprecation.message).contains(
            "Calling \"createMany()\" on a factory instance is deprecated and will throw in Foundry 3. Use \"many()->create()\" instead.",
        )
    }));
}

#[test]
fn create_helpers_still_ignore_nothing_when_called_statically() {
    let _foundry = factories();

    assert_eq!(
        2,
        Factory::create_many(
            Arc::new(SimpleObjectFactory),
            2,
            attributes(php_array!["prop1" => "static"]),
        )
        .unwrap()
        .len()
    );
    assert_eq!(
        s("static"),
        prop(
            &create_one::<SimpleObjectFactory>(attributes(php_array!["prop1" => "static"])),
            "prop1"
        )
    );
}

#[test]
fn calling_an_undefined_method_statically_throws() {
    let _foundry = factories();

    assert_throws(
        Factory::call_static(Arc::new(SimpleObjectFactory), "doesNotExist", &[]),
        "BadMethodCallException",
        "Call to undefined method Zenstruck\\Foundry\\Tests\\Fixture\\Factories\\SimpleObjectFactory::doesNotExist().",
    );
}

#[test]
fn calling_an_undefined_method_on_an_instance_throws() {
    let _foundry = factories();

    assert_throws(
        new::<SimpleObjectFactory>().call("doesNotExist", &[]),
        "BadMethodCallException",
        "Call to undefined method Zenstruck\\Foundry\\Tests\\Fixture\\Factories\\SimpleObjectFactory::doesNotExist().",
    );
}

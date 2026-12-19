//! Upstream: zenstruck/foundry tests/Unit/Object/HydratorTest.php

use std::sync::Once;

use foundry::lazy_value::force;
use foundry::object::hydrator::{Hydrator, force_set, hydrate_from_snapshot};
use php_value::{Key, Object, PhpArray, Value, php_array};
use php2rust_doctrine_orm::collection_object::{ArrayCollectionObject, to_array};
use php2rust_doctrine_orm::object::{construct, method, register_method};
use php2rust_doctrine_orm::run_now::run_now;
use php2rust_doctrine_persistence::php_reflection::{
    ClassInfo, PropertyInfo, ReflectionProperty, class_info, register_class,
};

use crate::fixture::classes::{OBJECT1, SNAPSHOT_CHILD};
use crate::fixture::{call, entity, prop, register, s};

/// `Doctrine\Common\Collections\Collection`.
const COLLECTION: &str = "Doctrine\\Common\\Collections\\Collection";

/// `Doctrine\Common\Collections\ArrayCollection`.
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

/// The anonymous class of the test at `line`.
fn anonymous(line: u32) -> String {
    format!("class@anonymous\0tests/Unit/Object/HydratorTest.php:{line}$0")
}

/// `new class { ... }`: the class is declared the first time.
fn new_anonymous(line: u32, declare: impl FnOnce(&str)) -> Object {
    static ONCE: Once = Once::new();
    ONCE.call_once(register);
    let name = anonymous(line);
    if class_info(&name).is_none() {
        declare(&name);
    }
    construct(&name, &[]).unwrap()
}

/// `getFoo()` / `setFoo()`, as the anonymous classes declare them.
fn foo_accessors(class: &str) {
    register_method(class, "getFoo", method(|this, _| Ok(prop(this, "foo"))));
    register_method(
        class,
        "setFoo",
        method(|this, call| {
            entity(this).set("foo", call.argument(0));
            Ok(Value::Null)
        }),
    );
}

/// The property `$name` that `$class` or its nearest parent declares.
fn declared_property(class: &str, name: &str) -> Option<ReflectionProperty> {
    ReflectionProperty::new(class, name).ok().or_else(|| {
        let info = class_info(class)?;
        declared_property(info.parent()?, name)
    })
}

/// `(array) $object`: the properties, private ones as
/// `"\0Class\0name"` and protected ones as `"\0*\0name"`. The port's
/// objects name a shadowed private property so already.
fn array_cast(object: &Object) -> PhpArray {
    let mut array = PhpArray::new();
    for (key, value) in object.properties().iter() {
        let name = String::from_utf8_lossy(&key.bytes()).into_owned();
        let key = match declared_property(object.class(), &name) {
            Some(property) if property.is_private() => {
                format!("\0{}\0{name}", property.class())
            }
            Some(property) if property.is_protected() => format!("\0*\0{name}"),
            _ => name,
        };
        array.insert(Key::from(key), value.clone());
    }
    array
}

fn object1(prop1: &str) -> Value {
    Value::Object(construct(OBJECT1, &[s(prop1)]).unwrap())
}

#[test]
fn can_hydrate_scalar() {
    let value = s("Hello world");
    let object = new_anonymous(31, |class| {
        register_class(
            ClassInfo::anonymous(class)
                .property(PropertyInfo::typed("foo", "string", false).default_value(s(""))),
        );
    });

    force_set(&object, "foo", &value).unwrap();

    assert_eq!(value, prop(&object, "foo"));
}

#[test]
fn can_hydrate_scalar_array() {
    let value = Value::Array(php_array!["foo", "bar"]);
    let object = new_anonymous(45, |class| {
        register_class(ClassInfo::anonymous(class).property(
            PropertyInfo::typed("foo", "array", false).default_value(Value::Array(PhpArray::new())),
        ));
    });

    force_set(&object, "foo", &value).unwrap();

    assert_eq!(value, prop(&object, "foo"));
}

#[test]
fn can_hydrate_object() {
    let object = new_anonymous(59, |class| {
        register_class(
            ClassInfo::anonymous(class).property(PropertyInfo::typed("foo", OBJECT1, false)),
        );
        register_method(
            class,
            "__construct",
            method(|this, _| {
                entity(this).set("foo", object1("nope"));
                Ok(Value::Null)
            }),
        );
    });

    let value = object1("foo");

    force_set(&object, "foo", &value).unwrap();

    assert_eq!(value, prop(&object, "foo"));
}

#[test]
fn can_hydrate_object_array() {
    let object = new_anonymous(78, |class| {
        register_class(
            ClassInfo::anonymous(class).property(
                PropertyInfo::typed("foo", "array", false)
                    .default_value(Value::Array(PhpArray::new()))
                    .doc_comment("/** @var Object1[] */"),
            ),
        );
    });

    let value = Value::Array(php_array![object1("foo"), object1("bar")]);

    force_set(&object, "foo", &value).unwrap();

    assert_eq!(value, prop(&object, "foo"));
}

/// An anonymous class with a `Collection` property of the given type,
/// initialized to `new ArrayCollection()`.
fn collection_holder(line: u32, ty: &'static str) -> Object {
    new_anonymous(line, |class| {
        register_class(ClassInfo::anonymous(class).property(PropertyInfo::typed("foo", ty, false)));
        register_method(
            class,
            "__construct",
            method(|this, _| {
                entity(this).set("foo", ArrayCollectionObject::value(PhpArray::new()));
                Ok(Value::Null)
            }),
        );
    })
}

/// The assertions of the collection tests.
fn assert_collection(object: &Object, value: &Value) {
    let collection = prop(object, "foo");
    assert!(
        collection
            .as_object()
            .is_some_and(|collection| collection.instance_of(ARRAY_COLLECTION))
    );
    assert_eq!(
        value,
        &Value::Array(run_now(to_array(&collection)).unwrap())
    );
}

#[test]
fn can_hydrate_doctrine_collection() {
    let object = collection_holder(95, COLLECTION);
    let value = Value::Array(php_array![object1("foo"), object1("bar")]);

    force_set(&object, "foo", &value).unwrap();

    assert_collection(&object, &value);
}

#[test]
fn can_hydrate_doctrine_collection_union() {
    let object = collection_holder(
        116,
        "Doctrine\\Common\\Collections\\Collection|Doctrine\\Common\\Collections\\Selectable",
    );
    let value = Value::Array(php_array![object1("foo"), object1("bar")]);

    force_set(&object, "foo", &value).unwrap();

    assert_collection(&object, &value);
}

#[test]
fn can_hydrate_doctrine_collection_intersection() {
    let object = collection_holder(
        137,
        "Doctrine\\Common\\Collections\\Collection&Doctrine\\Common\\Collections\\Selectable",
    );
    let value = Value::Array(php_array![object1("foo"), object1("bar")]);

    force_set(&object, "foo", &value).unwrap();

    assert_collection(&object, &value);
}

/// `new class { private string $foo = ''; public function getFoo() ... }`.
fn private_foo(line: u32, default: &str, protected: bool) -> Object {
    let default = s(default);
    new_anonymous(line, move |class| {
        let property = PropertyInfo::typed("foo", "string", false).default_value(default);
        let property = if protected {
            property.protected()
        } else {
            property.private()
        };
        register_class(ClassInfo::anonymous(class).property(property));
        foo_accessors(class);
    })
}

#[test]
fn can_hydrate_with_force_value() {
    let object = private_foo(156, "", false);

    Hydrator::default()
        .invoke(&object, &php_array!["foo" => force(s("foo"))])
        .unwrap();

    assert_eq!(s("foo"), call(&object, "getFoo", &[]));
}

#[test]
fn can_force_set_with_force_value() {
    let object = private_foo(172, "", false);

    force_set(&object, "foo", &force(s("foo"))).unwrap();

    assert_eq!(s("foo"), call(&object, "getFoo", &[]));
}

#[test]
fn can_hydrate_from_snapshot_with_public_property_only() {
    let object = new_anonymous(188, |class| {
        register_class(
            ClassInfo::anonymous(class)
                .property(PropertyInfo::typed("foo", "string", false).default_value(s("original"))),
        );
    });

    let snapshot = array_cast(&object);
    entity(&object).set("foo", s("overwritten"));

    hydrate_from_snapshot(&object, &snapshot).unwrap();

    assert_eq!(s("original"), prop(&object, "foo"));
}

#[test]
fn can_hydrate_from_snapshot_with_own_private_property() {
    let object = private_foo(204, "original", false);

    let snapshot = array_cast(&object);
    call(&object, "setFoo", &[s("overwritten")]);

    hydrate_from_snapshot(&object, &snapshot).unwrap();

    assert_eq!(s("original"), call(&object, "getFoo", &[]));
}

#[test]
fn can_hydrate_from_snapshot_with_own_protected_property() {
    let object = private_foo(229, "original", true);

    let snapshot = array_cast(&object);
    call(&object, "setFoo", &[s("overwritten")]);

    hydrate_from_snapshot(&object, &snapshot).unwrap();

    assert_eq!(s("original"), call(&object, "getFoo", &[]));
}

#[test]
fn can_hydrate_from_snapshot_with_inherited_properties() {
    register();
    let object = construct(SNAPSHOT_CHILD, &[]).unwrap();

    let snapshot = array_cast(&object);

    force_set(&object, "childPublic", &s("overwritten")).unwrap();

    hydrate_from_snapshot(&object, &snapshot).unwrap();

    assert_eq!(s("child-public"), prop(&object, "childPublic"));
    assert_eq!(s("child-private"), call(&object, "childPrivate", &[]));
    assert_eq!(s("parent-private"), call(&object, "parentPrivate", &[]));
    assert_eq!(s("parent-protected"), call(&object, "parentProtected", &[]));
    // a private property shadowed by a child keeps one value per declaring scope
    assert_eq!(s("child-shadowed"), call(&object, "childShadowed", &[]));
    assert_eq!(s("parent-shadowed"), call(&object, "parentShadowed", &[]));
}

//! The classes of the fixtures, declared as PHP declares them: their
//! properties in persistence's class registry, the parameters of their
//! constructors and static methods in the instantiator's registry, and
//! the bodies of their methods in the ORM's.
//!
//! Upstream: zenstruck/foundry tests/Fixture/Object1.php tests/Fixture/Object2.php tests/Fixture/SimpleObject.php tests/Fixture/Model/Base.php tests/Fixture/Model/GenericModel.php tests/Fixture/Entity/GenericEntity.php tests/Fixture/Entity/Contact.php tests/Fixture/Entity/Address.php tests/Fixture/Entity/Category.php tests/Fixture/Entity/EntityForDoctrineEvents.php tests/Fixture/Entity/EdgeCases/RelationshipOnInterface/Entity.php tests/Fixture/Entity/EdgeCases/RelationshipOnInterface/EntityInterface.php tests/Fixture/Entity/EdgeCases/RelationshipOnInterface/OtherEntity.php tests/Fixture/ExtendedGenerator.php

use std::sync::Arc;

use foundry::object::instantiator::{Parameter, register_constructor, register_static_method};
use php_value::{Object, PhpArray, Thrown, Value};
use php2rust_doctrine_orm::collection_object::{self as collection, ArrayCollectionObject};
use php2rust_doctrine_orm::object::{
    Call, EntityObject, construct, invoke, method, register_method,
};
use php2rust_doctrine_orm::run_now::run_now;
use php2rust_doctrine_persistence::php_reflection::{
    ClassInfo, MethodInfo, PropertyInfo, register_class,
};

use super::{entity, prop, s, text};

/// `Zenstruck\Foundry\Tests\Fixture\Object1`.
pub const OBJECT1: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Object1";
/// `Zenstruck\Foundry\Tests\Fixture\Object2`.
pub const OBJECT2: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Object2";
/// `Zenstruck\Foundry\Tests\Fixture\SimpleObject`.
pub const SIMPLE_OBJECT: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\SimpleObject";
/// `Zenstruck\Foundry\Tests\Fixture\Model\Base`.
pub const BASE: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Model\\Base";
/// `Zenstruck\Foundry\Tests\Fixture\Model\GenericModel`.
pub const GENERIC_MODEL: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Model\\GenericModel";
/// `Zenstruck\Foundry\Tests\Fixture\Entity\GenericEntity`.
pub const GENERIC_ENTITY: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\GenericEntity";
/// `Zenstruck\Foundry\Tests\Fixture\Entity\Contact`.
pub const CONTACT: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\Contact";
/// `Zenstruck\Foundry\Tests\Fixture\Entity\Address`.
pub const ADDRESS: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\Address";
/// `Zenstruck\Foundry\Tests\Fixture\Entity\Category`.
pub const CATEGORY: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\Category";
/// `Zenstruck\Foundry\Tests\Fixture\Entity\EntityForDoctrineEvents`.
pub const ENTITY_FOR_DOCTRINE_EVENTS: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\EntityForDoctrineEvents";
/// `...\RelationshipOnInterface\Entity`.
pub const INTERFACE_ENTITY: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\EdgeCases\\RelationshipOnInterface\\Entity";
/// `...\RelationshipOnInterface\EntityInterface`.
pub const ENTITY_INTERFACE: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\EdgeCases\\RelationshipOnInterface\\EntityInterface";
/// `...\RelationshipOnInterface\OtherEntity`.
pub const OTHER_ENTITY: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\EdgeCases\\RelationshipOnInterface\\OtherEntity";
/// `Zenstruck\Foundry\Tests\Fixture\ExtendedGenerator`.
pub const EXTENDED_GENERATOR: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\ExtendedGenerator";

/// `Doctrine\Common\Collections\Collection`.
const COLLECTION: &str = "Doctrine\\Common\\Collections\\Collection";

/// Declares every fixture class.
pub fn register() {
    register_object1();
    register_object2();
    register_simple_object();
    register_models();
    register_contact();
    register_address();
    register_category();
    register_relationship_on_interface();
    register_entity_for_doctrine_events();
}

/// `class $name`: its instances are entity objects, also when created
/// without the constructor.
fn entity_class(name: &'static str) -> ClassInfo {
    ClassInfo::class(name).new_instance(Arc::new(move || {
        EntityObject::object(name)
            .ok_or_else(|| Thrown::new("Error", format!("Class \"{name}\" not found"), 0))
    }))
}

/// `$this->$name = $value`.
fn set(this: &Object, name: &str, value: Value) {
    entity(this).set(name, value);
}

/// A getter: `return $this->$property;`.
fn getter(class: &str, name: &str, property: &'static str) {
    register_method(class, name, method(move |this, _| Ok(prop(this, property))));
}

/// A setter: `$this->$property = $value;` (`void`), returning `$this`
/// when `fluent`.
fn setter(class: &str, name: &str, property: &'static str, fluent: bool) {
    register_method(
        class,
        name,
        method(move |this, call| {
            set(this, property, call.argument(0));
            Ok(if fluent {
                Value::Object(this.clone())
            } else {
                Value::Null
            })
        }),
    );
}

/// A constructor: its parameters, and its body.
fn constructor(
    class: &str,
    parameters: Vec<Parameter>,
    body: impl Fn(&Object, &[Value]) -> Result<(), Thrown> + Send + Sync + 'static,
) {
    register_constructor(class, parameters);
    register_method(
        class,
        "__construct",
        method(move |this, call| {
            // the defaults of the optional parameters PHP fills in
            body(this, call.arguments)?;
            Ok(Value::Null)
        }),
    );
}

/// The argument at `index`, or the parameter's default.
fn argument(arguments: &[Value], index: usize, default: &str) -> Value {
    arguments.get(index).cloned().unwrap_or_else(|| s(default))
}

fn register_object1() {
    register_class(
        entity_class(OBJECT1)
            .property(PropertyInfo::typed("prop1", "string", false).private())
            .property(PropertyInfo::typed("prop2", "string", false).private())
            .property(
                PropertyInfo::typed("prop3", "string", true)
                    .private()
                    .default_value(Value::Null),
            )
            .method(MethodInfo::new("__construct").required_parameters(1))
            .method(
                MethodInfo::new("factory")
                    .static_method()
                    .required_parameters(1),
            ),
    );
    constructor(
        OBJECT1,
        vec![
            Parameter::required("prop1"),
            Parameter::optional("prop2", s("default")),
        ],
        |this, arguments| {
            set(
                this,
                "prop1",
                s(&format!(
                    "{}-constructor",
                    text(&argument(arguments, 0, ""))
                )),
            );
            set(
                this,
                "prop2",
                s(&format!(
                    "{}-constructor",
                    text(&argument(arguments, 1, "default"))
                )),
            );
            Ok(())
        },
    );
    register_static_method(
        OBJECT1,
        "factory",
        vec![
            Parameter::required("prop1"),
            Parameter::optional("prop2", s("default")),
        ],
        |arguments| {
            construct(
                OBJECT1,
                &[
                    s(&format!("{}-named", text(&argument(arguments, 0, "")))),
                    s(&format!(
                        "{}-named",
                        text(&argument(arguments, 1, "default"))
                    )),
                ],
            )
            .map(Value::Object)
        },
    );
    for (n, property) in [("1", "prop1"), ("2", "prop2"), ("3", "prop3")] {
        getter(OBJECT1, &format!("getProp{n}"), property);
        register_method(
            OBJECT1,
            &format!("setProp{n}"),
            method(move |this, call| {
                set(
                    this,
                    property,
                    s(&format!("{}-setter", text(&call.argument(0)))),
                );
                Ok(Value::Null)
            }),
        );
    }
}

fn register_object2() {
    register_class(
        entity_class(OBJECT2)
            .property(PropertyInfo::typed("object", OBJECT1, false))
            .method(MethodInfo::new("__construct").required_parameters(1)),
    );
    constructor(
        OBJECT2,
        vec![Parameter::required("object")],
        |this, arguments| {
            set(
                this,
                "object",
                arguments.first().cloned().unwrap_or_default(),
            );
            Ok(())
        },
    );
}

fn register_simple_object() {
    register_class(
        entity_class(SIMPLE_OBJECT)
            .property(PropertyInfo::typed("prop1", "string", false))
            .property(PropertyInfo::typed("prop2", "string", true))
            .method(MethodInfo::new("__construct").required_parameters(1)),
    );
    constructor(
        SIMPLE_OBJECT,
        vec![
            Parameter::required("prop1"),
            Parameter::optional("prop2", Value::Null),
        ],
        |this, arguments| {
            set(
                this,
                "prop1",
                arguments.first().cloned().unwrap_or_default(),
            );
            set(this, "prop2", arguments.get(1).cloned().unwrap_or_default());
            Ok(())
        },
    );
}

fn register_models() {
    register_class(
        entity_class(BASE)
            .property(PropertyInfo::typed("id", "int", true).default_value(Value::Null)),
    );
    register_class(
        entity_class(GENERIC_MODEL)
            .property(PropertyInfo::typed("id", "int", true).default_value(Value::Null))
            .property(
                PropertyInfo::typed("dateMutable", "DateTime", true).default_value(Value::Null),
            )
            .property(PropertyInfo::typed("bool", "bool", true).default_value(Value::Null))
            .property(PropertyInfo::typed("float", "float", true).default_value(Value::Null))
            .property(
                PropertyInfo::typed("prop1", "string", true)
                    .private()
                    .default_value(Value::Null),
            )
            .property(
                PropertyInfo::typed("propInteger", "int", false)
                    .private()
                    .default_value(Value::Int(0)),
            )
            .property(
                PropertyInfo::typed("date", "DateTimeImmutable", true)
                    .private()
                    .default_value(Value::Null),
            )
            .method(MethodInfo::new("__construct").required_parameters(1)),
    );
    constructor(
        GENERIC_MODEL,
        vec![Parameter::required("prop1")],
        |this, arguments| {
            set(
                this,
                "prop1",
                arguments.first().cloned().unwrap_or_default(),
            );
            Ok(())
        },
    );
    getter(GENERIC_MODEL, "getProp1", "prop1");
    setter(GENERIC_MODEL, "setProp1", "prop1", false);
    getter(GENERIC_MODEL, "getPropInteger", "propInteger");
    setter(GENERIC_MODEL, "setPropInteger", "propInteger", false);
    getter(GENERIC_MODEL, "getDate", "date");
    setter(GENERIC_MODEL, "setDate", "date", false);

    register_class(entity_class(GENERIC_ENTITY).extends(GENERIC_MODEL));
}

/// `new ArrayCollection()`.
fn array_collection() -> Value {
    ArrayCollectionObject::value(PhpArray::new())
}

fn register_contact() {
    register_class(
        entity_class(CONTACT)
            .extends(BASE)
            .property(
                PropertyInfo::typed("category", CATEGORY, true)
                    .protected()
                    .default_value(Value::Null),
            )
            .property(
                PropertyInfo::typed("secondaryCategory", CATEGORY, true)
                    .protected()
                    .default_value(Value::Null),
            )
            .property(PropertyInfo::typed("tags", COLLECTION, false).protected())
            .property(PropertyInfo::typed("secondaryTags", COLLECTION, false).protected())
            .property(PropertyInfo::typed("address", ADDRESS, false).protected())
            .property(PropertyInfo::typed("name", "string", false).private())
            .method(MethodInfo::new("__construct").required_parameters(2)),
    );
    constructor(
        CONTACT,
        vec![Parameter::required("name"), Parameter::required("address")],
        |this, arguments| {
            set(this, "name", arguments.first().cloned().unwrap_or_default());
            set(
                this,
                "address",
                arguments.get(1).cloned().unwrap_or_default(),
            );
            set(this, "tags", array_collection());
            set(this, "secondaryTags", array_collection());
            Ok(())
        },
    );
    getter(CONTACT, "getName", "name");
    setter(CONTACT, "setName", "name", false);
    getter(CONTACT, "getCategory", "category");
    setter(CONTACT, "setCategory", "category", false);
    getter(CONTACT, "getSecondaryCategory", "secondaryCategory");
    setter(CONTACT, "setSecondaryCategory", "secondaryCategory", false);
    getter(CONTACT, "getAddress", "address");
    setter(CONTACT, "setAddress", "address", false);
    getter(CONTACT, "getTags", "tags");
    getter(CONTACT, "getSecondaryTags", "secondaryTags");
}

fn register_address() {
    register_class(
        entity_class(ADDRESS)
            .extends(BASE)
            .property(
                PropertyInfo::typed("contact", CONTACT, true)
                    .protected()
                    .default_value(Value::Null),
            )
            .property(PropertyInfo::typed("city", "string", false).private())
            .method(MethodInfo::new("__construct").required_parameters(1)),
    );
    constructor(
        ADDRESS,
        vec![Parameter::required("city")],
        |this, arguments| {
            set(this, "city", arguments.first().cloned().unwrap_or_default());
            Ok(())
        },
    );
    getter(ADDRESS, "getContact", "contact");
    setter(ADDRESS, "setContact", "contact", false);
    getter(ADDRESS, "getCity", "city");
    setter(ADDRESS, "setCity", "city", false);
}

/// `addX($item)`: adds the item to the collection property when it is not
/// there, and calls `$item->$inverse($this)`.
fn adder(class: &str, name: &str, property: &'static str, inverse: &'static str) {
    register_method(
        class,
        name,
        method(move |this, call| {
            let collection = prop(this, property);
            let item = call.argument(0);
            if !run_now(collection::contains(&collection, &item))? {
                collection::add(&collection, item.clone())?;
                if let Value::Object(item) = &item {
                    invoke(item, inverse, Call::with(&[Value::Object(this.clone())]))?;
                }
            }
            Ok(Value::Object(this.clone()))
        }),
    );
}

/// `removeX($item)`: `$this->$property->removeElement($item)`.
fn remover(class: &str, name: &str, property: &'static str) {
    register_method(
        class,
        name,
        method(move |this, call| {
            run_now(collection::remove_element(
                &prop(this, property),
                &call.argument(0),
            ))?;
            Ok(Value::Object(this.clone()))
        }),
    );
}

fn register_category() {
    register_class(
        entity_class(CATEGORY)
            .extends(BASE)
            .property(PropertyInfo::typed("contacts", COLLECTION, false).protected())
            .property(PropertyInfo::typed("secondaryContacts", COLLECTION, false).protected())
            .property(PropertyInfo::typed("name", "string", false).private())
            .method(MethodInfo::new("__construct").required_parameters(1)),
    );
    constructor(
        CATEGORY,
        vec![Parameter::required("name")],
        |this, arguments| {
            set(this, "name", arguments.first().cloned().unwrap_or_default());
            set(this, "contacts", array_collection());
            set(this, "secondaryContacts", array_collection());
            Ok(())
        },
    );
    getter(CATEGORY, "getName", "name");
    setter(CATEGORY, "setName", "name", true);
    getter(CATEGORY, "getContacts", "contacts");
    adder(CATEGORY, "addContact", "contacts", "setCategory");
    remover(CATEGORY, "removeContact", "contacts");
    getter(CATEGORY, "getSecondaryContacts", "secondaryContacts");
    adder(
        CATEGORY,
        "addSecondaryContact",
        "secondaryContacts",
        "setSecondaryCategory",
    );
    remover(CATEGORY, "removeSecondaryContact", "secondaryContacts");
}

fn register_relationship_on_interface() {
    register_class(ClassInfo::interface(ENTITY_INTERFACE));
    register_class(
        entity_class(INTERFACE_ENTITY)
            .extends(BASE)
            .implements(ENTITY_INTERFACE),
    );
    register_class(
        entity_class(OTHER_ENTITY)
            .extends(BASE)
            .property(PropertyInfo::typed("entity", ENTITY_INTERFACE, false))
            .method(MethodInfo::new("__construct").required_parameters(1)),
    );
    constructor(
        OTHER_ENTITY,
        vec![Parameter::required("entity")],
        |this, arguments| {
            set(
                this,
                "entity",
                arguments.first().cloned().unwrap_or_default(),
            );
            Ok(())
        },
    );
}

fn register_entity_for_doctrine_events() {
    register_class(
        entity_class(ENTITY_FOR_DOCTRINE_EVENTS)
            .extends(BASE)
            .property(PropertyInfo::typed("name", "string", false))
            .method(MethodInfo::new("__construct").required_parameters(1)),
    );
    constructor(
        ENTITY_FOR_DOCTRINE_EVENTS,
        vec![Parameter::required("name")],
        |this, arguments| {
            set(this, "name", arguments.first().cloned().unwrap_or_default());
            Ok(())
        },
    );
}

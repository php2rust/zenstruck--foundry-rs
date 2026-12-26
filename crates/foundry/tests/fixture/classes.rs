//! The classes of the fixtures: declared from their recording (their
//! properties and mapping attributes in persistence's and the ORM's
//! registries), with the parameters of their constructors and static
//! methods in the instantiator's registry and the bodies of their
//! methods in the ORM's.
//!
//! Upstream: zenstruck/foundry tests/Fixture/Object1.php tests/Fixture/Object2.php tests/Fixture/SimpleObject.php tests/Fixture/Model/Base.php tests/Fixture/Model/GenericModel.php tests/Fixture/Entity/GenericEntity.php tests/Fixture/Entity/Contact.php tests/Fixture/Entity/Address.php tests/Fixture/Entity/Category.php tests/Fixture/Entity/ChildContact.php tests/Fixture/Entity/Tag.php tests/Fixture/Model/Embeddable.php tests/Fixture/Model/WithEmbeddable.php tests/Fixture/Entity/WithEmbeddableEntity.php tests/Fixture/Entity/EntityForDoctrineEvents.php tests/Fixture/Entity/EdgeCases/RelationshipOnInterface/Entity.php tests/Fixture/Entity/EdgeCases/RelationshipOnInterface/EntityInterface.php tests/Fixture/Entity/EdgeCases/RelationshipOnInterface/OtherEntity.php tests/Fixture/ExtendedGenerator.php tests/Fixture/Entity/EntityWithUid.php tests/Fixture/Entity/WithUniqueColumn.php tests/Fixture/Entity/EdgeCases/RelationshipWithGlobalEntity/RelationshipWithGlobalEntity.php

#![expect(
    clippy::disallowed_types,
    reason = "a method body is shared by two registries (Arc)"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_doctrine_mongodb_odm::object as odm;
use php2rs_doctrine_mongodb_odm::persistent_collection::PersistentCollection;
use php2rs_doctrine_orm::collection_object::{self as collection, ArrayCollectionObject};
use php2rs_doctrine_orm::object::{Call, construct, invoke, method, register_method};
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_zenstruck_foundry::object::instantiator::{
    Parameter, register_constructor, register_static_method,
};
use symfony_uid::Uuid;
use symfony_uid::value::{Uid, UidValue};

use super::{prop, s, set_property, text, try_prop};
use crate::kernel;

/// `Zenstruck\Foundry\Tests\Fixture\Object1`.
pub const OBJECT1: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Object1";
/// `Zenstruck\Foundry\Tests\Fixture\Object2`.
pub const OBJECT2: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Object2";
/// `Zenstruck\Foundry\Tests\Fixture\SimpleObject`.
pub const SIMPLE_OBJECT: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\SimpleObject";
/// `Zenstruck\Foundry\Tests\Fixture\Model\GenericModel`.
pub const GENERIC_MODEL: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Model\\GenericModel";
/// `Zenstruck\Foundry\Tests\Fixture\Entity\WithUniqueColumn`.
pub const WITH_UNIQUE_COLUMN: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\WithUniqueColumn";
/// `...\EdgeCases\RelationshipWithGlobalEntity\RelationshipWithGlobalEntity`.
pub const RELATIONSHIP_WITH_GLOBAL_ENTITY: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\EdgeCases\\RelationshipWithGlobalEntity\\RelationshipWithGlobalEntity";
/// `Zenstruck\Foundry\Tests\Fixture\Entity\GenericEntity`.
pub const GENERIC_ENTITY: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\GenericEntity";
/// `Zenstruck\Foundry\Tests\Fixture\Entity\Contact`.
pub const CONTACT: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\Contact";
/// `Zenstruck\Foundry\Tests\Fixture\Entity\Address`.
pub const ADDRESS: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\Address";
/// `Zenstruck\Foundry\Tests\Fixture\Entity\ChildContact`.
pub const CHILD_CONTACT: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\ChildContact";
/// `Zenstruck\Foundry\Tests\Fixture\Entity\Tag`.
pub const TAG: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\Tag";
/// `Zenstruck\Foundry\Tests\Fixture\Model\Embeddable`.
pub const EMBEDDABLE: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Model\\Embeddable";
/// `Zenstruck\Foundry\Tests\Fixture\Model\WithEmbeddable`.
const WITH_EMBEDDABLE: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Model\\WithEmbeddable";
/// `Zenstruck\Foundry\Tests\Fixture\Entity\WithEmbeddableEntity`.
pub const WITH_EMBEDDABLE_ENTITY: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\WithEmbeddableEntity";
/// `Zenstruck\Foundry\Tests\Fixture\Entity\Category`.
pub const CATEGORY: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\Category";
/// `...\RelationshipOnInterface\Entity`.
pub const INTERFACE_ENTITY: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\EdgeCases\\RelationshipOnInterface\\Entity";
/// `...\RelationshipOnInterface\OtherEntity`.
pub const OTHER_ENTITY: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\EdgeCases\\RelationshipOnInterface\\OtherEntity";
/// `...\Entity\EntityWithUid`.
pub const ENTITY_WITH_UID: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\EntityWithUid";
/// `...\Entity\EntityWithOnlyPrivateProperties`.
pub const ENTITY_WITH_ONLY_PRIVATE_PROPERTIES: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Entity\\EntityWithOnlyPrivateProperties";
/// `Zenstruck\Foundry\Tests\Fixture\ExtendedGenerator`.
pub const EXTENDED_GENERATOR: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\ExtendedGenerator";

/// Declares every fixture class: the recorded classes (their
/// properties, methods and mapping attributes, `kernel::DATA`), then their
/// constructors' parameters and method bodies.
pub fn register() {
    kernel::declare_orm_classes();
    register_object1();
    register_object2();
    register_simple_object();
    register_models();
    register_contact();
    register_address();
    register_category();
    register_tag();
    register_with_embeddable();
    register_relationship_on_interface();
    register_entity_with_uid();
    register_with_unique_column();
    register_auto_refresh();
    getter(
        RELATIONSHIP_WITH_GLOBAL_ENTITY,
        "getGlobalEntity",
        "globalEntity",
    );
    setter(
        RELATIONSHIP_WITH_GLOBAL_ENTITY,
        "setGlobalEntity",
        "globalEntity",
        false,
    );
    super::edge_cases::register();
    super::doctrine_events::register();
    super::documents::register();
    super::events::register();
    super::stories::register();
}

/// `$this->$name = $value`, which loads a lazy object.
pub(super) fn set(this: &Object, name: &str, value: Value) {
    this.initialize_lazy().expect("the object loads");
    set_property(this, name, value);
}

/// The body of a method, for the entities and for the documents: the two
/// mappers have one registry each.
fn register_body(
    class: &str,
    name: &str,
    body: impl Fn(&Object, &[Value]) -> Result<Value, Thrown> + Send + Sync + 'static,
) {
    let body = Arc::new(body);
    let document_body = Arc::clone(&body);
    register_method(
        class,
        name,
        method(move |this, call| body(this, call.arguments)),
    );
    odm::register_method(
        class,
        name,
        odm::method(move |this, call| document_body(this, call.arguments)),
    );
}

/// A getter: `return $this->$property;`.
pub(super) fn getter(class: &str, name: &str, property: &'static str) {
    register_body(class, name, move |this, _| {
        Ok(try_prop(this, property)?.unwrap_or_default())
    });
}

/// A setter: `$this->$property = $value;` (`void`), returning `$this`
/// when `fluent`.
pub(super) fn setter(class: &str, name: &str, property: &'static str, fluent: bool) {
    register_body(class, name, move |this, arguments| {
        set(
            this,
            property,
            arguments.first().cloned().unwrap_or_default(),
        );
        Ok(if fluent {
            Value::Object(this.clone())
        } else {
            Value::Null
        })
    });
}

/// A constructor: its parameters, and its body.
pub(super) fn constructor(
    class: &str,
    parameters: Vec<Parameter>,
    body: impl Fn(&Object, &[Value]) -> Result<(), Thrown> + Send + Sync + 'static,
) {
    register_constructor(class, parameters);
    register_body(class, "__construct", move |this, arguments| {
        // the defaults of the optional parameters PHP fills in
        body(this, arguments)?;
        Ok(Value::Null)
    });
}

/// The argument at `index`, or the parameter's default.
fn argument(arguments: &[Value], index: usize, default: &str) -> Value {
    arguments.get(index).cloned().unwrap_or_else(|| s(default))
}

fn register_object1() {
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
}

/// `new ArrayCollection()`.
pub(super) fn array_collection() -> Value {
    ArrayCollectionObject::value(PhpArray::new())
}

fn register_contact() {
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
    collection_adder(CONTACT, "addTag", "tags");
    remover(CONTACT, "removeTag", "tags");
    getter(CONTACT, "getSecondaryTags", "secondaryTags");
    collection_adder(CONTACT, "addSecondaryTag", "secondaryTags");
    // upstream's `removeSecondaryTag()` removes the tag from `$this->tags`
    remover(CONTACT, "removeSecondaryTag", "tags");
}

/// `addX($item)`: adds the item to the collection property when it is not
/// there.
fn collection_adder(class: &str, name: &str, property: &'static str) {
    register_method(
        class,
        name,
        method(move |this, call| {
            let collection = prop(this, property);
            let item = call.argument(0);
            if !run_now(collection::contains(&collection, &item))? {
                collection::add(&collection, item)?;
            }
            Ok(Value::Null)
        }),
    );
}

fn register_with_embeddable() {
    constructor(
        EMBEDDABLE,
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
    getter(EMBEDDABLE, "getProp1", "prop1");

    constructor(
        WITH_EMBEDDABLE,
        vec![Parameter::required("embeddable")],
        |this, arguments| {
            set(
                this,
                "embeddable",
                arguments.first().cloned().unwrap_or_default(),
            );
            set(this, "embeddables", array_collection());
            Ok(())
        },
    );
    getter(WITH_EMBEDDABLE, "getEmbeddable", "embeddable");
    register_body(WITH_EMBEDDABLE, "addEmbeddable", |this, arguments| {
        let embeddables = prop(this, "embeddables");
        let embeddable = arguments.first().cloned().unwrap_or_default();
        match PersistentCollection::of(&embeddables) {
            Some(embeddables) => embeddables.add(embeddable)?,
            None => collection::add(&embeddables, embeddable)?,
        }
        Ok(Value::Null)
    });
    remover(WITH_EMBEDDABLE, "removeEmbeddable", "embeddables");
    getter(WITH_EMBEDDABLE, "getEmbeddables", "embeddables");
}

fn register_with_unique_column() {
    constructor(
        WITH_UNIQUE_COLUMN,
        vec![Parameter::required("uniqueCol")],
        |this, arguments| {
            set(
                this,
                "uniqueCol",
                arguments.first().cloned().unwrap_or_default(),
            );
            Ok(())
        },
    );
    getter(WITH_UNIQUE_COLUMN, "getUniqueCol", "uniqueCol");
    setter(WITH_UNIQUE_COLUMN, "setUniqueCol", "uniqueCol", true);
}

/// The entities of the auto-refresh tests.
fn register_auto_refresh() {
    getter(ENTITY_WITH_ONLY_PRIVATE_PROPERTIES, "getId", "id");
    getter(ENTITY_WITH_ONLY_PRIVATE_PROPERTIES, "getProp1", "prop1");
    setter(
        ENTITY_WITH_ONLY_PRIVATE_PROPERTIES,
        "setProp1",
        "prop1",
        false,
    );
}

fn register_tag() {
    constructor(TAG, vec![Parameter::required("name")], |this, arguments| {
        set(this, "name", arguments.first().cloned().unwrap_or_default());
        set(this, "contacts", array_collection());
        set(this, "secondaryContacts", array_collection());
        Ok(())
    });
    getter(TAG, "getName", "name");
    setter(TAG, "setName", "name", true);
    getter(TAG, "getContacts", "contacts");
    adder(TAG, "addContact", "contacts", "addTag");
    register_method(
        TAG,
        "removeContact",
        method(|this, call| {
            let contact = call.argument(0);
            if run_now(collection::remove_element(
                &prop(this, "contacts"),
                &contact,
            ))? && let Value::Object(contact) = &contact
            {
                invoke(
                    contact,
                    "removeTag",
                    Call::with(&[Value::Object(this.clone())]),
                )?;
            }
            Ok(Value::Object(this.clone()))
        }),
    );
    getter(TAG, "getSecondaryContacts", "secondaryContacts");
    adder(
        TAG,
        "addSecondaryContact",
        "secondaryContacts",
        "addSecondaryTag",
    );
    register_method(
        TAG,
        "removeSecondaryContact",
        method(|this, call| {
            let contacts = prop(this, "secondaryContacts");
            let contact = call.argument(0);
            if run_now(collection::contains(&contacts, &contact))? {
                run_now(collection::remove_element(&contacts, &contact))?;
                if let Value::Object(contact) = &contact {
                    invoke(
                        contact,
                        "removeSecondaryTag",
                        Call::with(&[Value::Object(this.clone())]),
                    )?;
                }
            }
            Ok(Value::Null)
        }),
    );
}

fn register_address() {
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

/// `EntityWithUid`: `$this->id = Uuid::v7();`.
fn register_entity_with_uid() {
    constructor(ENTITY_WITH_UID, Vec::new(), |this, _| {
        set(this, "id", uuid_v7()?);
        Ok(())
    });
}

/// `Uuid::v7()`.
pub(super) fn uuid_v7() -> Result<Value, Thrown> {
    let uuid = Uuid::v7().map_err(|e| Thrown::new(e.class().name(), e.message(), 0))?;
    Ok(UidValue::value(Uid::Uuid(uuid)))
}

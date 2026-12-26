//! The documents of `tests/Fixture/Document`: their classes, declared from
//! their recording (`document_classes` of `kernel::DATA`) for MongoDB ODM,
//! their factories and the listener of their events.
//!
//! The classes of `tests/Fixture/Model` are entities and documents. A
//! class of the port has objects of one kind: `Embeddable` has the kind of
//! the running test ([`use_documents`]), and the other models are abstract
//! or are only extended.
//!
//! Upstream: zenstruck/foundry tests/Fixture/Document/DocumentForDoctrineEvents.php tests/Fixture/Document/DocumentWithListenedRelation.php tests/Fixture/Document/DocumentWithOnlyPrivateProperties.php tests/Fixture/Document/DocumentWithReadonly.php tests/Fixture/Document/DocumentWithUid.php tests/Fixture/Document/GenericDocument.php tests/Fixture/Document/GlobalDocument.php tests/Fixture/Document/WithEmbeddableDocument.php tests/Fixture/Document/WithEnumArraysDocument.php tests/Fixture/Document/WithUniqueFieldsDocument.php tests/Fixture/DoctrineEvents/MongoDoctrineEventsListener.php tests/Fixture/DoctrineEvents/DocumentForDoctrineEventsFactory.php tests/Fixture/DoctrineEvents/DocumentWithListenedRelationFactory.php tests/Fixture/Factories/Document/GenericDocumentFactory.php

#![expect(
    clippy::disallowed_types,
    reason = "a class shares its constructor, and the document manager is shared (Arc)"
)]

use std::any::Any;
use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use php2rs_compatibility_tools::value::{Object, Thrown, Value, php_array, vectors};
use php2rs_doctrine_event_manager::{EventArgs, EventListener, ListenerError, undefined_method};
use php2rs_doctrine_mongodb_odm::document_manager::{DocumentManager, document_manager_of};
use php2rs_doctrine_mongodb_odm::event::LifecycleEventArgs;
use php2rs_doctrine_mongodb_odm::mapping::attributes::{self, ClassAttributes, MappingAttribute};
use php2rs_doctrine_mongodb_odm::object::{DocumentObject, declare_class};
use php2rs_doctrine_mongodb_odm::persistent_collection::PersistentCollection;
use php2rs_doctrine_orm::collection_object;
use php2rs_doctrine_orm::mapping::attributes as orm;
use php2rs_doctrine_orm::object::EntityObject;
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_doctrine_persistence::php_reflection::{
    self, ClassInfo, MethodInfo, PropertyInfo, Visibility,
};
use php2rs_zenstruck_foundry::configuration::Configuration;
use php2rs_zenstruck_foundry::factory::{Attributes, Factory, FactoryDefinition, FactoryKind};
use php2rs_zenstruck_foundry::object::instantiator::Parameter;
use serde_json::Value as Json;
use symfony_doctrine_bridge::test::recorded_classes;

use super::classes::{EMBEDDABLE, constructor, getter, setter, uuid_v7};
use super::edge_cases::{promote, promoting_constructor};
use super::{new, prop, set_property, text, try_call};
use crate::integration::persistence::generic_factory_test_case::ok;

/// A class of `tests/Fixture/Document`.
macro_rules! document {
    ($name:literal) => {
        concat!("Zenstruck\\Foundry\\Tests\\Fixture\\Document\\", $name)
    };
}

/// `GenericDocument::class`.
pub const GENERIC_DOCUMENT: &str = document!("GenericDocument");
/// `GlobalDocument::class`.
pub const GLOBAL_DOCUMENT: &str = document!("GlobalDocument");
/// `WithEmbeddableDocument::class`.
pub const WITH_EMBEDDABLE_DOCUMENT: &str = document!("WithEmbeddableDocument");
/// `DocumentWithUid::class`.
pub const DOCUMENT_WITH_UID: &str = document!("DocumentWithUid");
/// `DocumentWithReadonly::class`.
pub const DOCUMENT_WITH_READONLY: &str = document!("DocumentWithReadonly");
/// `DocumentWithOnlyPrivateProperties::class`.
pub const DOCUMENT_WITH_ONLY_PRIVATE_PROPERTIES: &str =
    document!("DocumentWithOnlyPrivateProperties");
/// `DocumentForDoctrineEvents::class`.
pub const DOCUMENT_FOR_DOCTRINE_EVENTS: &str = document!("DocumentForDoctrineEvents");
/// `DocumentWithListenedRelation::class`.
const DOCUMENT_WITH_LISTENED_RELATION: &str = document!("DocumentWithListenedRelation");

thread_local! {
    /// Whether the objects of `Embeddable` are documents.
    static DOCUMENTS: Cell<bool> = const { Cell::new(false) };
}

/// Makes the objects of `Embeddable` documents, or entities, for the test
/// of this thread.
pub fn use_documents(documents: bool) {
    DOCUMENTS.set(documents);
}

/// `new Embeddable` without the constructor.
fn embeddable() -> Result<Object, Thrown> {
    let object = if DOCUMENTS.get() {
        DocumentObject::object(EMBEDDABLE)
    } else {
        EntityObject::object(EMBEDDABLE)
    };
    object.ok_or_else(|| php_reflection::class_does_not_exist(EMBEDDABLE))
}

/// `new Embeddable($prop1)`.
pub fn new_embeddable(prop1: &str) -> Value {
    let embeddable = ok(embeddable());
    ok(try_call(&embeddable, "__construct", &[Value::from(prop1)]));
    Value::Object(embeddable)
}

/// `new DocumentWithUid()`.
pub fn new_document_with_uid() -> Object {
    let document = DocumentObject::object(DOCUMENT_WITH_UID).expect("a declared class");
    ok(try_call(&document, "__construct", &[]));
    document
}

/// `$collection->getValues()`, of a new or of a persisted document.
pub fn collection_values(collection: &Value) -> Vec<Value> {
    PersistentCollection::of(collection).map_or_else(
        || ok(run_now(collection_object::get_values(collection))),
        |collection| ok(collection.to_array()).values().cloned().collect(),
    )
}

/// A recorded string.
fn string(json: &Json) -> &str {
    json.as_str().expect("a string")
}

/// The items of a recorded list.
fn list(json: &Json) -> &[Json] {
    json.as_array().expect("a list")
}

/// A recorded value.
fn decode(json: &Json) -> Value {
    vectors::decode(json).expect("a recorded value")
}

/// Whether a recorded flag is set.
fn flag(json: &Json) -> bool {
    json.as_bool().expect("a flag")
}

/// The recorded visibility.
fn visibility(json: &Json) -> Visibility {
    match string(json) {
        "private" => Visibility::Private,
        "protected" => Visibility::Protected,
        _ => Visibility::Public,
    }
}

/// A recorded class for persistence's reflection.
fn class_info(class: &Json, root: &str) -> ClassInfo {
    let mut info =
        ClassInfo::class(string(&class["name"])).file(string(&class["file"]).replace("ROOT", root));
    if flag(&class["abstract"]) {
        info = info.abstract_class();
    }
    if let Some(parent) = class["parent"].as_str() {
        info = info.extends(parent);
    }
    for property in list(&class["properties"]) {
        let name = string(&property["name"]);
        let mut property_info = property["type"].as_array().map_or_else(
            || PropertyInfo::new(name),
            |ty| PropertyInfo::typed(name, string(&ty[0]), flag(&ty[1])),
        );
        property_info = property_info.visibility(visibility(&property["visibility"]));
        if flag(&property["readonly"]) {
            property_info = property_info.readonly();
        }
        property_info = match &property["default"] {
            Json::Null => property_info.no_default(),
            default => property_info.default_value(decode(default)),
        };
        info = info.property(property_info);
    }
    for method in list(&class["methods"]) {
        let required = method["required"].as_u64().unwrap_or(0);
        info = info.method(
            MethodInfo::new(string(&method["name"]))
                .visibility(visibility(&method["visibility"]))
                .required_parameters(usize::try_from(required).expect("a count")),
        );
    }
    info
}

/// Declares `Embeddable` for both mappers: `orm_class` and
/// `document_class` are its recordings. The bridge's `declare()` would make
/// its objects entities always.
pub fn declare_embeddable(orm_class: &Json, root: &str) {
    let orm_attributes = |json: &Json| {
        list(json)
            .iter()
            .map(|attribute| {
                let object = decode(attribute);
                let object = object.as_object().expect("an attribute");
                ok(recorded_classes::from_object(
                    object.class(),
                    &object.properties(),
                ))
            })
            .collect::<Vec<_>>()
    };
    let mut attributes = orm::ClassAttributes::new(EMBEDDABLE);
    for attribute in orm_attributes(&orm_class["attributes"]) {
        attributes = attributes.class(attribute);
    }
    for property in list(&orm_class["properties"]) {
        attributes = attributes.property(
            string(&property["name"]),
            orm_attributes(&property["attributes"]),
        );
    }
    orm::register_attributes(attributes);
    let info = class_info(orm_class, root).new_instance(Arc::new(embeddable));
    assert!(php_reflection::register_class(info), "declared twice");
}

/// Declares the recorded documents: their classes, but the ones that
/// the ORM's recording declared, and their ODM attributes.
pub fn declare(classes: &[Json], root: &str) {
    for class in classes {
        let name = string(&class["name"]);
        if php_reflection::class_info(name).is_none() {
            declare_class(class_info(class, root));
        }
        let odm_attribute = |attribute: &Json| match decode(&attribute[1]) {
            Value::Array(arguments) => ok(MappingAttribute::from_arguments(
                string(&attribute[0]),
                &arguments,
            )),
            _ => panic!("the arguments of an attribute"),
        };
        let mut attributes = ClassAttributes::new(name);
        for attribute in list(&class["attributes"]) {
            attributes = attributes.class(odm_attribute(attribute));
        }
        for property in list(&class["properties"]) {
            let property_attributes = list(&property["attributes"]);
            if !property_attributes.is_empty() {
                attributes = attributes.property(
                    string(&property["name"]),
                    property_attributes.iter().map(odm_attribute),
                );
            }
        }
        attributes::register_attributes(attributes);
    }
}

/// Registers the constructors and the methods of the documents.
pub fn register() {
    constructor(DOCUMENT_WITH_UID, Vec::new(), |this, _| {
        let id = uuid_v7()?;
        let binary = id
            .as_object()
            .and_then(|id| id.call_method("toBinary", &[]))
            .expect("toBinary()")?;
        set_property(this, "id", binary);
        Ok(())
    });
    getter(DOCUMENT_WITH_ONLY_PRIVATE_PROPERTIES, "getId", "id");
    getter(DOCUMENT_WITH_ONLY_PRIVATE_PROPERTIES, "getProp1", "prop1");
    setter(
        DOCUMENT_WITH_ONLY_PRIVATE_PROPERTIES,
        "setProp1",
        "prop1",
        false,
    );
    promoting_constructor(DOCUMENT_WITH_READONLY, &["prop", "embedded", "date"]);
    promoting_constructor(DOCUMENT_FOR_DOCTRINE_EVENTS, &["name"]);
    constructor(
        DOCUMENT_WITH_LISTENED_RELATION,
        vec![
            Parameter::required("name"),
            Parameter::optional("listened", Value::Null),
        ],
        |this, arguments| {
            promote(this, &["name", "listened"], arguments);
            Ok(())
        },
    );
}

/// `self::getContainer()->get(DocumentManager::class)`: the manager of the
/// documents.
pub fn document_manager() -> Arc<DocumentManager> {
    ok(ok(Configuration::instance())
        .persistence()
        .and_then(|persistence| persistence.object_managers()))
    .into_iter()
    .find_map(document_manager_of)
    .expect("a document manager")
}

/// `GenericDocumentFactory`.
#[derive(Debug, Default)]
pub struct GenericDocumentFactory;

impl FactoryDefinition for GenericDocumentFactory {
    fn factory_class(&self) -> &'static str {
        "Zenstruck\\Foundry\\Tests\\Fixture\\Factories\\Document\\GenericDocumentFactory"
    }

    fn kind(&self) -> FactoryKind {
        FactoryKind::PersistentObject
    }

    fn class(&self) -> &'static str {
        GENERIC_DOCUMENT
    }

    fn defaults(&self) -> Result<Attributes, Thrown> {
        Ok(Attributes::Array(php_array!["prop1" => "default1"]))
    }
}

/// `DocumentForDoctrineEventsFactory`, a service of the test kernel.
#[derive(Debug, Default)]
pub struct DocumentForDoctrineEventsFactory;

impl FactoryDefinition for DocumentForDoctrineEventsFactory {
    fn factory_class(&self) -> &'static str {
        "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\DocumentForDoctrineEventsFactory"
    }

    fn kind(&self) -> FactoryKind {
        FactoryKind::PersistentObject
    }

    fn class(&self) -> &'static str {
        DOCUMENT_FOR_DOCTRINE_EVENTS
    }

    fn defaults(&self) -> Result<Attributes, Thrown> {
        Ok(Attributes::Array(php_array![
            "name" => Factory::faker()?.word(),
        ]))
    }
}

/// `DocumentWithListenedRelationFactory`, a service of the test kernel.
#[derive(Debug, Default)]
pub struct DocumentWithListenedRelationFactory;

impl FactoryDefinition for DocumentWithListenedRelationFactory {
    fn factory_class(&self) -> &'static str {
        "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\DocumentWithListenedRelationFactory"
    }

    fn kind(&self) -> FactoryKind {
        FactoryKind::PersistentObject
    }

    fn class(&self) -> &'static str {
        DOCUMENT_WITH_LISTENED_RELATION
    }

    fn defaults(&self) -> Result<Attributes, Thrown> {
        Ok(Attributes::Array(php_array![
            "name" => Factory::faker()?.word(),
            "listened" => new::<DocumentForDoctrineEventsFactory>().value(),
        ]))
    }
}

/// `MongoDoctrineEventsListener::class`.
pub const MONGO_DOCTRINE_EVENTS_LISTENER: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\MongoDoctrineEventsListener";

/// `MongoDoctrineEventsListener::$postPersistCount`.
pub static POST_PERSIST_COUNT: AtomicUsize = AtomicUsize::new(0);

/// `#[AsDocumentListener(event: Events::prePersist)]` and
/// `#[AsDocumentListener(event: Events::postPersist)]`
/// `MongoDoctrineEventsListener`.
#[derive(Debug)]
pub struct MongoDoctrineEventsListener;

impl EventListener for MongoDoctrineEventsListener {
    fn call(&self, event_name: &str, event_args: &dyn EventArgs) -> Result<(), ListenerError> {
        let document = (event_args as &dyn Any)
            .downcast_ref::<LifecycleEventArgs>()
            .map(LifecycleEventArgs::get_document)
            .filter(|document| document.instance_of(DOCUMENT_FOR_DOCTRINE_EVENTS));
        match (event_name, document) {
            ("prePersist", Some(document)) => {
                let name = format!("{} (from Mongo event)", text(&prop(document, "name")));
                set_property(document, "name", Value::from(name));
            }
            ("postPersist", Some(_)) => {
                POST_PERSIST_COUNT.fetch_add(1, Ordering::Relaxed);
            }
            ("prePersist" | "postPersist", None) => {}
            _ => return Err(undefined_method(MONGO_DOCTRINE_EVENTS_LISTENER, event_name)),
        }
        Ok(())
    }

    fn class(&self) -> &str {
        MONGO_DOCTRINE_EVENTS_LISTENER
    }
}

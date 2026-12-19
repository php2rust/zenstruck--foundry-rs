//! `tests/Fixture/Document/`: the documents, with the ODM's mapping
//! attributes of the models they share with the entities
//! (`tests/Fixture/Model/`); their factories; and the listener of the ODM's
//! events.
//!
//! The documents are the ODM port's `DocumentObject`s. The models are
//! declared with the entities (`crate::kernel::declare_fixture_classes()`),
//! so `Embeddable` is an `EntityObject` in a document too.
//!
//! Upstream: zenstruck/foundry tests/Fixture/Document/GenericDocument.php tests/Fixture/Document/GlobalDocument.php tests/Fixture/Document/WithEmbeddableDocument.php tests/Fixture/Document/WithEnumArraysDocument.php tests/Fixture/Document/DocumentWithReadonly.php tests/Fixture/Document/DocumentWithUid.php tests/Fixture/Document/DocumentWithOnlyPrivateProperties.php tests/Fixture/Document/DocumentForDoctrineEvents.php tests/Fixture/Document/DocumentWithListenedRelation.php tests/Fixture/Factories/Document/GenericDocumentFactory.php tests/Fixture/DoctrineEvents/DocumentForDoctrineEventsFactory.php tests/Fixture/DoctrineEvents/DocumentWithListenedRelationFactory.php tests/Fixture/DoctrineEvents/MongoDoctrineEventsListener.php

#![expect(
    clippy::disallowed_types,
    reason = "factory services are shared by the container (Arc)"
)]

use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use foundry::factory::{Attributes, Factory, FactoryDefinition, FactoryKind};
use foundry::object::instantiator::Parameter;
use php_value::{Object, Thrown, Value, php_array};
use php2rust_doctrine_event_manager::{EventArgs, EventListener, ListenerError, undefined_method};
use php2rust_doctrine_mongodb_odm::event::LifecycleEventArgs;
use php2rust_doctrine_mongodb_odm::mapping::attributes::{
    ClassAttributes, Document, EmbedMany, EmbedOne, EmbeddedDocument, Field, Id, MappedSuperclass,
    ReferenceOne, register_attributes,
};
use php2rust_doctrine_mongodb_odm::object::{DocumentObject, declare_class};
use php2rust_doctrine_orm::object::{Call, invoke};
use php2rust_doctrine_persistence::php_reflection::{
    ClassInfo, MethodInfo, PropertyInfo, Visibility,
};
use symfony_uid::Uuid;
use symfony_uid::abstract_uid::AbstractUid as _;

use super::classes::{constructor, getter, set, setter};
use super::{new, prop, text};
use crate::kernel::project_dir;

const BASE: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Model\\Base";
const GENERIC_MODEL: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Model\\GenericModel";
const EMBEDDABLE: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Model\\Embeddable";
const WITH_EMBEDDABLE: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Model\\WithEmbeddable";
const WITH_ENUM_ARRAYS: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Model\\WithEnumArrays";
const STRING_ENUM: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\StringBackedEnum";
const INT_ENUM: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\IntBackedEnum";

/// `GenericDocument::class`.
pub const GENERIC_DOCUMENT: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Document\\GenericDocument";
/// `GlobalDocument::class`.
const GLOBAL_DOCUMENT: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Document\\GlobalDocument";
/// `WithEmbeddableDocument::class`.
pub const WITH_EMBEDDABLE_DOCUMENT: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Document\\WithEmbeddableDocument";
/// `WithEnumArraysDocument::class`.
const WITH_ENUM_ARRAYS_DOCUMENT: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Document\\WithEnumArraysDocument";
/// `DocumentWithReadonly::class`.
pub const DOCUMENT_WITH_READONLY: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Document\\DocumentWithReadonly";
/// `DocumentWithUid::class`.
pub const DOCUMENT_WITH_UID: &str = "Zenstruck\\Foundry\\Tests\\Fixture\\Document\\DocumentWithUid";
/// `DocumentWithOnlyPrivateProperties::class`.
pub const DOCUMENT_WITH_ONLY_PRIVATE_PROPERTIES: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Document\\DocumentWithOnlyPrivateProperties";
const DOCUMENT_FOR_DOCTRINE_EVENTS: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Document\\DocumentForDoctrineEvents";
const DOCUMENT_WITH_LISTENED_RELATION: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\Document\\DocumentWithListenedRelation";

/// `#[MongoDB\Id(type: 'int', strategy: 'INCREMENT')]`.
fn increment_id() -> Id {
    let mut id = Id::strategy("INCREMENT");
    id.field.r#type = Some("int".to_owned());
    id
}

/// `#[MongoDB\Field(type: $type, nullable: true, enumType: $enum)]`.
fn nullable(type_name: &str, enum_type: Option<&str>) -> Field {
    let mut field = Field::typed(type_name);
    field.field.nullable = true;
    field.enum_type = enum_type.map(str::to_owned);
    field
}

/// `#[MongoDB\Field(type: $type, enumType: $enum)]`.
fn enums(type_name: &str, enum_type: &str) -> Field {
    Field {
        enum_type: Some(enum_type.to_owned()),
        ..Field::typed(type_name)
    }
}

/// `class $class`, in its file of the project.
fn document(class: &str) -> ClassInfo {
    let name = class.rsplit('\\').next().unwrap_or(class);
    ClassInfo::class(class).file(format!(
        "{}/tests/Fixture/Document/{name}.php",
        project_dir()
    ))
}

/// `public ?int $id = null;`.
fn null_id() -> PropertyInfo {
    PropertyInfo::typed("id", "int", true).default_value(Value::Null)
}

/// Declares the documents and the mapping of their models.
pub fn declare() {
    declare_model_attributes();

    for (class, parent) in [
        (GENERIC_DOCUMENT, GENERIC_MODEL),
        (GLOBAL_DOCUMENT, BASE),
        (WITH_EMBEDDABLE_DOCUMENT, WITH_EMBEDDABLE),
        (WITH_ENUM_ARRAYS_DOCUMENT, WITH_ENUM_ARRAYS),
    ] {
        declare_class(document(class).extends(parent));
        register_attributes(ClassAttributes::new(class).class(Document::default()));
    }

    let readonly = |name: &str, type_name: &str| {
        PropertyInfo::typed(name, type_name, false)
            .readonly()
            .no_default()
    };
    declare_class(
        document(DOCUMENT_WITH_READONLY)
            .extends(BASE)
            .property(readonly("prop", "int"))
            .property(readonly("embedded", EMBEDDABLE))
            .property(readonly("date", "DateTimeImmutable"))
            .method(MethodInfo::new("__construct").required_parameters(3)),
    );
    register_attributes(
        ClassAttributes::new(DOCUMENT_WITH_READONLY)
            .class(Document::default())
            .property("prop", [Field::default().into()])
            .property("embedded", [EmbedOne::target(EMBEDDABLE).into()])
            .property("date", [Field::default().into()]),
    );

    let mut uid = Id::strategy("NONE");
    uid.field.r#type = Some("bin_uuid".to_owned());
    declare_class(
        document(DOCUMENT_WITH_UID)
            .property(PropertyInfo::typed("id", "string", false).no_default())
            .method(MethodInfo::new("__construct")),
    );
    register_attributes(
        ClassAttributes::new(DOCUMENT_WITH_UID)
            .class(Document::default())
            .property("id", [uid.into()]),
    );

    declare_class(
        document(DOCUMENT_WITH_ONLY_PRIVATE_PROPERTIES)
            .property(null_id().visibility(Visibility::Private))
            .property(
                PropertyInfo::typed("prop1", "string", false)
                    .visibility(Visibility::Private)
                    .default_value(Value::from("default1")),
            )
            .method(MethodInfo::new("getId"))
            .method(MethodInfo::new("getProp1"))
            .method(MethodInfo::new("setProp1").required_parameters(1)),
    );
    register_attributes(
        ClassAttributes::new(DOCUMENT_WITH_ONLY_PRIVATE_PROPERTIES)
            .class(Document::default())
            .property("id", [increment_id().into()])
            .property("prop1", [Field::default().into()]),
    );

    declare_listened_documents();
}

/// The mapping of the documents' parents and of `Embeddable`.
fn declare_model_attributes() {
    register_attributes(
        ClassAttributes::new(BASE)
            .class(MappedSuperclass::default())
            .property("id", [increment_id().into()]),
    );
    register_attributes(
        ClassAttributes::new(GENERIC_MODEL)
            .class(MappedSuperclass::default())
            .property("id", [increment_id().into()])
            .property("dateMutable", [nullable("date", None).into()])
            .property("bool", [nullable("bool", None).into()])
            .property("float", [nullable("float", None).into()])
            .property("stringEnum", [nullable("string", Some(STRING_ENUM)).into()])
            .property("intEnum", [nullable("int", Some(INT_ENUM)).into()])
            .property("prop1", [Field::typed("string").into()])
            .property("propInteger", [Field::typed("int").into()])
            .property("date", [nullable("date_immutable", None).into()]),
    );
    register_attributes(
        ClassAttributes::new(EMBEDDABLE)
            .class(EmbeddedDocument)
            .property("prop1", [Field::typed("string").into()]),
    );
    register_attributes(
        ClassAttributes::new(WITH_EMBEDDABLE)
            .class(MappedSuperclass::default())
            .property("embeddable", [EmbedOne::target(EMBEDDABLE).into()])
            .property("embeddables", [EmbedMany::target(EMBEDDABLE).into()]),
    );
    register_attributes(
        ClassAttributes::new(WITH_ENUM_ARRAYS)
            .class(MappedSuperclass::default())
            .property("stringEnums", [enums("collection", STRING_ENUM).into()])
            .property("intEnums", [enums("hash", INT_ENUM).into()]),
    );
}

/// `DocumentForDoctrineEvents` and `DocumentWithListenedRelation`.
fn declare_listened_documents() {
    let named = |class: &str| {
        document(class)
            .property(null_id())
            .property(PropertyInfo::typed("name", "string", false).no_default())
            .method(MethodInfo::new("__construct").required_parameters(1))
    };
    let attributes = |class: &str| {
        ClassAttributes::new(class)
            .class(Document::default())
            .property("id", [increment_id().into()])
            .property("name", [Field::typed("string").into()])
    };
    declare_class(named(DOCUMENT_FOR_DOCTRINE_EVENTS));
    register_attributes(attributes(DOCUMENT_FOR_DOCTRINE_EVENTS));

    // a promoted constructor parameter: the property has no default
    declare_class(named(DOCUMENT_WITH_LISTENED_RELATION).property(
        PropertyInfo::typed("listened", DOCUMENT_FOR_DOCTRINE_EVENTS, true).no_default(),
    ));
    let mut listened = ReferenceOne::target(DOCUMENT_FOR_DOCTRINE_EVENTS);
    listened.0.cascade = Value::Array(php_array!["persist"]);
    register_attributes(
        attributes(DOCUMENT_WITH_LISTENED_RELATION).property("listened", [listened.into()]),
    );
}

/// The constructors and methods of the documents.
pub(super) fn register() {
    promoted_constructor(
        DOCUMENT_WITH_READONLY,
        &["prop", "embedded", "date"],
        Vec::new(),
    );
    promoted_constructor(DOCUMENT_FOR_DOCTRINE_EVENTS, &["name"], Vec::new());
    promoted_constructor(
        DOCUMENT_WITH_LISTENED_RELATION,
        &["name"],
        vec!["listened"],
    );
    constructor(DOCUMENT_WITH_UID, Vec::new(), |this, _| {
        let uuid = Uuid::v7().map_err(|e| Thrown::new(e.class().name(), e.message(), 0))?;
        set(this, "id", Value::string(uuid.to_binary()));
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
}

/// A constructor whose parameters are properties: the `required` ones,
/// then the `optional` ones (`= null`).
fn promoted_constructor(
    class: &str,
    required: &[&'static str],
    optional: Vec<&'static str>,
) {
    let parameters = required
        .iter()
        .map(|name| Parameter::required(*name))
        .chain(
            optional
                .iter()
                .map(|name| Parameter::optional(*name, Value::Null)),
        )
        .collect();
    let mut names = required.to_vec();
    names.extend(optional);
    constructor(class, parameters, move |this, arguments| {
        for (index, name) in names.iter().enumerate() {
            set(
                this,
                name,
                arguments.get(index).cloned().unwrap_or_default(),
            );
        }
        Ok(())
    });
}

/// `new $class(...$arguments)` of a document.
pub fn construct(class: &str, arguments: &[Value]) -> Object {
    let document = DocumentObject::object(class).expect(class);
    invoke(&document, "__construct", Call::with(arguments)).expect("__construct");
    document
}

/// `...\Factories\Document\GenericDocumentFactory` (with what it inherits
/// from `GenericModelFactory`).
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

/// `DocumentForDoctrineEventsFactory`.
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
        Ok(Attributes::Array(
            php_array!["name" => Factory::faker()?.word()],
        ))
    }
}

/// `DocumentWithListenedRelationFactory`.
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

/// The factories that are services of the test kernel.
#[must_use]
pub fn services() -> Vec<Arc<dyn FactoryDefinition>> {
    vec![
        Arc::new(DocumentForDoctrineEventsFactory),
        Arc::new(DocumentWithListenedRelationFactory),
    ]
}

/// `MongoDoctrineEventsListener::class`.
pub const MONGO_DOCTRINE_EVENTS_LISTENER: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\MongoDoctrineEventsListener";

/// `MongoDoctrineEventsListener::$postPersistCount`.
pub static POST_PERSIST_COUNT: AtomicUsize = AtomicUsize::new(0);

/// `#[AsDocumentListener(event: Events::prePersist)]` and
/// `#[AsDocumentListener(event: Events::postPersist)]`
/// `final class MongoDoctrineEventsListener`.
#[derive(Debug)]
pub struct MongoDoctrineEventsListener;

impl EventListener for MongoDoctrineEventsListener {
    fn call(&self, event_name: &str, event_args: &dyn EventArgs) -> Result<(), ListenerError> {
        let is_pre_persist = match event_name {
            "prePersist" => true,
            "postPersist" => false,
            _ => return Err(undefined_method(MONGO_DOCTRINE_EVENTS_LISTENER, event_name)),
        };
        let Some(document) = (event_args as &dyn Any)
            .downcast_ref::<LifecycleEventArgs>()
            .map(LifecycleEventArgs::get_document)
            .filter(|document| document.instance_of(DOCUMENT_FOR_DOCTRINE_EVENTS))
        else {
            return Ok(());
        };

        if is_pre_persist {
            let name = format!("{} (from Mongo event)", text(&prop(document, "name")));
            set(document, "name", Value::from(name));
        } else {
            POST_PERSIST_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        Ok(())
    }

    fn class(&self) -> &str {
        MONGO_DOCTRINE_EVENTS_LISTENER
    }
}

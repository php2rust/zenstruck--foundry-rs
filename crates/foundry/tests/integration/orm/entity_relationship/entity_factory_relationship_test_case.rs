//! `EntityFactoryRelationshipTestCase`: the relationships between
//! `Contact` (or `ChildContact`), `Category`, `Tag` and `Address`, for
//! each factory of a [`Case`].
//!
//! `#[UsingRelationships]` changes nothing here: phpunit.xml.dist does
//! not register the extension whose parser turns it into data sets
//! (`ChangesEntityRelationshipCascadePersist::cascadePersistCombination()`
//! is then empty), so each test runs once on the mapping of the entities.
//!
//! Upstream: zenstruck/foundry tests/Integration/ORM/EntityRelationship/EntityFactoryRelationshipTestCase.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by its factories (Arc)"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value, php_array};
use php2rs_doctrine_orm::collection_object as collection;
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_zenstruck_foundry::configuration::Configuration;
use php2rs_zenstruck_foundry::factory::{Attributes, Factory, FactoryDefinition};
use php2rs_zenstruck_foundry::factory_collection::{Iterable, Sequence};
use php2rs_zenstruck_foundry::lazy_value::lazy;
use php2rs_zenstruck_foundry::object::instantiator::Instantiator;
use php2rs_zenstruck_foundry::persistence::functions::{flush_after, refresh};

use crate::fixture::classes::CONTACT;
use crate::fixture::factories::{CategoryFactory, ContactFactory};
use crate::fixture::{call, new, object, prop, s};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// A subclass of `EntityFactoryRelationshipTestCase`: its factories, and
/// how its tests run.
pub trait Case: 'static {
    /// `static::class`.
    const CLASS: &'static str;

    /// `contactFactory()`.
    fn contact() -> Arc<dyn FactoryDefinition>;
    /// `categoryFactory()`.
    fn category() -> Arc<dyn FactoryDefinition>;
    /// `tagFactory()`.
    fn tag() -> Arc<dyn FactoryDefinition>;
    /// `addressFactory()`.
    fn address() -> Arc<dyn FactoryDefinition>;

    /// A test of the class (`use Factories, ResetDatabase;`).
    fn test() -> KernelTest {
        KernelTest::new(Self::CLASS, Traits::FactoriesAndResetDatabase)
    }
}

/// `static::contactFactory()`.
pub fn contact_factory<C: Case>() -> Factory {
    ok(Factory::new(C::contact(), Attributes::default()))
}

/// `static::categoryFactory()`.
pub fn category_factory<C: Case>() -> Factory {
    ok(Factory::new(C::category(), Attributes::default()))
}

/// `static::tagFactory()`.
fn tag_factory<C: Case>() -> Factory {
    ok(Factory::new(C::tag(), Attributes::default()))
}

/// `static::addressFactory()`.
fn address_factory<C: Case>() -> Factory {
    ok(Factory::new(C::address(), Attributes::default()))
}

/// `contactFactoryWithoutCategory()`.
fn contact_factory_without_category<C: Case>() -> Factory {
    contact_factory::<C>().with(Attributes::Array(php_array!["category" => Value::Null]))
}

/// `$factory->create($attributes)`.
fn create(factory: &Factory, attributes: PhpArray) -> Object {
    ok(factory.create_object(Attributes::Array(attributes)))
}

/// `$factory->many($count)`, as a value.
fn many(factory: &Factory, count: usize) -> Value {
    ok(factory.many(count)).value()
}

/// `$factory::assert()->count($count)`.
fn assert_count(definition: &Arc<dyn FactoryDefinition>, count: i64) {
    ok(ok(Factory::assert(definition)).count(count, &PhpArray::new()));
}

/// `$factory::assert()->empty()`.
fn assert_empty(definition: &Arc<dyn FactoryDefinition>) {
    ok(ok(Factory::assert(definition)).empty(&PhpArray::new()));
}

/// `$factory::repository()->assert()->empty()`, in a hook.
fn repository_empty(definition: &Arc<dyn FactoryDefinition>) -> Result<(), Thrown> {
    Factory::repository(definition)?
        .assert()
        .empty(&PhpArray::new())?;
    Ok(())
}

/// `$object->$getter()`.
fn get(object: &Object, getter: &str) -> Value {
    call(object, getter, &[])
}

/// `$value?->id`.
fn id(value: &Value) -> Value {
    value
        .as_object()
        .map_or(Value::Null, |object| prop(object, "id"))
}

/// `$object->id`.
fn id_of(object: &Object) -> Value {
    prop(object, "id")
}

/// The elements of a collection (`foreach`).
fn items(collection: &Value) -> Vec<Value> {
    ok(run_now(collection::get_values(collection)))
}

/// `$collection[$key] ?? null`.
fn at(collection: &Value, key: i64) -> Value {
    ok(run_now(collection::get(collection, key)))
}

/// `self::getContainer()->get(EntityManagerInterface::class)`: the
/// object managers.
fn flush() {
    for om in ok(ok(Configuration::instance())
        .persistence()
        .and_then(|persistence| persistence.object_managers()))
    {
        ok(om.flush());
    }
}

/// `$em->clear()`.
fn clear() {
    for om in ok(ok(Configuration::instance())
        .persistence()
        .and_then(|persistence| persistence.object_managers()))
    {
        ok(om.clear());
    }
}

/// A data set of `provideOneToManyCases()` and
/// `provideManyToManyOwningCases()`.
#[derive(Debug, Clone, Copy)]
pub enum Contacts {
    /// `'factory collection'`.
    FactoryCollection,
    /// `'array of factories'`.
    ArrayOfFactories,
}

impl Contacts {
    /// The data set, for `count` contacts.
    fn value<C: Case>(self, count: usize) -> Value {
        match self {
            Self::FactoryCollection => many(&contact_factory::<C>(), count),
            Self::ArrayOfFactories => Value::Array(PhpArray::list(
                (0..count).map(|_| contact_factory::<C>().value()),
            )),
        }
    }
}

pub fn many_to_one<C: Case>() {
    let _test = C::test();

    let contact = create(
        &contact_factory::<C>(),
        php_array!["category" => category_factory::<C>().value()],
    );

    assert_count(&C::contact(), 1);
    assert_count(&C::category(), 1);

    assert!(!id_of(&contact).is_null());
    assert!(!id(&get(&contact, "getCategory")).is_null());
}

pub fn one_to_many<C: Case>(contacts: Contacts) {
    let contacts = contacts.value::<C>(2);
    let _test = C::test();
    one_to_many_with::<C>(contacts);
}

/// The body of `one_to_many()`.
fn one_to_many_with<C: Case>(contacts: Value) {
    let category = create(&category_factory::<C>(), php_array!["contacts" => contacts]);

    assert_count(&C::contact(), 2);
    assert_count(&C::category(), 1);

    assert!(!id_of(&category).is_null());
    let contacts = items(&get(&category, "getContacts"));
    assert_eq!(2, contacts.len());

    for contact in &contacts {
        assert_eq!(id_of(&category), id(&get(&object(contact), "getCategory")));
    }
}

pub fn create_many_one_to_many_with_factory_collection<C: Case>() {
    let _test = C::test();

    ok(CategoryFactory::no_random(&new_with_contacts()).create(Attributes::default()));

    assert_count(new::<ContactFactory>().definition(), 5);
    assert_count(new::<CategoryFactory>().definition(), 1);
}

/// `CategoryFactory::new(['contacts' => ContactFactory::new()->many(5)])`.
fn new_with_contacts() -> Factory {
    ok(Factory::new(
        Arc::new(CategoryFactory),
        Attributes::Array(php_array!["contacts" => many(&new::<ContactFactory>(), 5)]),
    ))
}

pub fn one_to_many_with_array_of_managed_objects<C: Case>() {
    let _test = C::test();

    one_to_many_with::<C>(Value::Array(PhpArray::list([
        Value::Object(create(
            &contact_factory_without_category::<C>(),
            PhpArray::new(),
        )),
        Value::Object(create(
            &contact_factory_without_category::<C>(),
            PhpArray::new(),
        )),
    ])));
}

pub fn inverse_one_to_many_relationship<C: Case>() {
    let _test = C::test();

    let category = create(
        &category_factory::<C>(),
        php_array![
            "contacts" => Value::Array(PhpArray::list([
                contact_factory_without_category::<C>().value(),
                Value::Object(create(&contact_factory_without_category::<C>(), PhpArray::new())),
            ])),
        ],
    );

    assert_count(&C::category(), 1);
    assert_count(&C::contact(), 2);

    for contact in items(&get(&category, "getContacts")) {
        assert_eq!(id_of(&category), id(&get(&object(&contact), "getCategory")));
    }
}

pub fn many_to_many_owning<C: Case>(contacts: Contacts) {
    let contacts = contacts.value::<C>(3);
    let _test = C::test();

    let tag = create(&tag_factory::<C>(), php_array!["contacts" => contacts]);

    assert_count(&C::contact(), 3);
    ok(ok(Factory::repository(&C::tag()))
        .assert()
        .count(1, &PhpArray::new()));
    assert!(!id_of(&tag).is_null());

    for contact in items(&get(&tag, "getContacts")) {
        assert_eq!(id_of(&tag), id(&at(&get(&object(&contact), "getTags"), 0)));
    }
}

pub fn many_to_many_inverse<C: Case>() {
    let _test = C::test();

    let contact = create(
        &contact_factory::<C>(),
        php_array!["tags" => many(&tag_factory::<C>(), 3)],
    );

    assert_count(&C::contact(), 1);
    assert_count(&C::tag(), 3);

    assert!(!id_of(&contact).is_null());

    let tags = get(&contact, "getTags");
    for tag in items(&tags) {
        assert!(ok(run_now(collection::contains(&tags, &tag))));
        assert!(!id(&tag).is_null());
    }
}

pub fn one_to_one_owning<C: Case>() {
    let _test = C::test();

    let contact = create(&contact_factory::<C>(), PhpArray::new());

    assert_count(&C::contact(), 1);
    assert_count(&C::address(), 1);

    assert!(!id_of(&contact).is_null());
    assert!(!id(&get(&contact, "getAddress")).is_null());
}

pub fn inversed_one_to_one<C: Case>() {
    let _test = C::test();

    let address = create(
        &address_factory::<C>(),
        php_array!["contact" => contact_factory::<C>().value()],
    );

    assert!(!get(&address, "getContact").is_null());

    assert_count(&C::address(), 1);
    assert_count(&C::contact(), 1);
}

pub fn many_to_one_unmanaged_raw_entity<C: Case>() {
    let _test = C::test();

    let address = create(&address_factory::<C>(), php_array!["city" => "Some city"]);

    clear();

    let contact = create(
        &contact_factory::<C>(),
        php_array!["address" => Value::Object(address)],
    );

    assert_eq!(
        s("Some city"),
        get(&object(&get(&contact, "getAddress")), "getCity")
    );
}

pub fn one_to_many_with_two_relationships_same_entity<C: Case>() {
    let _test = C::test();

    let category = create(
        &category_factory::<C>(),
        php_array![
            "contacts" => many(&contact_factory::<C>(), 2),
            // ensure no "main category" is set for secondary contacts
            "secondaryContacts" => many(&contact_factory_without_category::<C>(), 3),
        ],
    );

    let contacts = items(&get(&category, "getContacts"));
    let secondary_contacts = items(&get(&category, "getSecondaryContacts"));
    assert_eq!(2, contacts.len());
    assert_eq!(3, secondary_contacts.len());

    assert_count(&C::contact(), 5);
    assert_count(&C::category(), 1);

    let category = Value::Object(category);
    for contact in &contacts {
        assert!(category.identical(&get(&object(contact), "getCategory")));
    }

    for contact in &secondary_contacts {
        assert!(category.identical(&get(&object(contact), "getSecondaryCategory")));
    }
}

pub fn one_to_many_with_two_relationships_same_entity_and_adders<C: Case>() {
    let _test = C::test();

    let category = create(
        &category_factory::<C>(),
        php_array![
            "addContact" => contact_factory_without_category::<C>().value(),
            "addSecondaryContact" => contact_factory_without_category::<C>().value(),
        ],
    );

    assert_eq!(1, items(&get(&category, "getContacts")).len());
    assert_eq!(1, items(&get(&category, "getSecondaryContacts")).len());

    assert_count(&C::contact(), 2);
    assert_count(&C::category(), 1);
}

pub fn inverse_many_to_many_with_two_relationships_same_entity<C: Case>() {
    let _test = C::test();

    assert_count(&C::tag(), 0);

    let tag = create(
        &tag_factory::<C>(),
        php_array![
            "contacts" => many(&contact_factory::<C>(), 3),
            "secondaryContacts" => many(&contact_factory::<C>(), 2),
        ],
    );

    assert_eq!(3, items(&get(&tag, "getContacts")).len());
    assert_eq!(2, items(&get(&tag, "getSecondaryContacts")).len());

    assert_count(&C::contact(), 5);
    assert_count(&C::tag(), 1);
}

pub fn can_use_adder_as_attributes<C: Case>() {
    let _test = C::test();

    let category = create(
        &category_factory::<C>(),
        php_array![
            "addContact" => contact_factory::<C>()
                .with(Attributes::Array(php_array!["name" => "foo"]))
                .value(),
        ],
    );

    let contacts = get(&category, "getContacts");
    assert_eq!(1, items(&contacts).len());
    assert_eq!(s("foo"), get(&object(&at(&contacts, 0)), "getName"));
}

pub fn forced_one_to_many_with_doctrine_collection_type<C: Case>() {
    let _test = C::test();

    let category = ok(category_factory::<C>()
        .instantiate_with(Instantiator::with_constructor().always_force(&[]))
        .create_object(Attributes::Array(
            php_array!["contacts" => many(&contact_factory::<C>(), 2)],
        )));

    let contacts = items(&get(&category, "getContacts"));
    assert_eq!(2, contacts.len());
    let category = Value::Object(category);
    for contact in &contacts {
        assert!(category.identical(&get(&object(contact), "getCategory")));
    }
    assert_count(&C::contact(), 2);
    assert_count(&C::category(), 1);
}

pub fn disabling_persistence_cascades_to_children<C: Case>() {
    let _test = C::test();

    let contact = create(
        &contact_factory::<C>().without_persisting(),
        php_array![
            "tags" => many(&tag_factory::<C>(), 3),
            "category" => category_factory::<C>().value(),
        ],
    );

    // ensure nothing was persisted in Doctrine by flushing
    flush();

    assert_empty(&C::contact());
    assert_empty(&C::category());
    assert_empty(&C::tag());
    assert_empty(&C::address());

    assert!(id_of(&contact).is_null());
    assert!(id(&get(&contact, "getCategory")).is_null());
    assert!(id(&get(&contact, "getAddress")).is_null());
    let tags = items(&get(&contact, "getTags"));
    assert_eq!(3, tags.len());

    for tag in &tags {
        assert!(id(tag).is_null());
    }
}

pub fn disabling_persistence_cascades_to_children_one_to_many<C: Case>() {
    let _test = C::test();

    let category = create(
        &category_factory::<C>().without_persisting(),
        php_array!["contacts" => many(&contact_factory::<C>(), 3)],
    );

    // ensure nothing was persisted in Doctrine by flushing
    flush();

    assert_empty(&C::contact());
    assert_empty(&C::category());

    assert!(id_of(&category).is_null());
    let contacts = items(&get(&category, "getContacts"));
    assert_eq!(3, contacts.len());

    for contact in &contacts {
        let contact_category = get(&object(contact), "getCategory");
        assert_eq!(
            get(&category, "getName"),
            contact_category
                .as_object()
                .map_or(Value::Null, |category| get(category, "getName"))
        );
    }
}

pub fn disabling_persistence_cascades_to_children_inversed_one_to_one<C: Case>() {
    let _test = C::test();

    let address = create(
        &address_factory::<C>().without_persisting(),
        php_array!["contact" => contact_factory::<C>().value()],
    );

    // ensure nothing was persisted in Doctrine by flushing
    flush();

    assert_empty(&C::contact());
    assert_empty(&C::address());

    assert!(id_of(&address).is_null());
    let contact = get(&address, "getContact");
    assert!(object(&contact).instance_of(CONTACT));
    assert!(id(&contact).is_null());
}

pub fn ensure_one_to_many_relations_are_not_pre_persisted<C: Case>() {
    let _test = C::test();

    let category = ok(category_factory::<C>()
        .after_instantiate(
            Arc::new(|_, _, _| {
                repository_empty(&C::contact())?;
                repository_empty(&C::address())?;
                repository_empty(&C::tag())
            }),
            0,
        )
        .create_object(Attributes::Array(
            php_array!["contacts" => many(&contact_factory::<C>(), 3)],
        )));

    let contacts = items(&get(&category, "getContacts"));
    assert_eq!(3, contacts.len());

    for contact in &contacts {
        assert!(!id(contact).is_null());
    }
}

pub fn assert_updates_are_implicitly_persisted<C: Case>() {
    let _test = C::test();

    let category = create(&category_factory::<C>(), PhpArray::new());
    let address = create(&address_factory::<C>(), PhpArray::new());

    call(&category, "setName", &[s("new name")]);

    create(
        &contact_factory::<C>(),
        php_array![
            "category" => Value::Object(category.clone()),
            "address" => Value::Object(address),
        ],
    );

    ok(refresh(&category));
    assert_eq!(s("new name"), get(&category, "getName"));
}

pub fn it_can_add_managed_entity_to_many_to_one<C: Case>() {
    let _test = C::test();

    it_can_add_entity_to_many_to_one::<C>(&create(&category_factory::<C>(), PhpArray::new()));
}

pub fn it_can_add_unmanaged_entity_to_many_to_one<C: Case>() {
    let _test = C::test();

    it_can_add_entity_to_many_to_one::<C>(&create(
        &category_factory::<C>().without_persisting(),
        PhpArray::new(),
    ));
}

pub fn it_uses_after_persist_with_many_to_many<C: Case>() {
    let _test = C::test();

    let tags = tag_factory::<C>().after_persist(
        Arc::new(|tag, _, _| {
            call(tag, "setName", &[s("foobar")]);
            Ok(Value::Null)
        }),
        0,
    );
    let contact = create(
        &contact_factory::<C>().with(Attributes::Array(php_array!["tags" => many(&tags, 1)])),
        PhpArray::new(),
    );

    assert_eq!(
        s("foobar"),
        get(&object(&at(&get(&contact, "getTags"), 0)), "getName")
    );
}

pub fn it_uses_after_persist_with_one_to_many<C: Case>() {
    let _test = C::test();

    let contacts = contact_factory::<C>().after_persist(
        Arc::new(|contact, _, _| {
            call(contact, "setName", &[s("foobar")]);
            Ok(Value::Null)
        }),
        0,
    );
    let category = create(
        &category_factory::<C>().with(Attributes::Array(
            php_array!["contacts" => many(&contacts, 1)],
        )),
        PhpArray::new(),
    );

    assert_eq!(
        s("foobar"),
        get(&object(&at(&get(&category, "getContacts"), 0)), "getName")
    );
}

pub fn it_uses_after_persist_with_many_to_one<C: Case>() {
    let _test = C::test();

    let category = category_factory::<C>().after_persist(
        Arc::new(|category, _, _| {
            call(category, "setName", &[s("foobar")]);
            Ok(Value::Null)
        }),
        0,
    );
    let contact = create(
        &contact_factory::<C>().with(Attributes::Array(
            php_array!["category" => category.value()],
        )),
        PhpArray::new(),
    );

    assert_eq!(
        s("foobar"),
        get(&object(&get(&contact, "getCategory")), "getName")
    );
}

pub fn it_uses_after_persist_with_one_to_one<C: Case>() {
    let _test = C::test();

    let address = address_factory::<C>().after_persist(
        Arc::new(|address, _, _| {
            call(address, "setCity", &[s("foobar")]);
            Ok(Value::Null)
        }),
        0,
    );
    let contact = create(
        &contact_factory::<C>().with(Attributes::Array(php_array!["address" => address.value()])),
        PhpArray::new(),
    );

    assert_eq!(
        s("foobar"),
        get(&object(&get(&contact, "getAddress")), "getCity")
    );
}

pub fn it_uses_after_persist_with_inversed_one_to_one<C: Case>() {
    let _test = C::test();

    let contact = contact_factory::<C>().after_persist(
        Arc::new(|contact, _, _| {
            call(contact, "setName", &[s("foobar")]);
            Ok(Value::Null)
        }),
        0,
    );
    let address = create(
        &address_factory::<C>().with(Attributes::Array(php_array!["contact" => contact.value()])),
        PhpArray::new(),
    );

    assert_eq!(
        s("foobar"),
        get(&object(&get(&address, "getContact")), "getName")
    );
}

pub fn can_call_create_in_after_persist_callback<C: Case>() {
    let _test = C::test();

    let category = ok(category_factory::<C>()
        .after_persist(
            Arc::new(|category, _, _| {
                contact_factory::<C>().create(Attributes::Array(
                    php_array!["category" => Value::Object(category.clone())],
                ))?;
                Ok(Value::Null)
            }),
            0,
        )
        .create_object(Attributes::default()));

    assert_count(&C::category(), 1);
    assert_count(&C::contact(), 1);
    let contacts = get(&category, "getContacts");
    assert_eq!(1, items(&contacts).len());
    assert!(
        Value::Object(category.clone()).identical(&get(&object(&at(&contacts, 0)), "getCategory"))
    );
}

pub fn can_use_nested_after_persist_callback<C: Case>() {
    let _test = C::test();

    let address = address_factory::<C>().after_persist(
        Arc::new(|address, _, _| {
            call(address, "setCity", &[s("city from after persist")]);
            Ok(Value::Null)
        }),
        0,
    );
    let contact = object(&ok(Factory::create_one(
        C::contact(),
        Attributes::Array(php_array!["address" => address.value()]),
    )));

    assert_eq!(
        s("city from after persist"),
        get(&object(&get(&contact, "getAddress")), "getCity")
    );
}

pub fn can_call_create_in_nested_after_persist_callback<C: Case>() {
    let _test = C::test();

    let category = category_factory::<C>().after_persist(
        Arc::new(|category, _, _| {
            let contact = Factory::create_one(C::contact(), Attributes::default())?;
            call(category, "addSecondaryContact", &[contact]);
            Ok(Value::Null)
        }),
        0,
    );
    let contact = object(&ok(Factory::create_one(
        C::contact(),
        Attributes::Array(php_array!["category" => category.value()]),
    )));

    let secondary_contacts = get(&contact, "getCategory")
        .as_object()
        .map_or_else(Vec::new, |category| {
            items(&get(category, "getSecondaryContacts"))
        });
    assert_eq!(1, secondary_contacts.len());
}

pub fn inverse_one_to_one_with_flush_in_before_instantiate<C: Case>() {
    let _test = C::test();

    let contact = contact_factory::<C>().before_instantiate(
        Arc::new(|mut attributes, _, _| {
            attributes.insert(
                "category",
                category_factory::<C>().create(Attributes::default())?,
            );
            Ok(attributes)
        }),
        0,
    );
    let address = object(&ok(Factory::create_one(
        C::address(),
        Attributes::Array(php_array!["contact" => contact.value()]),
    )));

    assert_count(&C::address(), 1);
    assert_count(&C::contact(), 1);
    assert_count(&C::category(), 1);

    let contact = get(&address, "getContact");
    assert!(!contact.is_null());
    assert!(!get(&object(&contact), "getCategory").is_null());
}

pub fn inverse_one_to_one_with_lazy_flush<C: Case>() {
    let _test = C::test();

    let contact = contact_factory::<C>().with(Attributes::Array(php_array![
        "category" => lazy(|| category_factory::<C>().create(Attributes::default())),
    ]));
    let address = object(&ok(Factory::create_one(
        C::address(),
        Attributes::Array(php_array!["contact" => contact.value()]),
    )));

    assert_count(&C::address(), 1);
    assert_count(&C::contact(), 1);
    assert_count(&C::category(), 1);

    let contact = get(&address, "getContact");
    assert!(!contact.is_null());
    assert!(!get(&object(&contact), "getCategory").is_null());
}

pub fn after_instantiate_flushing_using_current_object_in_relationship_many_to_one<C: Case>() {
    let _test = C::test();

    let category = ok(category_factory::<C>()
        .after_instantiate(
            Arc::new(|c, _, _| {
                contact_factory::<C>().create(Attributes::Array(
                    php_array!["category" => Value::Object(c.clone())],
                ))?;
                Ok(())
            }),
            0,
        )
        .create_object(Attributes::default()));

    assert_count(&C::contact(), 1);
    assert_count(&C::category(), 1);

    let contacts = get(&category, "getContacts");
    assert_eq!(1, items(&contacts).len());
    assert!(!at(&contacts, 0).is_null());
}

pub fn after_instantiate_flushing_using_current_object_in_relationship_multiple_many_to_one<
    C: Case,
>() {
    let _test = C::test();

    let category = ok(category_factory::<C>()
        .after_instantiate(
            Arc::new(|c, _, _| {
                contact_factory::<C>().create(Attributes::Array(
                    php_array!["category" => Value::Object(c.clone())],
                ))?;
                contact_factory::<C>().create(Attributes::Array(
                    php_array!["category" => Value::Object(c.clone())],
                ))?;
                Ok(())
            }),
            0,
        )
        .create_object(Attributes::default()));

    assert_count(&C::contact(), 2);
    assert_count(&C::category(), 1);

    let contacts = get(&category, "getContacts");
    assert_eq!(2, items(&contacts).len());
    assert!(!at(&contacts, 0).is_null());
    assert!(!at(&contacts, 1).is_null());
}

pub fn after_instantiate_flushing_using_current_object_in_relationship_one_to_many<C: Case>() {
    let _test = C::test();

    let contact = ok(contact_factory::<C>()
        .after_instantiate(
            Arc::new(|c, _, _| {
                category_factory::<C>().create(Attributes::Array(php_array![
                    "contacts" => Value::Array(PhpArray::list([Value::Object(c.clone())])),
                ]))?;
                Ok(())
            }),
            0,
        )
        .create_object(Attributes::Array(php_array!["category" => Value::Null])));

    assert_count(&C::contact(), 1);
    assert_count(&C::category(), 1);

    let category = get(&contact, "getCategory");
    assert!(!category.is_null());
    assert_eq!(1, items(&get(&object(&category), "getContacts")).len());
}

pub fn after_instantiate_flushing_using_current_object_in_relationship_one_to_one<C: Case>() {
    let _test = C::test();

    let address = ok(address_factory::<C>()
        .after_instantiate(
            Arc::new(|a, _, _| {
                contact_factory::<C>().create(Attributes::Array(
                    php_array!["address" => Value::Object(a.clone())],
                ))?;
                Ok(())
            }),
            0,
        )
        .create_object(Attributes::default()));

    assert!(!get(&address, "getContact").is_null());
}

pub fn find_or_create_used_in_many_actually_create_only_one_object<C: Case>() {
    let _test = C::test();

    ok(
        ok(contact_factory::<C>().many(2)).create(Attributes::Array(php_array![
            "category" => lazy(|| Factory::find_or_create(C::category(), PhpArray::new())),
        ])),
    );

    assert_count(&C::contact(), 2);
    assert_count(&C::category(), 1);
}

pub fn ensure_inverse_one_to_many_is_hydrated_before_persisting_in_flush_after<C: Case>() {
    let _test = C::test();

    ok(flush_after(|| {
        let contact_factory = contact_factory::<C>().after_persist(
            Arc::new(|contact, _, _| {
                assert!(!get(contact, "getCategory").is_null());
                Ok(Value::Null)
            }),
            0,
        );

        Factory::create_many(
            C::category(),
            2,
            Attributes::Array(php_array![
                "contacts" => lazy(move || {
                    Ok(Value::Array(PhpArray::list(contact_factory.many(2)?.create(
                        Attributes::Array(php_array!["category" => Value::Null]),
                    )?)))
                }),
            ]),
        )
    }));

    assert_count(&C::contact(), 4);
    assert_count(&C::category(), 2);
}

pub fn call_many_with_zero_do_nothing<C: Case>() {
    let _test = C::test();

    ok(ok(contact_factory::<C>().many(0)).create(Attributes::default()));

    assert_count(&C::contact(), 0);
}

pub fn can_create_many_with_factory_from_data_provider_with_relationship<C: Case>() {
    // `provideCanUseFactoryInDataProviderWithRelationshipCases()`
    let factory = contact_factory::<C>();
    let _test = C::test();

    let objects = ok(ok(factory.many(2)).create(Attributes::default()));

    assert_eq!(2, objects.len());
}

pub fn it_sets_one_to_many_before_after_instantiate<C: Case>() {
    let _test = C::test();

    ok(category_factory::<C>()
        .after_instantiate(
            Arc::new(|category, _, _| {
                assert_eq!(3, items(&get(category, "getContacts")).len());
                Ok(())
            }),
            0,
        )
        .create(Attributes::Array(
            php_array!["contacts" => many(&contact_factory::<C>(), 3)],
        )));
}

pub fn is_creates_factory_in_data_provider_with_one_to_many<C: Case>() {
    // `provideIsCreatesFactoryInDataProviderWithOneToManyCases()`
    let names = Sequence::Iterable(Iterable::Array(PhpArray::list([
        Value::Array(php_array!["name" => "foo"]),
        Value::Array(php_array!["name" => "bar"]),
    ])));
    let category_factory = ok(Factory::new(
        Arc::new(CategoryFactory),
        Attributes::Array(php_array![
            "contacts" => ok(new::<ContactFactory>().sequence(names)).value(),
        ]),
    ))
    .without_persisting();
    let _test = C::test();

    let category = ok(category_factory.create_object(Attributes::default()));
    assert_eq!(2, items(&get(&category, "getContacts")).len());
}

/// `it_can_add_entity_to_many_to_one($category)`.
fn it_can_add_entity_to_many_to_one<C: Case>(category: &Object) {
    assert_eq!(0, items(&get(category, "getContacts")).len());

    let contact1 = create(
        &contact_factory::<C>(),
        php_array!["category" => Value::Object(category.clone())],
    );
    let contact2 = create(
        &contact_factory::<C>(),
        php_array!["category" => Value::Object(category.clone())],
    );

    assert_count(&C::category(), 1);

    assert_eq!(2, items(&get(category, "getContacts")).len());

    let category = Value::Object(category.clone());
    assert!(category.identical(&get(&contact1, "getCategory")));
    assert!(category.identical(&get(&contact2, "getCategory")));
}

/// The tests of a subclass of `EntityFactoryRelationshipTestCase`, over
/// its [`Case`].
macro_rules! entity_factory_relationship_tests {
    ($case:ty) => {
        use rstest::rstest;

        use $crate::integration::orm::entity_relationship::entity_factory_relationship_test_case as test_case;
        use test_case::Contacts;

        $crate::integration::orm::entity_relationship::entity_factory_relationship_test_case::tests!(
            $case;
            many_to_one,
            create_many_one_to_many_with_factory_collection,
            one_to_many_with_array_of_managed_objects,
            inverse_one_to_many_relationship,
            many_to_many_inverse,
            one_to_one_owning,
            inversed_one_to_one,
            many_to_one_unmanaged_raw_entity,
            one_to_many_with_two_relationships_same_entity,
            one_to_many_with_two_relationships_same_entity_and_adders,
            inverse_many_to_many_with_two_relationships_same_entity,
            can_use_adder_as_attributes,
            forced_one_to_many_with_doctrine_collection_type,
            disabling_persistence_cascades_to_children,
            disabling_persistence_cascades_to_children_one_to_many,
            disabling_persistence_cascades_to_children_inversed_one_to_one,
            ensure_one_to_many_relations_are_not_pre_persisted,
            assert_updates_are_implicitly_persisted,
            it_can_add_managed_entity_to_many_to_one,
            it_can_add_unmanaged_entity_to_many_to_one,
            it_uses_after_persist_with_many_to_many,
            it_uses_after_persist_with_one_to_many,
            it_uses_after_persist_with_many_to_one,
            it_uses_after_persist_with_one_to_one,
            it_uses_after_persist_with_inversed_one_to_one,
            can_call_create_in_after_persist_callback,
            can_use_nested_after_persist_callback,
            can_call_create_in_nested_after_persist_callback,
            inverse_one_to_one_with_flush_in_before_instantiate,
            inverse_one_to_one_with_lazy_flush,
            after_instantiate_flushing_using_current_object_in_relationship_many_to_one,
            after_instantiate_flushing_using_current_object_in_relationship_multiple_many_to_one,
            after_instantiate_flushing_using_current_object_in_relationship_one_to_many,
            after_instantiate_flushing_using_current_object_in_relationship_one_to_one,
            find_or_create_used_in_many_actually_create_only_one_object,
            ensure_inverse_one_to_many_is_hydrated_before_persisting_in_flush_after,
            call_many_with_zero_do_nothing,
            can_create_many_with_factory_from_data_provider_with_relationship,
            it_sets_one_to_many_before_after_instantiate,
            is_creates_factory_in_data_provider_with_one_to_many,
        );

        /// `provideOneToManyCases()`.
        #[rstest]
        #[case::factory_collection(Contacts::FactoryCollection)]
        #[case::array_of_factories(Contacts::ArrayOfFactories)]
        fn one_to_many(#[case] contacts: Contacts) {
            test_case::one_to_many::<$case>(contacts);
        }

        /// `provideManyToManyOwningCases()`.
        #[rstest]
        #[case::factory_collection(Contacts::FactoryCollection)]
        #[case::array_of_factories(Contacts::ArrayOfFactories)]
        fn many_to_many_owning(#[case] contacts: Contacts) {
            test_case::many_to_many_owning::<$case>(contacts);
        }
    };
}

/// One `#[test]` for each test without a data provider.
macro_rules! tests {
    ($case:ty; $($name:ident),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                test_case::$name::<$case>();
            }
        )*
    };
}

pub(crate) use entity_factory_relationship_tests;
pub(crate) use tests;

//! The factories of the fixtures: each PHP factory class is a
//! [`FactoryDefinition`].
//!
//! Upstream: zenstruck/foundry tests/Fixture/Factories/ArrayFactory.php tests/Fixture/Factories/Object1Factory.php tests/Fixture/Factories/Object2Factory.php tests/Fixture/Factories/SimpleObjectFactory.php tests/Fixture/Factories/GenericModelFactory.php tests/Fixture/Factories/Entity/GenericEntityFactory.php tests/Fixture/Factories/Entity/GenericProxyEntityFactory.php tests/Fixture/Factories/GenericProxyModelFactory.php tests/Fixture/Factories/Entity/EmptyConstructorFactory.php tests/Fixture/Factories/Entity/Address/AddressFactory.php tests/Fixture/Factories/Entity/Category/CategoryFactory.php tests/Fixture/Factories/Entity/Contact/ContactFactory.php tests/Fixture/Factories/Entity/Contact/ChildContactFactory.php tests/Fixture/Factories/Entity/Tag/TagFactory.php tests/Fixture/Factories/WithHooksInInitializeFactory.php

#![expect(
    clippy::disallowed_types,
    reason = "hooks are shared by a factory's clones (Arc)"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_zenstruck_foundry::factory::{
    Attributes, Factory, FactoryDefinition, FactoryKind, FactoryMethod,
};
use php2rs_zenstruck_foundry::object::instantiator::Parameter;

use super::classes::{
    ADDRESS, CATEGORY, CHILD_CONTACT, CONTACT, GENERIC_ENTITY, OBJECT1, OBJECT2, SIMPLE_OBJECT,
    TAG, WITH_UNIQUE_COLUMN,
};
use super::{call, new, s, text};

/// `...\Factories\ArrayFactory`.
#[derive(Debug, Default)]
pub struct ArrayFactory {
    /// `?UrlGeneratorInterface $router`.
    pub router: Option<Value>,
}

impl FactoryDefinition for ArrayFactory {
    fn factory_class(&self) -> &'static str {
        "Zenstruck\\Foundry\\Tests\\Fixture\\Factories\\ArrayFactory"
    }

    fn kind(&self) -> FactoryKind {
        FactoryKind::Array
    }

    fn class(&self) -> &'static str {
        ""
    }

    fn defaults(&self) -> Result<Attributes, Thrown> {
        let fake = Factory::faker()?
            .random_element(&["value"])
            .map_or(Value::Null, Value::from);
        Ok(Attributes::Array(php_array![
            "router" => self.router.is_some(),
            "default1" => "default value 1",
            "default2" => "default value 2",
            "fake" => fake,
        ]))
    }
}

/// `...\Factories\Object1Factory`.
#[derive(Debug, Default)]
pub struct Object1Factory {
    /// `?UrlGeneratorInterface $router`.
    pub router: Option<Value>,
}

impl FactoryDefinition for Object1Factory {
    fn factory_class(&self) -> &'static str {
        "Zenstruck\\Foundry\\Tests\\Fixture\\Factories\\Object1Factory"
    }

    fn kind(&self) -> FactoryKind {
        FactoryKind::Object
    }

    fn class(&self) -> &'static str {
        OBJECT1
    }

    fn defaults(&self) -> Result<Attributes, Thrown> {
        Ok(Attributes::Array(php_array![
            "prop1" => if self.router.is_some() { "router" } else { "value1" },
        ]))
    }
}

/// `...\Factories\Object2Factory`.
#[derive(Debug, Default)]
pub struct Object2Factory;

impl FactoryDefinition for Object2Factory {
    fn factory_class(&self) -> &'static str {
        "Zenstruck\\Foundry\\Tests\\Fixture\\Factories\\Object2Factory"
    }

    fn kind(&self) -> FactoryKind {
        FactoryKind::Object
    }

    fn class(&self) -> &'static str {
        OBJECT2
    }

    fn defaults(&self) -> Result<Attributes, Thrown> {
        Ok(Attributes::Array(php_array![
            "object" => new::<Object1Factory>().value(),
        ]))
    }
}

/// `...\Factories\SimpleObjectFactory`.
#[derive(Debug, Default)]
pub struct SimpleObjectFactory;

impl FactoryDefinition for SimpleObjectFactory {
    fn factory_class(&self) -> &'static str {
        "Zenstruck\\Foundry\\Tests\\Fixture\\Factories\\SimpleObjectFactory"
    }

    fn kind(&self) -> FactoryKind {
        FactoryKind::Object
    }

    fn class(&self) -> &'static str {
        SIMPLE_OBJECT
    }

    fn defaults(&self) -> Result<Attributes, Thrown> {
        Ok(Attributes::Array(php_array![
            "prop1" => Factory::faker()?.word(),
        ]))
    }

    fn methods(&self) -> Vec<FactoryMethod> {
        vec![FactoryMethod::new(
            "withProps",
            vec![
                Parameter::required("prop1"),
                Parameter::optional("prop2", Value::Null),
            ],
            |factory, arguments| {
                let mut attributes = PhpArray::new();
                attributes.insert("prop1", arguments.first().cloned().unwrap_or_default());
                attributes.insert("prop2", arguments.get(1).cloned().unwrap_or_default());
                Ok(factory.with(Attributes::Array(attributes)).value())
            },
        )]
    }
}

/// `...\Factories\Entity\GenericEntityFactory` (with what it inherits
/// from `GenericModelFactory`).
#[derive(Debug, Default)]
pub struct GenericEntityFactory;

impl FactoryDefinition for GenericEntityFactory {
    fn factory_class(&self) -> &'static str {
        "Zenstruck\\Foundry\\Tests\\Fixture\\Factories\\Entity\\GenericEntityFactory"
    }

    fn kind(&self) -> FactoryKind {
        FactoryKind::PersistentObject
    }

    fn class(&self) -> &'static str {
        GENERIC_ENTITY
    }

    fn defaults(&self) -> Result<Attributes, Thrown> {
        Ok(Attributes::Array(php_array!["prop1" => "default1"]))
    }
}

/// `...\Factories\Entity\GenericProxyEntityFactory` (with what it
/// inherits from `GenericProxyModelFactory`).
#[derive(Debug, Default)]
pub struct GenericProxyEntityFactory;

impl FactoryDefinition for GenericProxyEntityFactory {
    fn factory_class(&self) -> &'static str {
        "Zenstruck\\Foundry\\Tests\\Fixture\\Factories\\Entity\\GenericProxyEntityFactory"
    }

    fn kind(&self) -> FactoryKind {
        FactoryKind::PersistentObject
    }

    fn class(&self) -> &'static str {
        GENERIC_ENTITY
    }

    fn is_proxy_factory(&self) -> bool {
        true
    }

    fn defaults(&self) -> Result<Attributes, Thrown> {
        Ok(Attributes::Array(php_array!["prop1" => "default1"]))
    }
}

/// `...\Factories\Entity\EmptyConstructorFactory`.
#[derive(Debug, Default)]
pub struct EmptyConstructorFactory;

impl FactoryDefinition for EmptyConstructorFactory {
    fn factory_class(&self) -> &'static str {
        "Zenstruck\\Foundry\\Tests\\Fixture\\Factories\\Entity\\EmptyConstructorFactory"
    }

    fn kind(&self) -> FactoryKind {
        FactoryKind::PersistentObject
    }

    fn class(&self) -> &'static str {
        GENERIC_ENTITY
    }

    fn defaults(&self) -> Result<Attributes, Thrown> {
        Ok(Attributes::Array(php_array!["prop1" => "default1"]))
    }
}

/// `...\Factories\Entity\Address\AddressFactory`.
#[derive(Debug, Default)]
pub struct AddressFactory;

impl FactoryDefinition for AddressFactory {
    fn factory_class(&self) -> &'static str {
        "Zenstruck\\Foundry\\Tests\\Fixture\\Factories\\Entity\\Address\\AddressFactory"
    }

    fn kind(&self) -> FactoryKind {
        FactoryKind::PersistentObject
    }

    fn class(&self) -> &'static str {
        ADDRESS
    }

    fn defaults(&self) -> Result<Attributes, Thrown> {
        Ok(Attributes::Array(
            php_array!["city" => Factory::faker()?.city()],
        ))
    }
}

/// `...\Factories\Entity\Category\CategoryFactory`.
#[derive(Debug, Default)]
pub struct CategoryFactory;

impl FactoryDefinition for CategoryFactory {
    fn factory_class(&self) -> &'static str {
        "Zenstruck\\Foundry\\Tests\\Fixture\\Factories\\Entity\\Category\\CategoryFactory"
    }

    fn kind(&self) -> FactoryKind {
        FactoryKind::PersistentObject
    }

    fn class(&self) -> &'static str {
        CATEGORY
    }

    fn defaults(&self) -> Result<Attributes, Thrown> {
        Ok(Attributes::Array(
            php_array!["name" => Factory::faker()?.word()],
        ))
    }
}

/// `...\Factories\Entity\Contact\ContactFactory`.
#[derive(Debug, Default)]
pub struct ContactFactory;

impl FactoryDefinition for ContactFactory {
    fn factory_class(&self) -> &'static str {
        "Zenstruck\\Foundry\\Tests\\Fixture\\Factories\\Entity\\Contact\\ContactFactory"
    }

    fn kind(&self) -> FactoryKind {
        FactoryKind::PersistentObject
    }

    fn class(&self) -> &'static str {
        CONTACT
    }

    fn defaults(&self) -> Result<Attributes, Thrown> {
        Ok(Attributes::Array(php_array![
            "name" => Factory::faker()?.word(),
            "address" => new::<AddressFactory>().value(),
            "category" => new::<CategoryFactory>().value(),
        ]))
    }
}

impl CategoryFactory {
    /// `noRandom()`.
    pub fn no_random(factory: &Factory) -> Factory {
        factory.with(Attributes::Array(php_array!["name" => "some name"]))
    }
}

/// `...\Factories\Entity\Contact\ChildContactFactory` (with what it
/// inherits from `ContactFactory`).
#[derive(Debug, Default)]
pub struct ChildContactFactory;

impl FactoryDefinition for ChildContactFactory {
    fn factory_class(&self) -> &'static str {
        "Zenstruck\\Foundry\\Tests\\Fixture\\Factories\\Entity\\Contact\\ChildContactFactory"
    }

    fn kind(&self) -> FactoryKind {
        FactoryKind::PersistentObject
    }

    fn class(&self) -> &'static str {
        CHILD_CONTACT
    }

    fn defaults(&self) -> Result<Attributes, Thrown> {
        ContactFactory.defaults()
    }
}

/// `...\Factories\Entity\Tag\TagFactory`.
#[derive(Debug, Default)]
pub struct TagFactory;

impl FactoryDefinition for TagFactory {
    fn factory_class(&self) -> &'static str {
        "Zenstruck\\Foundry\\Tests\\Fixture\\Factories\\Entity\\Tag\\TagFactory"
    }

    fn kind(&self) -> FactoryKind {
        FactoryKind::PersistentObject
    }

    fn class(&self) -> &'static str {
        TAG
    }

    fn defaults(&self) -> Result<Attributes, Thrown> {
        Ok(Attributes::Array(
            php_array!["name" => Factory::faker()?.word()],
        ))
    }
}

/// `...\Factories\Entity\Address\WithHooksInInitializeFactory`.
#[derive(Debug, Default)]
pub struct WithHooksInInitializeFactory;

impl FactoryDefinition for WithHooksInInitializeFactory {
    fn factory_class(&self) -> &'static str {
        "Zenstruck\\Foundry\\Tests\\Fixture\\Factories\\Entity\\Address\\WithHooksInInitializeFactory"
    }

    fn kind(&self) -> FactoryKind {
        FactoryKind::PersistentObject
    }

    fn class(&self) -> &'static str {
        ADDRESS
    }

    fn defaults(&self) -> Result<Attributes, Thrown> {
        Ok(Attributes::Array(
            php_array!["city" => Factory::faker()?.city()],
        ))
    }

    fn initialize(&self, factory: Factory) -> Result<Factory, Thrown> {
        Ok(factory
            .before_instantiate(
                Arc::new(|mut parameters, _class, factory| {
                    if !factory.is_persisting()? {
                        parameters.insert("city", Value::from("beforeInstantiate"));
                    }

                    Ok(parameters)
                }),
                0,
            )
            .after_instantiate(
                Arc::new(|object, _parameters, factory| {
                    if !factory.is_persisting()? {
                        let city = text(&call(object, "getCity", &[]));
                        call(
                            object,
                            "setCity",
                            &[s(&format!("{city} - afterInstantiate"))],
                        );
                    }
                    Ok(())
                }),
                0,
            ))
    }
}

/// `...\Factories\Entity\WithUniqueColumn\WithUniqueColumnFactory`.
#[derive(Debug, Default)]
pub struct WithUniqueColumnFactory;

impl FactoryDefinition for WithUniqueColumnFactory {
    fn factory_class(&self) -> &'static str {
        "Zenstruck\\Foundry\\Tests\\Fixture\\Factories\\Entity\\WithUniqueColumn\\WithUniqueColumnFactory"
    }

    fn kind(&self) -> FactoryKind {
        FactoryKind::PersistentObject
    }

    fn class(&self) -> &'static str {
        WITH_UNIQUE_COLUMN
    }

    fn defaults(&self) -> Result<Attributes, Thrown> {
        Ok(Attributes::Array(
            php_array!["uniqueCol" => Factory::faker()?.uuid()],
        ))
    }
}

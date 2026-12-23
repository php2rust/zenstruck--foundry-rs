//! Port of `FactoryClassMap`: the application's factories, with the class
//! of the objects each makes.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/FactoryClassMap.php

#![expect(
    clippy::disallowed_types,
    reason = "factory services are shared by the container and the map (Arc), as PHP shares objects"
)]

use std::sync::{Arc, Mutex, MutexGuard};

use php_value::Thrown;

use super::exception::factory_class_already_exist;
use crate::factory::FactoryDefinition;
use crate::poison::ignore_poison;

/// `Zenstruck\Foundry\Maker\Factory\FactoryClassMap`.
#[derive(Debug, Default)]
pub struct FactoryClassMap {
    /// Factory classes with their object class, in order.
    classes_with_factories: Mutex<Vec<(String, String)>>,
}

impl FactoryClassMap {
    /// `FactoryClassMap::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\Maker\\Factory\\FactoryClassMap";

    /// `new FactoryClassMap($factories)`: each object class with its first
    /// factory.
    #[must_use]
    pub fn new(factories: &[Arc<dyn FactoryDefinition>]) -> Self {
        let mut classes_with_factories: Vec<(String, String)> = Vec::new();
        for factory in factories.iter().filter(|factory| factory.kind().is_object()) {
            let known = classes_with_factories
                .iter()
                .any(|(_, class)| class == factory.class());
            if !known {
                classes_with_factories
                    .push((factory.factory_class().to_owned(), factory.class().to_owned()));
            }
        }
        Self {
            classes_with_factories: Mutex::new(classes_with_factories),
        }
    }

    fn classes_with_factories(&self) -> MutexGuard<'_, Vec<(String, String)>> {
        self.classes_with_factories
            .lock()
            .unwrap_or_else(ignore_poison)
    }

    /// `classHasFactory($class)`.
    #[must_use]
    pub fn class_has_factory(&self, class: &str) -> bool {
        self.get_factory_for_class(class).is_some()
    }

    /// `getFactoryForClass($class)`.
    #[must_use]
    pub fn get_factory_for_class(&self, class: &str) -> Option<String> {
        // array_flip(): the last factory of a class
        self.classes_with_factories()
            .iter()
            .rev()
            .find(|(_, object_class)| object_class == class)
            .map(|(factory_class, _)| factory_class.clone())
    }

    /// `addFactoryForClass($factoryClass, $class)`.
    ///
    /// # Errors
    ///
    /// A `FactoryClassAlreadyExistException` for a factory class of the map.
    pub fn add_factory_for_class(&self, factory_class: &str, class: &str) -> Result<(), Thrown> {
        let mut classes_with_factories = self.classes_with_factories();
        if classes_with_factories
            .iter()
            .any(|(known, _)| known == factory_class)
        {
            drop(classes_with_factories);
            return Err(factory_class_already_exist(factory_class));
        }

        classes_with_factories.push((factory_class.to_owned(), class.to_owned()));
        drop(classes_with_factories);
        Ok(())
    }

    /// `factoryClassExists($factoryClass)`.
    #[must_use]
    pub fn factory_class_exists(&self, factory_class: &str) -> bool {
        self.classes_with_factories()
            .iter()
            .any(|(known, _)| known == factory_class)
    }
}

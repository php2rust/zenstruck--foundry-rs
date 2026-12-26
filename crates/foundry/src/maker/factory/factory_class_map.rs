//! Port of `FactoryClassMap`, with `FactoryClassAlreadyExistException`.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/FactoryClassMap.php src/Maker/Factory/Exception/FactoryClassAlreadyExistException.php

#![expect(
    clippy::disallowed_types,
    reason = "the factories are shared services (Arc), as PHP shares objects"
)]

use std::sync::{Arc, Mutex, MutexGuard};

use php2rs_compatibility_tools::value::Thrown;

use crate::factory::FactoryDefinition;
use crate::poison::ignore_poison;

/// `FactoryClassAlreadyExistException::class`.
pub const FACTORY_CLASS_ALREADY_EXIST_EXCEPTION: &str =
    "Zenstruck\\Foundry\\Maker\\Factory\\Exception\\FactoryClassAlreadyExistException";

/// `Zenstruck\Foundry\Maker\Factory\FactoryClassMap`.
#[derive(Debug)]
pub struct FactoryClassMap {
    /// The factory classes with their object classes.
    classes_with_factories: Mutex<Vec<(String, String)>>,
}

impl FactoryClassMap {
    /// `FactoryClassMap::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\Maker\\Factory\\FactoryClassMap";

    /// `new FactoryClassMap($factories)`: the first object factory of
    /// each class.
    #[must_use]
    pub fn new(factories: &[Arc<dyn FactoryDefinition>]) -> Self {
        let mut classes: Vec<(String, String)> = Vec::new();
        for factory in factories.iter().filter(|f| f.kind().is_object()) {
            if !classes.iter().any(|(_, class)| class == factory.class()) {
                classes.push((
                    factory.factory_class().to_owned(),
                    factory.class().to_owned(),
                ));
            }
        }
        Self {
            classes_with_factories: Mutex::new(classes),
        }
    }

    fn classes(&self) -> MutexGuard<'_, Vec<(String, String)>> {
        self.classes_with_factories
            .lock()
            .unwrap_or_else(ignore_poison)
    }

    /// `classHasFactory($class)`.
    #[must_use]
    pub fn class_has_factory(&self, class: &str) -> bool {
        self.classes().iter().any(|(_, known)| known == class)
    }

    /// `getFactoryForClass($class)`.
    #[must_use]
    pub fn get_factory_for_class(&self, class: &str) -> Option<String> {
        self.classes()
            .iter()
            .rfind(|(_, known)| known == class)
            .map(|(factory, _)| factory.clone())
    }

    /// `addFactoryForClass($factoryClass, $class)`.
    ///
    /// # Errors
    ///
    /// A `FactoryClassAlreadyExistException`.
    pub fn add_factory_for_class(&self, factory_class: &str, class: &str) -> Result<(), Thrown> {
        let mut classes = self.classes();
        if classes.iter().any(|(known, _)| known == factory_class) {
            return Err(Thrown::new(
                FACTORY_CLASS_ALREADY_EXIST_EXCEPTION,
                format!("Factory \"{factory_class}\" already exists."),
                0,
            ));
        }

        classes.push((factory_class.to_owned(), class.to_owned()));
        drop(classes);
        Ok(())
    }

    /// `factoryClassExists($factoryClass)`.
    #[must_use]
    pub fn factory_class_exists(&self, factory_class: &str) -> bool {
        self.classes()
            .iter()
            .any(|(known, _)| known == factory_class)
    }
}

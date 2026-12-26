//! Port of `AnonymousFactoryGenerator`: the factory class of a class,
//! whose `defaults()` are empty.
//!
//! PHP `eval()`s a class `FoundryAnonymous<Factory>_<Class>`; here it is
//! an [`AnonymousFactory`] definition with that name.
//!
//! Upstream: zenstruck/foundry src/AnonymousFactoryGenerator.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown};

use crate::factory::{Attributes, FactoryDefinition, FactoryKind};

/// The factory class that `AnonymousFactoryGenerator::create()` makes.
#[derive(Debug, Clone)]
pub struct AnonymousFactory {
    factory_class: String,
    kind: FactoryKind,
    class: String,
}

impl AnonymousFactory {
    /// `AnonymousFactoryGenerator::create($class, $factoryClass)`, for
    /// `ObjectFactory` or `PersistentObjectFactory` (`kind`).
    #[must_use]
    pub fn new(class: &str, kind: FactoryKind) -> Self {
        let short_name = match kind {
            FactoryKind::Array => "ArrayFactory",
            FactoryKind::Object => "ObjectFactory",
            FactoryKind::PersistentObject => "PersistentObjectFactory",
        };
        let name = format!("FoundryAnonymous{short_name}_{}", class.replace('\\', ""));
        // sanitize for anonymous classes: preg_replace('/\W/', '', ...)
        let factory_class = name
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        Self {
            factory_class,
            kind,
            class: class.to_owned(),
        }
    }
}

impl FactoryDefinition for AnonymousFactory {
    fn factory_class(&self) -> &str {
        &self.factory_class
    }

    fn kind(&self) -> FactoryKind {
        self.kind
    }

    fn class(&self) -> &str {
        &self.class
    }

    fn defaults(&self) -> Result<Attributes, Thrown> {
        Ok(Attributes::Array(PhpArray::new()))
    }
}

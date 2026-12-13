//! Port of `FactoryCollection`: several objects of one factory.
//!
//! Not ported: ranges, sequences (`sequence()`, `distribute()`),
//! `reuse()`, `applyStateMethod()` and `memoize()`.
//!
//! Upstream: zenstruck/foundry src/FactoryCollection.php

use php_value::{Object, PhpArray, Thrown, php_array};

use super::persist_mode::PersistMode;
use super::persistent_object_factory::{Attributes, PersistentObjectFactory};
use crate::configuration::Configuration;

/// `$items`: what the collection makes its factories from.
#[derive(Debug, Clone)]
enum Items {
    /// The attributes of each object.
    Attributes(Vec<Attributes>),
    /// The factories themselves.
    Factories(Vec<PersistentObjectFactory>),
}

/// `Zenstruck\Foundry\FactoryCollection`.
#[derive(Debug, Clone)]
pub struct FactoryCollection {
    /// `$factory`.
    pub factory: PersistentObjectFactory,
    items: Items,
    persist_mode: PersistMode,
    is_root_factory: bool,
}

impl FactoryCollection {
    fn new(factory: PersistentObjectFactory, items: Items) -> Result<Self, Thrown> {
        let persist_mode = factory.persist_mode()?;
        Ok(Self {
            factory,
            items,
            persist_mode,
            is_root_factory: true,
        })
    }

    /// `withPersistMode($persistMode)`.
    #[must_use]
    pub fn with_persist_mode(&self, persist_mode: PersistMode) -> Self {
        let mut clone = self.clone();
        clone.persist_mode = persist_mode;
        clone
    }

    /// `notRootFactory()`.
    #[must_use]
    pub fn not_root_factory(&self) -> Self {
        let mut clone = self.clone();
        clone.is_root_factory = false;
        clone
    }

    /// `FactoryCollection::accepts($potentialFactories)`: a non-empty list
    /// of factories of one class.
    #[must_use]
    pub fn accepts(potential_factories: &PhpArray) -> bool {
        if potential_factories.is_empty() || !potential_factories.is_list() {
            return false;
        }

        let Some(first) = potential_factories
            .values()
            .next()
            .and_then(PersistentObjectFactory::of)
        else {
            return false;
        };

        potential_factories.values().all(|potential_factory| {
            PersistentObjectFactory::of(potential_factory)
                .is_some_and(|factory| factory.class() == first.class())
        })
    }

    /// `FactoryCollection::fromFactoriesList($factories)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` for factories of several classes.
    pub fn from_factories_list(factories: &PhpArray) -> Result<Self, Thrown> {
        if !Self::accepts(factories) {
            return Err(Thrown::new(
                "InvalidArgumentException",
                "All factories must be of the same type.",
                0,
            ));
        }

        let factories: Vec<PersistentObjectFactory> = factories
            .values()
            .filter_map(PersistentObjectFactory::of)
            .cloned()
            .collect();
        let first = factories[0].clone();
        Self::new(first, Items::Factories(factories))
    }

    /// `FactoryCollection::many($factory, $count)`.
    ///
    /// # Errors
    ///
    /// What booting Foundry throws (from the persist mode).
    pub fn many(factory: PersistentObjectFactory, count: usize) -> Result<Self, Thrown> {
        Self::new(
            factory,
            Items::Attributes(vec![Attributes::default(); count]),
        )
    }

    /// `create($attributes)`.
    ///
    /// # Errors
    ///
    /// What a creation throws.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "upstream's create($attributes)"
    )]
    pub fn create(&self, attributes: Attributes) -> Result<Vec<Object>, Thrown> {
        let mut factories = self.all()?;

        if Configuration::instance()?.flush_once
            && self.is_root_factory
            && self.factory.is_persisting()?
        {
            let last_factory = factories.pop();
            factories = factories
                .iter()
                .map(PersistentObjectFactory::not_root_factory)
                .collect();
            if let Some(last_factory) = last_factory {
                factories.push(last_factory);
            }
        }

        factories
            .iter()
            .map(|factory| factory.create(attributes.clone()))
            .collect()
    }

    /// `all()`.
    ///
    /// # Errors
    ///
    /// None today; PHP's items callable may throw.
    #[expect(clippy::unnecessary_wraps, reason = "PHP's items callable may throw")]
    pub fn all(&self) -> Result<Vec<PersistentObjectFactory>, Thrown> {
        let factories: Vec<PersistentObjectFactory> = match &self.items {
            Items::Factories(factories) => factories.clone(),
            Items::Attributes(items) => items
                .iter()
                .zip(1_i64..)
                .map(|(attributes, i)| {
                    self.factory
                        .with(attributes.clone())
                        .with(Attributes::Array(php_array!["__index" => i]))
                })
                .collect(),
        };

        Ok(factories
            .into_iter()
            .map(|factory| {
                let factory = if self.is_root_factory {
                    factory
                } else {
                    factory.not_root_factory()
                };
                factory.with_persist_mode(self.persist_mode)
            })
            .collect())
    }
}

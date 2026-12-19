//! Port of `RepositoryDecorator`: the repository of a class, read through
//! the persistence manager at each use (so it outlives a kernel reboot).
//!
//! `shuffle()` and `mt_rand()` are php2rust-value's (PHP's engine, per
//! thread); `random_int()` (a CSPRNG in PHP) is `rand`'s thread generator,
//! as php2rust-value has none.
//!
//! Not ported: proxy classes.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry src/Persistence/RepositoryDecorator.php

#![expect(
    clippy::disallowed_types,
    reason = "the inner repository is shared with the object manager (Arc), as PHP shares objects"
)]

use std::slice;
use std::sync::Arc;

use php_value::{Object, PhpArray, Thrown, Value, php_array, random};
use php2rust_doctrine_orm::entity_manager_interface::entity_manager_of;
use php2rust_doctrine_persistence::ObjectRepository;
use rand::Rng;

use super::persisted_objects_tracker::PersistedObjectsTracker;
use super::proxy_generator;
use super::repository_assertions::RepositoryAssertions;
use crate::configuration::Configuration;
use crate::factory::{Attributes, Factory, FactoryKind};
use crate::in_memory::in_memory_doctrine_object_repository_adapter::InMemoryDoctrineObjectRepositoryAdapter;

/// `Zenstruck\Foundry\Persistence\Exception\NotEnoughObjects`.
const NOT_ENOUGH_OBJECTS: &str = "Zenstruck\\Foundry\\Persistence\\Exception\\NotEnoughObjects";

/// `Configuration::instance()->persistedObjectsTracker?->add(...$objects)`.
fn track(objects: &[Object]) -> Result<(), Thrown> {
    if Configuration::instance()?.has_persisted_objects_tracker() {
        PersistedObjectsTracker::add(objects)?;
    }
    Ok(())
}

/// `RepositoryDecorator`: the repository of `class`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepositoryDecorator {
    class: String,
    in_memory: bool,
}

impl RepositoryDecorator {
    /// `RepositoryDecorator::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\Persistence\\RepositoryDecorator";

    /// `new RepositoryDecorator($class)`.
    #[must_use]
    pub fn new(class: impl Into<String>) -> Self {
        Self {
            class: class.into(),
            in_memory: false,
        }
    }

    /// `new RepositoryDecorator($class, $inMemory)`.
    #[must_use]
    pub const fn with_in_memory(mut self, in_memory: bool) -> Self {
        self.in_memory = in_memory;
        self
    }

    /// `assert()`.
    #[must_use]
    pub fn assert(&self) -> RepositoryAssertions {
        RepositoryAssertions::new(self.clone())
    }

    /// `first($sortBy)`.
    ///
    /// # Errors
    ///
    /// What the repository throws.
    pub fn first(&self, sort_by: &str) -> Result<Option<Object>, Thrown> {
        let order_by = php_array![sort_by => "ASC"];
        Ok(self
            .find_by(&PhpArray::new(), Some(&order_by), Some(1), None)?
            .into_iter()
            .next())
    }

    /// `firstOrFail($sortBy)`.
    ///
    /// # Errors
    ///
    /// A `RuntimeException` when no object is persisted.
    pub fn first_or_fail(&self, sort_by: &str) -> Result<Object, Thrown> {
        self.first(sort_by)?.ok_or_else(|| self.none_persisted())
    }

    /// `last($sortBy)`.
    ///
    /// # Errors
    ///
    /// What the repository throws.
    pub fn last(&self, sort_by: &str) -> Result<Option<Object>, Thrown> {
        let order_by = php_array![sort_by => "DESC"];
        Ok(self
            .find_by(&PhpArray::new(), Some(&order_by), Some(1), None)?
            .into_iter()
            .next())
    }

    /// `lastOrFail($sortBy)`.
    ///
    /// # Errors
    ///
    /// A `RuntimeException` when no object is persisted.
    pub fn last_or_fail(&self, sort_by: &str) -> Result<Object, Thrown> {
        self.last(sort_by)?.ok_or_else(|| self.none_persisted())
    }

    fn none_persisted(&self) -> Thrown {
        Thrown::new(
            "RuntimeException",
            format!("No \"{}\" objects persisted.", self.class),
            0,
        )
    }

    /// `find($id)`: an array that is empty or not a list is criteria.
    ///
    /// # Errors
    ///
    /// What the repository throws.
    pub fn find(&self, id: &Value) -> Result<Option<Object>, Thrown> {
        if let Value::Array(criteria) = id
            && (criteria.is_empty() || !criteria.is_list())
        {
            return self.find_one_by(criteria);
        }
        proxy_generator::unwrap(id)?;
        let object = self.inner()?.find(id)?;

        if let Some(object) = &object {
            track(slice::from_ref(object))?;
        }

        Ok(object)
    }

    /// `findOrFail($id)`.
    ///
    /// # Errors
    ///
    /// A `RuntimeException` when no object is found.
    pub fn find_or_fail(&self, id: &Value) -> Result<Object, Thrown> {
        self.find(id)?.ok_or_else(|| {
            Thrown::new(
                "RuntimeException",
                format!(
                    "No \"{}\" object found for \"{}\".",
                    self.class,
                    id.debug_type()
                ),
                0,
            )
        })
    }

    /// `findAll()`.
    ///
    /// # Errors
    ///
    /// What the repository throws.
    pub fn find_all(&self) -> Result<Vec<Object>, Thrown> {
        self.find_by(&PhpArray::new(), None, None, None)
    }

    /// `findBy($criteria, $orderBy, $limit, $offset)`.
    ///
    /// # Errors
    ///
    /// What the repository or a factory of the criteria throws.
    pub fn find_by(
        &self,
        criteria: &PhpArray,
        order_by: Option<&PhpArray>,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> Result<Vec<Object>, Thrown> {
        let criteria = self.normalize(criteria)?;
        let objects = self.inner()?.find_by(&criteria, order_by, limit, offset)?;
        track(&objects)?;

        Ok(objects)
    }

    /// `findOneBy($criteria)`.
    ///
    /// # Errors
    ///
    /// What the repository throws.
    pub fn find_one_by(&self, criteria: &PhpArray) -> Result<Option<Object>, Thrown> {
        Ok(self
            .find_by(criteria, None, Some(1), None)?
            .into_iter()
            .next())
    }

    /// `getClassName()`.
    #[must_use]
    pub fn get_class_name(&self) -> &str {
        &self.class
    }

    /// `count($criteria)`.
    ///
    /// # Errors
    ///
    /// What the repository throws.
    pub fn count(&self, criteria: &PhpArray) -> Result<usize, Thrown> {
        if self.in_memory {
            return Ok(self.inner()?.find_by(criteria, None, None, None)?.len());
        }

        let om = Configuration::instance()?
            .persistence()?
            .object_manager_for(&self.class)?;
        // The repositories of an entity manager are `EntityRepository`s.
        if let Some(em) = entity_manager_of(om) {
            // use query to avoid loading all entities
            let count = em
                .get_repository(&self.class)?
                .count_now(&self.normalize(criteria)?)?;
            return Ok(usize::try_from(count).unwrap_or_default());
        }

        Ok(self.inner()?.find_by(criteria, None, None, None)?.len())
    }

    /// `truncate()`.
    ///
    /// # Errors
    ///
    /// What the persistence manager throws.
    pub fn truncate(&self) -> Result<(), Thrown> {
        Configuration::instance()?
            .persistence()?
            .truncate(&self.class)
    }

    /// `random($criteria)`.
    ///
    /// # Errors
    ///
    /// `NotEnoughObjects` when none matches.
    pub fn random(&self, criteria: &PhpArray) -> Result<Object, Thrown> {
        let count = self.count(criteria)?;
        let mut offset = 0;

        if count == 0 {
            return Err(self.not_enough_objects(1, 0));
        }

        if count > 1 {
            offset = rand::thread_rng().gen_range(0..count);
        }

        self.find_by(
            criteria,
            None,
            Some(1),
            Some(i64::try_from(offset).unwrap_or(i64::MAX)),
        )?
        .into_iter()
        .next()
        .ok_or_else(|| self.not_enough_objects(1, 0))
    }

    /// `randomSet($count, $criteria)`.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` for a count below 1, `NotEnoughObjects`.
    pub fn random_set(&self, count: i64, criteria: &PhpArray) -> Result<Vec<Object>, Thrown> {
        if count < 1 {
            return Err(Thrown::new(
                "InvalidArgumentException",
                format!("$number must be positive ({count} given)."),
                0,
            ));
        }
        self.random_range(count, count, criteria)
    }

    /// `randomRange($min, $max, $criteria)`.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` for a wrong range, `NotEnoughObjects`.
    pub fn random_range(
        &self,
        min: i64,
        max: i64,
        criteria: &PhpArray,
    ) -> Result<Vec<Object>, Thrown> {
        if min < 0 {
            return Err(Thrown::new(
                "InvalidArgumentException",
                format!("$min must be positive ({min} given)."),
                0,
            ));
        }
        if max < min {
            return Err(Thrown::new(
                "InvalidArgumentException",
                format!("$max ({max}) cannot be less than $min ({min})."),
                0,
            ));
        }

        let mut all = self.find_by(criteria, None, None, None)?;
        random::shuffle(&mut all);

        let available = i64::try_from(all.len()).unwrap_or(i64::MAX);
        if available < max {
            return Err(self.not_enough_objects(max, available));
        }

        let length = random::mt_rand_range(min, max)
            .map_err(|message| Thrown::new("ValueError", message, 0))?;
        all.truncate(usize::try_from(length).unwrap_or(0));
        Ok(all)
    }

    fn not_enough_objects(&self, expected: i64, persisted: i64) -> Thrown {
        Thrown::new(
            NOT_ENOUGH_OBJECTS,
            format!(
                "At least {expected} \"{}\" object(s) must have been persisted ({persisted} persisted).",
                self.class
            ),
            0,
        )
    }

    /// `getIterator()`: the objects of the inner repository when it is
    /// iterable (an ORM `EntityRepository` is not), else `findAll()`.
    ///
    /// # Errors
    ///
    /// What the repository throws.
    pub fn get_iterator(&self) -> Result<Vec<Object>, Thrown> {
        self.find_all()
    }

    /// `inner()`: the repository of the class, from the configuration of
    /// the current test.
    ///
    /// # Errors
    ///
    /// `PersistenceNotAvailable`, `NoPersistenceStrategy`, or what
    /// Doctrine or an in-memory repository throws.
    pub fn inner(&self) -> Result<Arc<dyn ObjectRepository>, Thrown> {
        if self.in_memory {
            return Ok(Arc::new(InMemoryDoctrineObjectRepositoryAdapter::new(
                &self.class,
            )?));
        }

        Configuration::instance()?
            .persistence()?
            .repository_for(&self.class)
    }
}

impl RepositoryDecorator {
    /// `normalize($criteria)`: the factories of the criteria are created
    /// (without persisting a persistent object factory), the embeddables
    /// expanded to their fields (`"{$key}.{$subKey}"`).
    fn normalize(&self, criteria: &PhpArray) -> Result<PhpArray, Thrown> {
        let mut normalized = PhpArray::new();
        for (key, value) in criteria.iter() {
            let value = match Factory::of(value) {
                Some(factory) if factory.kind() == FactoryKind::PersistentObject => {
                    factory.without_persisting().create(Attributes::default())?
                }
                Some(factory) => factory.create(Attributes::default())?,
                None => value.clone(),
            };

            let embeddable_props = match &value {
                Value::Object(object) => Configuration::instance()?
                    .persistence()?
                    .embeddable_properties_for(object, self.get_class_name())?,
                _ => None,
            };
            // embeddables should not be expanded in memory
            let Some(embeddable_props) = embeddable_props.filter(|_| !self.in_memory) else {
                normalized.insert(key.clone(), value);
                continue;
            };

            // expand embeddables
            let key = String::from_utf8_lossy(&key.bytes()).into_owned();
            for (sub_key, sub_value) in embeddable_props.iter() {
                let sub_key = String::from_utf8_lossy(&sub_key.bytes()).into_owned();
                normalized.insert(format!("{key}.{sub_key}").as_str(), sub_value.clone());
            }
        }
        Ok(normalized)
    }
}

//! Port of `InMemoryDoctrineObjectRepositoryAdapter`: an "in memory"
//! repository as a Doctrine `ObjectRepository`.
//!
//! Upstream: zenstruck/foundry src/InMemory/InMemoryDoctrineObjectRepositoryAdapter.php

#![expect(
    clippy::disallowed_types,
    reason = "a repository is shared by the container and the registry (Arc), as PHP shares objects"
)]

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value, ops};
use php2rs_doctrine_persistence::ObjectRepository;

use super::in_memory_repository::InMemoryRepository;
use crate::configuration::Configuration;
use crate::exception::logic;
use crate::functions::get;

/// `Zenstruck\Foundry\InMemory\InMemoryDoctrineObjectRepositoryAdapter`.
pub struct InMemoryDoctrineObjectRepositoryAdapter {
    class: String,
    inner_in_memory_repo: Arc<dyn InMemoryRepository>,
}

impl fmt::Debug for InMemoryDoctrineObjectRepositoryAdapter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("InMemoryDoctrineObjectRepositoryAdapter")
            .field("class", &self.class)
            .finish_non_exhaustive()
    }
}

impl InMemoryDoctrineObjectRepositoryAdapter {
    /// `new InMemoryDoctrineObjectRepositoryAdapter($class)`.
    ///
    /// # Errors
    ///
    /// A `LogicException` when "in memory" is not enabled.
    pub fn new(class: impl Into<String>) -> Result<Self, Thrown> {
        let class = class.into();
        let configuration = Configuration::instance()?;
        let registry = configuration
            .in_memory_repository_registry()
            .filter(|_| configuration.is_in_memory_enabled())
            .ok_or_else(|| logic("In-memory repositories are not enabled."))?;
        let inner_in_memory_repo = registry.get(&class)?;
        Ok(Self {
            class,
            inner_in_memory_repo,
        })
    }
}

impl ObjectRepository for InMemoryDoctrineObjectRepositoryAdapter {
    fn find(&self, _id: &Value) -> Result<Option<Object>, Thrown> {
        Err(Thrown::new(
            "BadMethodCallException",
            "find() is not supported in in-memory repositories. Use findBy() instead.",
            0,
        ))
    }

    fn find_all(&self) -> Result<Vec<Object>, Thrown> {
        Ok(self.inner_in_memory_repo.all())
    }

    fn find_by(
        &self,
        criteria: &PhpArray,
        order_by: Option<&PhpArray>,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> Result<Vec<Object>, Thrown> {
        let mut results = Vec::new();
        for object in self.inner_in_memory_repo.all() {
            if matches(&object, criteria)? {
                results.push(object);
            }
        }

        if let Some(order_by) = order_by
            && let Some((field, direction)) = order_by.iter().next()
        {
            if order_by.len() > 1 {
                return Err(Thrown::new(
                    "InvalidArgumentException",
                    "Order by multiple fields is not supported.",
                    0,
                ));
            }

            let field = String::from_utf8_lossy(&field.bytes()).into_owned();
            let ascending = direction
                .to_php_string()
                .is_some_and(|direction| direction.to_string_lossy().eq_ignore_ascii_case("asc"));
            results = sort(results, &field, ascending)?;
        }

        if let Some(offset) = offset {
            results = slice(results, offset, None);
        }

        if let Some(limit) = limit {
            results = slice(results, 0, Some(limit));
        }

        Ok(results)
    }

    fn find_one_by(&self, criteria: &PhpArray) -> Result<Option<Object>, Thrown> {
        Ok(self
            .find_by(criteria, None, Some(1), None)?
            .into_iter()
            .next())
    }

    fn get_class_name(&self) -> String {
        self.class.clone()
    }
}

/// Whether each property of the criteria is identical.
fn matches(object: &Object, criteria: &PhpArray) -> Result<bool, Thrown> {
    for (key, criterion) in criteria.iter() {
        if !get(object, &String::from_utf8_lossy(&key.bytes()))?.identical(criterion) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `usort()` by a property with `<=>`. The insertion is stable, and
/// cannot panic for values that have no order between them.
fn sort(objects: Vec<Object>, field: &str, ascending: bool) -> Result<Vec<Object>, Thrown> {
    if objects.len() < 2 {
        return Ok(objects);
    }

    let mut sorted: Vec<(Value, Object)> = Vec::with_capacity(objects.len());
    for object in objects {
        let value = get(&object, field)?;
        let index = sorted.partition_point(|(known, _)| {
            if ascending {
                ops::compare(known, &value).is_le()
            } else {
                ops::compare(&value, known).is_le()
            }
        });
        sorted.insert(index, (value, object));
    }
    Ok(sorted.into_iter().map(|(_, object)| object).collect())
}

/// `array_slice($objects, $offset, $length)`: a negative number counts
/// from the end.
fn slice(mut objects: Vec<Object>, offset: i64, length: Option<i64>) -> Vec<Object> {
    let from_end = |count: usize, number: i64| {
        usize::try_from(number.unsigned_abs()).map_or(0, |number| count.saturating_sub(number))
    };
    let start = usize::try_from(offset)
        .unwrap_or_else(|_| from_end(objects.len(), offset))
        .min(objects.len());
    objects.drain(..start);
    if let Some(length) = length {
        let length = usize::try_from(length).unwrap_or_else(|_| from_end(objects.len(), length));
        objects.truncate(length);
    }
    objects
}

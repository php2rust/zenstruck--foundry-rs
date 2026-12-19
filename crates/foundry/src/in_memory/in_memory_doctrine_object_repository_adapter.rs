//! Port of `InMemoryDoctrineObjectRepositoryAdapter`: an in-memory
//! repository as a Doctrine `ObjectRepository`.
//!
//! Upstream: zenstruck/foundry src/InMemory/InMemoryDoctrineObjectRepositoryAdapter.php

#![expect(
    clippy::disallowed_types,
    reason = "the repository is shared with the registry (Arc), as PHP shares objects"
)]

use std::fmt;
use std::sync::Arc;

use php_value::{Object, PhpArray, Thrown, Value, ops};
use php2rust_doctrine_persistence::ObjectRepository;

use super::InMemoryRepository;
use crate::configuration::Configuration;
use crate::exception::logic;
use crate::object::hydrator::get;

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
    /// A `LogicException` when in-memory repositories are not enabled, or
    /// what making the repository throws.
    pub fn new(class: &str) -> Result<Self, Thrown> {
        let configuration = Configuration::instance()?;
        let registry = configuration
            .in_memory_repository_registry()
            .filter(|_| configuration.is_in_memory_enabled())
            .ok_or_else(|| logic("In-memory repositories are not enabled."))?;

        Ok(Self {
            class: class.to_owned(),
            inner_in_memory_repo: registry.get(class)?,
        })
    }
}

/// Whether each property of `criteria` has (`===`) the criterion's value.
fn matches(object: &Object, criteria: &PhpArray) -> Result<bool, Thrown> {
    for (key, criterion) in criteria.iter() {
        let property = String::from_utf8_lossy(&key.bytes()).into_owned();
        if !get(object, &property)?.identical(criterion) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `usort($objects, ...)` on the only field of `order_by`.
fn sort(objects: Vec<Object>, order_by: &PhpArray) -> Result<Vec<Object>, Thrown> {
    let Some((field, direction)) = order_by.iter().next() else {
        return Ok(objects);
    };
    if order_by.len() > 1 {
        return Err(Thrown::new(
            "InvalidArgumentException",
            "Order by multiple fields is not supported.",
            0,
        ));
    }

    let field = String::from_utf8_lossy(&field.bytes()).into_owned();
    let is_ascending = direction
        .to_php_string()
        .is_some_and(|direction| direction.to_string_lossy().eq_ignore_ascii_case("asc"));

    let mut keyed = objects
        .into_iter()
        .map(|object| Ok((get(&object, &field)?, object)))
        .collect::<Result<Vec<(Value, Object)>, Thrown>>()?;
    keyed.sort_by(|(a, _), (b, _)| {
        let order = ops::spaceship(a, b).cmp(&0);
        if is_ascending { order } else { order.reverse() }
    });
    Ok(keyed.into_iter().map(|(_, object)| object).collect())
}

/// `array_slice($objects, $offset, $length)`.
fn slice(objects: Vec<Object>, offset: i64, length: Option<i64>) -> Vec<Object> {
    /// A position from the start, or from the end when negative.
    fn position(value: i64, end: usize) -> usize {
        let magnitude = usize::try_from(value.unsigned_abs()).unwrap_or(usize::MAX);
        if value < 0 {
            end.saturating_sub(magnitude)
        } else {
            magnitude
        }
    }

    let len = objects.len();
    let start = position(offset, len).min(len);
    let end = match length {
        None => len,
        Some(length) if length < 0 => position(length, len),
        Some(length) => start.saturating_add(position(length, len)).min(len),
    };
    objects
        .into_iter()
        .take(end)
        .skip(start)
        .collect()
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

        if let Some(order_by) = order_by {
            results = sort(results, order_by)?;
        }

        if let Some(offset) = offset {
            results = slice(results, offset, None);
        }

        if limit.is_some() {
            results = slice(results, 0, limit);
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

#[cfg(test)]
mod tests {
    use php_value::{Object, PhpArray, Value};
    use rstest::rstest;

    use super::slice;

    /// `array_slice([0, 1, 2, 3], $offset, $length)`, as PHP's documentation
    /// describes negative offsets and lengths.
    #[rstest]
    #[case::offset(1, None, &[1, 2, 3])]
    #[case::limit(0, Some(2), &[0, 1])]
    #[case::past_the_end(5, None, &[])]
    #[case::limit_past_the_end(0, Some(9), &[0, 1, 2, 3])]
    #[case::negative_offset(-1, None, &[3])]
    #[case::negative_length(0, Some(-1), &[0, 1, 2])]
    fn slices(#[case] offset: i64, #[case] length: Option<i64>, #[case] expected: &[usize]) {
        let objects: Vec<Object> = (0..4)
            .filter_map(|_| {
                crate::lazy_value::force(Value::Array(PhpArray::new()))
                    .as_object()
                    .cloned()
            })
            .collect();

        let found: Vec<usize> = slice(objects.clone(), offset, length)
            .into_iter()
            .filter_map(|object| {
                let value = Value::Object(object);
                objects
                    .iter()
                    .position(|known| Value::Object(known.clone()).identical(&value))
            })
            .collect();

        assert_eq!(expected, found);
    }
}

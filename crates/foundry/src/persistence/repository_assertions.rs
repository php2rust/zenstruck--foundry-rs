//! Port of `RepositoryAssertions`: assertions on the objects of a
//! repository.
//!
//! They fail with `Zenstruck\Assert\AssertionFailed` and the message PHP
//! gives (`{entity}`, `{expected}` and `{actual}` replaced, as recorded
//! from zenstruck/assert).
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry src/Persistence/RepositoryAssertions.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};

use super::repository_decorator::RepositoryDecorator;

/// `Zenstruck\Assert\AssertionFailed`.
pub const ASSERTION_FAILED: &str = "Zenstruck\\Assert\\AssertionFailed";

/// The default messages of the assertions.
pub mod message {
    /// `empty()`.
    pub const EMPTY: &str = "Expected {entity} repository to be empty but it has {actual} items.";
    /// `notEmpty()`.
    pub const NOT_EMPTY: &str = "Expected {entity} repository to NOT be empty but it is.";
    /// `count()`.
    pub const COUNT: &str = "Expected count of {entity} to be {expected} (actual: {actual}).";
    /// `countGreaterThan()`.
    pub const COUNT_GREATER_THAN: &str =
        "Expected count of {entity} to be greater than {expected} (actual: {actual}).";
    /// `countGreaterThanOrEqual()`.
    pub const COUNT_GREATER_THAN_OR_EQUAL: &str =
        "Expected count of {entity} to be greater than or equal {expected} (actual: {actual}).";
    /// `countLessThan()`.
    pub const COUNT_LESS_THAN: &str =
        "Expected count of {entity} to be less than {expected} (actual: {actual}).";
    /// `countLessThanOrEqual()`.
    pub const COUNT_LESS_THAN_OR_EQUAL: &str =
        "Expected count of {entity} to be less than or equal {expected} (actual: {actual}).";
    /// `exists()`.
    pub const EXISTS: &str = "Expected {entity} to exist but it does not.";
    /// `notExists()`.
    pub const NOT_EXISTS: &str = "Expected {entity} to not exist but it does.";
}

/// `RepositoryAssertions`.
#[derive(Debug, Clone)]
pub struct RepositoryAssertions {
    repository: RepositoryDecorator,
}

impl RepositoryAssertions {
    /// `new RepositoryAssertions($repository)`.
    #[must_use]
    pub const fn new(repository: RepositoryDecorator) -> Self {
        Self { repository }
    }

    /// `empty($criteria)`.
    ///
    /// # Errors
    ///
    /// `AssertionFailed`, or what the repository throws.
    pub fn empty(&self, criteria: &PhpArray) -> Result<&Self, Thrown> {
        self.count_with(0, criteria, message::EMPTY)
    }

    /// `notEmpty($criteria)`.
    ///
    /// # Errors
    ///
    /// `AssertionFailed`, or what the repository throws.
    pub fn not_empty(&self, criteria: &PhpArray) -> Result<&Self, Thrown> {
        let actual = self.actual(criteria)?;
        self.check(actual != 0, message::NOT_EMPTY, 0, actual)
    }

    /// `count($expectedCount, $criteria)`.
    ///
    /// # Errors
    ///
    /// `AssertionFailed`, or what the repository throws.
    pub fn count(&self, expected: i64, criteria: &PhpArray) -> Result<&Self, Thrown> {
        self.count_with(expected, criteria, message::COUNT)
    }

    fn count_with(
        &self,
        expected: i64,
        criteria: &PhpArray,
        message: &str,
    ) -> Result<&Self, Thrown> {
        let actual = self.actual(criteria)?;
        self.check(actual == expected, message, expected, actual)
    }

    /// `countGreaterThan($expected, $criteria)`.
    ///
    /// # Errors
    ///
    /// `AssertionFailed`, or what the repository throws.
    pub fn count_greater_than(&self, expected: i64, criteria: &PhpArray) -> Result<&Self, Thrown> {
        let actual = self.actual(criteria)?;
        self.check(
            actual > expected,
            message::COUNT_GREATER_THAN,
            expected,
            actual,
        )
    }

    /// `countGreaterThanOrEqual($expected, $criteria)`.
    ///
    /// # Errors
    ///
    /// `AssertionFailed`, or what the repository throws.
    pub fn count_greater_than_or_equal(
        &self,
        expected: i64,
        criteria: &PhpArray,
    ) -> Result<&Self, Thrown> {
        let actual = self.actual(criteria)?;
        self.check(
            actual >= expected,
            message::COUNT_GREATER_THAN_OR_EQUAL,
            expected,
            actual,
        )
    }

    /// `countLessThan($expected, $criteria)`.
    ///
    /// # Errors
    ///
    /// `AssertionFailed`, or what the repository throws.
    pub fn count_less_than(&self, expected: i64, criteria: &PhpArray) -> Result<&Self, Thrown> {
        let actual = self.actual(criteria)?;
        self.check(
            actual < expected,
            message::COUNT_LESS_THAN,
            expected,
            actual,
        )
    }

    /// `countLessThanOrEqual($expected, $criteria)`.
    ///
    /// # Errors
    ///
    /// `AssertionFailed`, or what the repository throws.
    pub fn count_less_than_or_equal(
        &self,
        expected: i64,
        criteria: &PhpArray,
    ) -> Result<&Self, Thrown> {
        let actual = self.actual(criteria)?;
        self.check(
            actual <= expected,
            message::COUNT_LESS_THAN_OR_EQUAL,
            expected,
            actual,
        )
    }

    /// `exists($criteria)`: `find($criteria)` finds an object.
    ///
    /// # Errors
    ///
    /// `AssertionFailed`, or what the repository throws.
    pub fn exists(&self, criteria: &Value) -> Result<&Self, Thrown> {
        let found = self.repository.find(criteria)?.is_some();
        self.check(found, message::EXISTS, 0, 0)
    }

    /// `notExists($criteria)`.
    ///
    /// # Errors
    ///
    /// `AssertionFailed`, or what the repository throws.
    pub fn not_exists(&self, criteria: &Value) -> Result<&Self, Thrown> {
        let found = self.repository.find(criteria)?.is_some();
        self.check(!found, message::NOT_EXISTS, 0, 0)
    }

    fn actual(&self, criteria: &PhpArray) -> Result<i64, Thrown> {
        Ok(i64::try_from(self.repository.count(criteria)?).unwrap_or(i64::MAX))
    }

    /// `AssertionFailed` with `message`, unless `passes`.
    #[expect(
        clippy::literal_string_with_formatting_args,
        reason = "zenstruck/assert's placeholders, not format arguments"
    )]
    fn check(
        &self,
        passes: bool,
        message: &str,
        expected: i64,
        actual: i64,
    ) -> Result<&Self, Thrown> {
        if passes {
            return Ok(self);
        }
        Err(Thrown::new(
            ASSERTION_FAILED,
            message
                .replace("{entity}", self.repository.get_class_name())
                .replace("{expected}", &expected.to_string())
                .replace("{actual}", &actual.to_string()),
            0,
        ))
    }
}

//! Port of `AutoDatabaseResetter`: resets with migrations if the app has
//! any, otherwise with the schema.
//!
//! Doctrine Migrations is not ported. Without its `DependencyFactory`
//! the resetter does what PHP does; with one it gives an error, because
//! the port cannot tell whether the app has migrations.
//!
//! Upstream: zenstruck/foundry src/ORM/ResetDatabase/AutoDatabaseResetter.php

use std::fmt;

use php2rs_compatibility_tools::value::{Thrown, Value};

use super::schema_database_resetter::SchemaDatabaseResetter;
use crate::exception::not_ported;
use crate::persistence::reset_database::resetter::{
    BeforeEachTestResetter, BeforeFirstTestResetter,
};

/// `Zenstruck\Foundry\ORM\ResetDatabase\AutoDatabaseResetter`.
pub struct AutoDatabaseResetter {
    schema: SchemaDatabaseResetter,
    dependency_factory: Value,
}

impl fmt::Debug for AutoDatabaseResetter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AutoDatabaseResetter")
            .field("schema", &self.schema)
            .finish_non_exhaustive()
    }
}

impl AutoDatabaseResetter {
    /// `AutoDatabaseResetter::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\ORM\\ResetDatabase\\AutoDatabaseResetter";

    /// `new AutoDatabaseResetter($registry, $managers, $connections, $dependencyFactory)`.
    #[must_use]
    pub const fn new(
        registry: Value,
        managers: Vec<String>,
        connections: Vec<String>,
        dependency_factory: Value,
    ) -> Self {
        Self {
            schema: SchemaDatabaseResetter::new(registry, managers, connections),
            dependency_factory,
        }
    }

    /// `inner()`: the resetter that does the work.
    ///
    /// # Errors
    ///
    /// A `LogicException` when the app has the bundle of Doctrine
    /// Migrations.
    pub fn inner(&self) -> Result<&SchemaDatabaseResetter, Thrown> {
        if self.dependency_factory.is_null() {
            Ok(&self.schema)
        } else {
            Err(not_ported(
                "Resetting the database of an app with Doctrine Migrations",
            ))
        }
    }
}

impl BeforeFirstTestResetter for AutoDatabaseResetter {
    fn reset_before_first_test(&self) -> Result<(), Thrown> {
        self.inner()?.reset_before_first_test()
    }
}

impl BeforeEachTestResetter for AutoDatabaseResetter {
    fn reset_before_each_test(&self) -> Result<(), Thrown> {
        self.inner()?.reset_before_each_test()
    }
}

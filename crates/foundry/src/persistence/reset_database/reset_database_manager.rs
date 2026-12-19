//! Port of `ResetDatabaseManager`: runs the resetters before the first
//! test and before each test.
//!
//! `$hasDatabaseBeenReset` is a static of the PHP process: it is one for
//! the Rust test process too, so tests that reset the database must not
//! run at the same time (they share the database).
//!
//! Not ported: the DAMA test bundle checks (`canSkipSchemaReset()` is
//! `false`).
//!
//! Upstream: zenstruck/foundry src/Persistence/ResetDatabase/ResetDatabaseManager.php

#![expect(
    clippy::disallowed_types,
    reason = "the resetters are shared services (Arc), as PHP shares objects"
)]

use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use php_value::Thrown;
use symfony_http_kernel::kernel::KernelInterface;

use super::resetter::{BeforeEachTestResetter, BeforeFirstTestResetter};
use crate::configuration::Configuration;

/// `iterable $beforeFirstTestResetters`: read at each use.
pub type BeforeFirstTestResetters =
    Box<dyn Fn() -> Result<Vec<Arc<dyn BeforeFirstTestResetter>>, Thrown> + Send + Sync>;

/// `iterable $beforeEachTestResetter`: read at each use.
pub type BeforeEachTestResetters =
    Box<dyn Fn() -> Result<Vec<Arc<dyn BeforeEachTestResetter>>, Thrown> + Send + Sync>;

/// `ResetDatabaseManager::$hasDatabaseBeenReset`.
static HAS_DATABASE_BEEN_RESET: AtomicBool = AtomicBool::new(false);

/// `Zenstruck\Foundry\Persistence\ResetDatabase\ResetDatabaseManager`.
pub struct ResetDatabaseManager {
    before_first_test_resetters: BeforeFirstTestResetters,
    before_each_test_resetter: BeforeEachTestResetters,
}

impl fmt::Debug for ResetDatabaseManager {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ResetDatabaseManager")
            .finish_non_exhaustive()
    }
}

impl ResetDatabaseManager {
    /// `ResetDatabaseManager::class`.
    pub const CLASS: &'static str =
        "Zenstruck\\Foundry\\Persistence\\ResetDatabase\\ResetDatabaseManager";

    /// `new ResetDatabaseManager($beforeFirstTestResetters,
    /// $beforeEachTestResetter)`.
    #[must_use]
    pub fn new(
        before_first_test_resetters: BeforeFirstTestResetters,
        before_each_test_resetter: BeforeEachTestResetters,
    ) -> Self {
        Self {
            before_first_test_resetters,
            before_each_test_resetter,
        }
    }

    /// `ResetDatabaseManager::resetBeforeFirstTest($kernel)`: with the
    /// booted configuration.
    ///
    /// # Errors
    ///
    /// `FoundryNotBooted`, `PersistenceNotAvailable`, or what a resetter
    /// throws.
    pub fn reset_before_first_test(kernel: &Arc<dyn KernelInterface>) -> Result<(), Thrown> {
        if HAS_DATABASE_BEEN_RESET.load(Ordering::SeqCst) {
            return Ok(());
        }

        let configuration = Configuration::instance()?;

        let database_resetters = (configuration
            .persistence()?
            .reset_database_manager()
            .before_first_test_resetters)()?;

        for database_resetter in database_resetters {
            database_resetter.reset_before_first_test(kernel)?;
        }

        HAS_DATABASE_BEEN_RESET.store(true, Ordering::SeqCst);
        Ok(())
    }

    /// `ResetDatabaseManager::resetBeforeEachTest($kernel)`.
    ///
    /// # Errors
    ///
    /// `FoundryNotBooted`, `PersistenceNotAvailable`, or what a resetter
    /// throws.
    pub fn reset_before_each_test(kernel: &Arc<dyn KernelInterface>) -> Result<(), Thrown> {
        let configuration = Configuration::instance()?;

        let before_each_test_resetters = (configuration
            .persistence()?
            .reset_database_manager()
            .before_each_test_resetter)()?;

        for before_each_test_resetter in before_each_test_resetters {
            before_each_test_resetter.reset_before_each_test(kernel)?;
        }

        configuration.stories.load_global_stories()
    }

    /// `ResetDatabaseManager::canSkipSchemaReset()`: the DAMA test bundle
    /// is not ported.
    #[must_use]
    pub const fn can_skip_schema_reset() -> bool {
        false
    }

    /// `ResetDatabaseManager::databaseHasBeenResetBeforeFirstTest()`.
    #[must_use]
    pub fn database_has_been_reset_before_first_test() -> bool {
        HAS_DATABASE_BEEN_RESET.load(Ordering::SeqCst)
    }
}

//! Port of `BeforeFirstTestResetter` and `BeforeEachTestResetter`.
//!
//! The PHP resetters get the test's kernel; the ported ones reach the
//! database through the services they were built with, so they take
//! none.
//!
//! Upstream: zenstruck/foundry src/Persistence/ResetDatabase/BeforeFirstTestResetter.php src/Persistence/ResetDatabase/BeforeEachTestResetter.php

use php2rs_compatibility_tools::value::Thrown;

/// `BeforeFirstTestResetter`.
pub trait BeforeFirstTestResetter: Send + Sync {
    /// `resetBeforeFirstTest($kernel)`.
    ///
    /// # Errors
    ///
    /// What the reset throws.
    fn reset_before_first_test(&self) -> Result<(), Thrown>;
}

/// `BeforeEachTestResetter`.
pub trait BeforeEachTestResetter: Send + Sync {
    /// `resetBeforeEachTest($kernel)`.
    ///
    /// # Errors
    ///
    /// What the reset throws.
    fn reset_before_each_test(&self) -> Result<(), Thrown>;
}

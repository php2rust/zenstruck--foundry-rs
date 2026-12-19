//! Port of `BeforeFirstTestResetter` and `BeforeEachTestResetter`.
//!
//! Upstream: zenstruck/foundry src/Persistence/ResetDatabase/BeforeFirstTestResetter.php src/Persistence/ResetDatabase/BeforeEachTestResetter.php

#![expect(
    clippy::disallowed_types,
    reason = "the kernel is a shared object (Arc), as PHP shares objects"
)]

use std::sync::Arc;

use php_value::Thrown;
use symfony_http_kernel::kernel::KernelInterface;

/// `BeforeFirstTestResetter`.
pub trait BeforeFirstTestResetter: Send + Sync {
    /// `resetBeforeFirstTest($kernel)`.
    ///
    /// # Errors
    ///
    /// What the reset throws.
    fn reset_before_first_test(&self, kernel: &Arc<dyn KernelInterface>) -> Result<(), Thrown>;
}

/// `BeforeEachTestResetter`.
pub trait BeforeEachTestResetter: Send + Sync {
    /// `resetBeforeEachTest($kernel)`.
    ///
    /// # Errors
    ///
    /// What the reset throws.
    fn reset_before_each_test(&self, kernel: &Arc<dyn KernelInterface>) -> Result<(), Thrown>;
}

//! Upstream: zenstruck/foundry tests/Integration/ResetDatabase/EarlyBootedKernelTest.php

use super::{early_booted_kernel_test_case as case, extension_class};
use crate::kernel::foundry_test::TestClass;

/// `EarlyBootedKernelTest` (`#[ResetDatabase]`).
fn class() -> TestClass {
    TestClass {
        boots_kernel_before_class: true,
        ..extension_class(
            "Zenstruck\\Foundry\\Tests\\Integration\\ResetDatabase\\EarlyBootedKernelTest",
        )
    }
}

#[test]
fn connection_uses_doctrine_middleware() {
    case::connection_uses_doctrine_middleware(&class());
}

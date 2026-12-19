//! Upstream: zenstruck/foundry tests/Integration/ResetDatabase/EarlyBootedKernelWithTraitsTest.php

use super::{early_booted_kernel_test_case as case, test_class};
use crate::kernel::foundry_test::TestClass;

/// `EarlyBootedKernelWithTraitsTest` (`use Factories, ResetDatabase;`).
fn class() -> TestClass {
    TestClass {
        boots_kernel_before_class: true,
        ..test_class(
            "Zenstruck\\Foundry\\Tests\\Integration\\ResetDatabase\\EarlyBootedKernelWithTraitsTest",
        )
    }
}

#[test]
fn connection_uses_doctrine_middleware() {
    case::connection_uses_doctrine_middleware(&class());
}

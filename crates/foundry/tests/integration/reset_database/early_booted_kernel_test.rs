//! Upstream: zenstruck/foundry tests/Integration/ResetDatabase/EarlyBootedKernelTest.php

use super::{Class, early_booted_kernel_test_case as case};
use crate::kernel::foundry_test::Traits;

/// `EarlyBootedKernelTest`.
const CLASS: Class = Class {
    name: "Zenstruck\\Foundry\\Tests\\Integration\\ResetDatabase\\EarlyBootedKernelTest",
    traits: Traits::ExtensionAndResetDatabase,
    module: module_path!(),
};

#[test]
fn connection_uses_doctrine_middleware() {
    case::connection_uses_doctrine_middleware(CLASS);
}

//! Upstream: zenstruck/foundry tests/Integration/ResetDatabase/EarlyBootedKernelWithTraitsTest.php

use super::{Class, early_booted_kernel_test_case as case};
use crate::kernel::foundry_test::Traits;

/// `EarlyBootedKernelWithTraitsTest`.
const CLASS: Class = Class {
    name: "Zenstruck\\Foundry\\Tests\\Integration\\ResetDatabase\\EarlyBootedKernelWithTraitsTest",
    traits: Traits::FactoriesAndResetDatabase,
    module: module_path!(),
};

#[test]
fn connection_uses_doctrine_middleware() {
    case::connection_uses_doctrine_middleware(CLASS);
}

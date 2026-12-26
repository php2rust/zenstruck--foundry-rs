//! `ZenstruckFoundryBundle::boot()`, which upstream has no test of.
//!
//! Upstream: none

use php2rs_zenstruck_foundry::configuration::Configuration;

use crate::kernel::foundry_test::{KernelTest, Traits};

#[test]
fn booting_the_kernel_boots_foundry() {
    let test = KernelTest::new("App\\Tests\\BundleBootTest", Traits::None);
    assert!(!Configuration::is_booted());

    test.get(".zenstruck_foundry.configuration");
    assert!(Configuration::is_booted());
}

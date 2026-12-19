//! Upstream: zenstruck/foundry tests/Integration/ResetDatabase/EarlyBootedKernelWithTraitsTest.php tests/Integration/ResetDatabase/EarlyBootedKernelTestCase.php

use std::sync::Arc;
use std::sync::atomic::Ordering;

use super::test_class;
use crate::fixture::reset_database::WRAPPED_DRIVERS;
use crate::integration::orm::edge_case::entity_manager;
use crate::kernel::foundry_test::{KernelTest, TestClass};

#[test]
fn connection_uses_doctrine_middleware() {
    let _test = KernelTest::start(&TestClass {
        boots_kernel_before_class: true,
        ..test_class(
            "Zenstruck\\Foundry\\Tests\\Integration\\ResetDatabase\\EarlyBootedKernelWithTraitsTest",
        )
    });
    let em = entity_manager();
    let connection = em.get_connection();

    // A middleware does not tell its class: the fixture's counts its calls.
    let before = WRAPPED_DRIVERS.load(Ordering::SeqCst);
    for middleware in connection.get_configuration().get_middlewares() {
        middleware.wrap(Arc::clone(connection.get_driver()));
    }
    assert_eq!(before + 1, WRAPPED_DRIVERS.load(Ordering::SeqCst));
}

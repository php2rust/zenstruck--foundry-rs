//! Upstream: zenstruck/foundry tests/Integration/ResetDatabase/EarlyBootedKernelTestCase.php

use std::sync::Arc;
use std::sync::atomic::Ordering;

use crate::fixture::reset_database::WRAPPED_DRIVERS;
use crate::integration::orm::edge_case::entity_manager;
use crate::kernel::foundry_test::{KernelTest, TestClass};

/// `connection_uses_doctrine_middleware()`.
pub(super) fn connection_uses_doctrine_middleware(class: &TestClass) {
    let _test = KernelTest::start(class);
    let em = entity_manager();
    let connection = em.get_connection();

    // A middleware does not tell its class: the fixture's counts its calls.
    let before = WRAPPED_DRIVERS.load(Ordering::SeqCst);
    for middleware in connection.get_configuration().get_middlewares() {
        middleware.wrap(Arc::clone(connection.get_driver()));
    }
    assert_eq!(before + 1, WRAPPED_DRIVERS.load(Ordering::SeqCst));
}

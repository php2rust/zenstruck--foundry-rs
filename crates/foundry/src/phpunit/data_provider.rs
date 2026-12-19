//! Port of the subscribers of the `DataProvider` namespace: factories can
//! be used in a data provider, and the objects they make there are created
//! when the test that gets them is prepared.
//!
//! Upstream: zenstruck/foundry src/PHPUnit/DataProvider/BootFoundryOnDataProviderMethodCalled.php src/PHPUnit/DataProvider/ShutdownFoundryOnDataProviderMethodFinished.php src/PHPUnit/DataProvider/TriggerDataProviderPersistenceOnTestPrepared.php

#![expect(
    clippy::disallowed_types,
    reason = "Foundry's configuration and the test case are shared objects (Arc, Rc)"
)]

use std::rc::Rc;
use std::sync::Arc;

use php_value::{Thrown, Value};

use super::{TestMethod, container_configuration};
use crate::configuration::{Configuration, Instance};
use crate::faker_adapter::FakerAdapter;
use crate::persistence::proxy_generator;
use crate::test::unit_test_config::UnitTestConfig;

/// `BootFoundryOnDataProviderMethodCalled`.
pub(super) fn boot_foundry_on_data_provider_method_called(test: &TestMethod) -> Result<(), Thrown> {
    FakerAdapter::set_current_test_id(Some(format!("{}::dataProvider", test.name())));

    Configuration::boot_for_data_provider(test.kernel_test_case.as_ref().map_or_else(
        // unit test
        || Instance::Configuration(Arc::new(UnitTestConfig::build())),
        // integration test
        |kernel_test_case| container_configuration(Rc::clone(kernel_test_case)),
    ))?;

    if test.should_enable_in_memory() {
        Configuration::instance()?.enable_in_memory()?;
    }
    Ok(())
}

/// `ShutdownFoundryOnDataProviderMethodFinished`.
pub(super) fn shutdown_foundry_on_data_provider_method_finished(
    test: &TestMethod,
) -> Result<(), Thrown> {
    let shutdown = test
        .kernel_test_case
        .as_ref()
        .map_or(Ok(()), |kernel_test_case| {
            kernel_test_case.ensure_kernel_shutdown()
        });

    Configuration::shutdown();
    shutdown
}

/// `TriggerDataProviderPersistenceOnTestPrepared`.
pub(super) fn trigger_data_provider_persistence_on_test_prepared(
    provided_data: &[Value],
) -> Result<(), Thrown> {
    provided_data.iter().try_for_each(proxy_generator::unwrap)
}

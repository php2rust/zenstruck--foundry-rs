//! `PersistenceManagerTestCase`, which each subclass runs on its
//! persistence layer.
//!
//! Upstream: zenstruck/foundry tests/Integration/Persistence/PersistenceManagerTestCase.php

use php2rs_compatibility_tools::value::Object;
use php2rs_zenstruck_foundry::configuration::Configuration;

use super::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// `it_can_test_if_object_with_uuid_is_persisted()` of the test class
/// `class` (`use Factories;`); its `createObject()` is `create_object`.
pub fn it_can_test_if_object_with_uuid_is_persisted(
    class: &'static str,
    create_object: fn() -> Object,
) {
    let _test = KernelTest::new(class, Traits::Factories);

    let object = create_object();

    // `objectManager()`: the only manager of the kernel
    let configuration = ok(Configuration::instance());
    let persistence = ok(configuration.persistence());
    for om in ok(persistence.object_managers()) {
        ok(om.persist(&object));
    }

    assert!(!ok(persistence.is_persisted(&object)));
}

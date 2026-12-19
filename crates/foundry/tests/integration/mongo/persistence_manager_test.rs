//! Upstream: zenstruck/foundry tests/Integration/Mongo/PersistenceManagerTest.php
//! Upstream: zenstruck/foundry tests/Integration/Persistence/PersistenceManagerTestCase.php

use foundry::configuration::Configuration;

use super::document_manager;
use crate::fixture::documents::{DOCUMENT_WITH_UID, construct};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, TestClass, Traits};
use crate::requires_mongo;

/// `PersistenceManagerTest` (`use Factories;` of
/// `PersistenceManagerTestCase`, `use RequiresMongo;`).
const CLASS: &str = "Zenstruck\\Foundry\\Tests\\Integration\\Mongo\\PersistenceManagerTest";

#[test]
fn it_can_test_if_object_with_uuid_is_persisted() {
    requires_mongo!();
    let test = KernelTest::start(&TestClass::with_mongo(CLASS, Traits::Factories));

    // `createObject()`: `new DocumentWithUid()`
    let object = construct(DOCUMENT_WITH_UID, &[]);

    ok(document_manager(&test).persist(&object));

    let configuration = ok(Configuration::instance());
    let persistence = ok(configuration.persistence());
    assert!(!ok(persistence.is_persisted(&object)));
    drop(test);
}

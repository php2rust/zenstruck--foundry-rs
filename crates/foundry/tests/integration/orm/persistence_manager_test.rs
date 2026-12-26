//! Upstream: zenstruck/foundry tests/Integration/ORM/PersistenceManagerTest.php
//! Upstream: zenstruck/foundry tests/Integration/Persistence/PersistenceManagerTestCase.php

use php2rs_doctrine_orm::object::construct;
use php2rs_zenstruck_foundry::configuration::Configuration;

use crate::fixture::classes::ENTITY_WITH_UID;
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// `PersistenceManagerTest` (`use Factories;` of
/// `PersistenceManagerTestCase`, `use RequiresORM;`).
const CLASS: &str = "Zenstruck\\Foundry\\Tests\\Integration\\ORM\\PersistenceManagerTest";

#[test]
fn it_can_test_if_object_with_uuid_is_persisted() {
    let _test = KernelTest::new(CLASS, Traits::Factories);

    // `createObject()`: `new EntityWithUid()`
    let object = ok(construct(ENTITY_WITH_UID, &[]));

    // `objectManager()`: the `EntityManagerInterface` service
    let configuration = ok(Configuration::instance());
    let persistence = ok(configuration.persistence());
    for om in ok(persistence.object_managers()) {
        ok(om.persist(&object));
    }

    assert!(!ok(persistence.is_persisted(&object)));
}

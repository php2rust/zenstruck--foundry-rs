//! Upstream: zenstruck/foundry tests/Integration/ORM/PersistenceManagerTest.php

use php2rs_doctrine_orm::object::construct;

use crate::fixture::classes::ENTITY_WITH_UID;
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::integration::persistence::persistence_manager_test_case as case;

#[test]
fn it_can_test_if_object_with_uuid_is_persisted() {
    case::it_can_test_if_object_with_uuid_is_persisted(
        "Zenstruck\\Foundry\\Tests\\Integration\\ORM\\PersistenceManagerTest",
        || ok(construct(ENTITY_WITH_UID, &[])),
    );
}

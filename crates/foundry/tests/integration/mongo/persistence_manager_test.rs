//! Upstream: zenstruck/foundry tests/Integration/Mongo/PersistenceManagerTest.php

use crate::fixture::documents::new_document_with_uid;
use crate::integration::persistence::persistence_manager_test_case as case;

#[test]
fn it_can_test_if_object_with_uuid_is_persisted() {
    case::it_can_test_if_object_with_uuid_is_persisted(
        "Zenstruck\\Foundry\\Tests\\Integration\\Mongo\\PersistenceManagerTest",
        new_document_with_uid,
    );
}

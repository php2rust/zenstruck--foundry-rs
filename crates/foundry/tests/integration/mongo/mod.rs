//! `tests/Integration/Mongo/`: the tests on Doctrine's `MongoDB` ODM. They
//! need a server (`MONGO_URL`) and are skipped without it.
//!
//! Upstream: zenstruck/foundry tests/Integration/RequiresMongo.php

#![expect(
    clippy::disallowed_types,
    reason = "the document manager is a shared service (Arc)"
)]

mod auto_refresh_test;
mod embeddable_document_factory_test;
mod generic_document_factory_test;
mod generic_document_repository_decorator_test;
mod persistence_manager_test;
mod without_doctrine_events_test;

use std::sync::Arc;

use php2rust_doctrine_mongodb_odm::document_manager::DocumentManager;

use super::persistence::generic_factory_test_case::ok;
use crate::kernel::app;
use crate::kernel::foundry_test::KernelTest;

/// `self::getContainer()->get(DocumentManager::class)`.
fn document_manager(test: &KernelTest) -> Arc<DocumentManager> {
    ok(app::document_manager(&test.get(app::DOCUMENT_MANAGER)))
}

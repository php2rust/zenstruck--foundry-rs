//! `tests/Integration/ORM/`: the tests on Doctrine ORM.
//!
//! Upstream: none

mod accessor_directionality_test;
mod auto_refresh_test;
mod cascade_persist_permutations_test;
mod deferred_persist_test;
pub mod edge_case;
mod edge_cases_relationship_test;
mod embeddable_entity_factory_test;
mod entity_relationship;
mod generic_entity_factory_test;
mod generic_entity_repository_decorator_test;
mod persistence_manager_test;
mod refresh_dirty_check_test;
mod reuse_entity_test;
mod without_doctrine_events_test;

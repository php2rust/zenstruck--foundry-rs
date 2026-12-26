//! `tests/Integration/Persistence/`: the test cases the ORM and Mongo
//! tests extend, and the tests on any persistence layer.
//!
//! Upstream: none

pub mod auto_refresh_test_case;
pub mod embeddable_factory_test_case;
mod factory_with_hooks_in_initialize_test;
pub mod generic_factory_test_case;
mod generic_factory_using_before_hooks_and_reset_database_attribute_test;
mod generic_factory_using_before_hooks_and_reset_database_trait_test;
pub mod generic_repository_decorator_test_case;
pub mod persistence_manager_test_case;
mod story_test;

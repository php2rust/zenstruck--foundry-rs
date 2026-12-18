//! Port of fakerphp/faker: the generator and the `en_US` providers that
//! Foundry's factories and tests use (`name()`, `city()`, `word()`).
//!
//! PHP's `mt_rand()` state is global; here each [`Generator`] has its
//! own ([`mt_rand::MtRand`]).
//!
//! Upstream: none

pub mod factory;
pub mod generator;
pub mod mt_rand;
pub mod provider;

pub use factory::Factory;
pub use generator::Generator;

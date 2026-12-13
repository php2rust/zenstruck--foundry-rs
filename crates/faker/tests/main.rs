//! Tests of the faker port, against what PHP recorded
//! (`scripts/record.sh faker` -> tests/data/faker.json).
//!
//! Upstream: none

#![allow(
    clippy::expect_used,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "test code: a panic is a test failure; seeds are cast as PHP casts them"
)]

mod generator_test;
mod mt_rand_test;

use std::sync::LazyLock;

/// The recording.
pub static DATA: LazyLock<serde_json::Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("data/faker.json")).expect("faker.json"));

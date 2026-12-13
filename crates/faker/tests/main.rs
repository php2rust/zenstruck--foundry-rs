//! Tests of the faker port, against what PHP recorded
//! (`scripts/record.sh faker` -> tests/data/faker.json).

mod generator_test;
mod mt_rand_test;

use std::sync::LazyLock;

/// The recording.
pub static DATA: LazyLock<serde_json::Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("data/faker.json")).expect("faker.json"));

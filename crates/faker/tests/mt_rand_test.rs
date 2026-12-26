//! `mt_srand()` / `mt_rand()` against PHP.
//!
//! Upstream: none

use php2rs_fakerphp_faker::mt_rand::MtRand;
use rstest::rstest;
use serde_json::Value;

use crate::DATA;

/// What the port draws after `mt_srand($seed)`, in the recording's shape.
fn draws(seed: i64, recorded: &[Value]) -> Vec<Value> {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "mt_srand() takes the low 32 bits"
    )]
    let mut mt = MtRand::new(seed as u32);
    recorded
        .iter()
        .map(|value| match value {
            Value::Object(range) => {
                let min = range["min"].as_i64().expect("min");
                let max = range["max"].as_i64().expect("max");
                serde_json::json!({"min": min, "max": max, "value": mt.range(min, max)})
            }
            _ => Value::from(mt.mt_rand()),
        })
        .collect()
}

#[rstest]
#[case::seed_0(0)]
#[case::seed_1(1)]
#[case::seed_42(2)]
#[case::seed_12345(3)]
#[case::seed_999999(4)]
#[case::seed_int32_max(5)]
#[case::seed_minus_1(6)]
#[case::seed_2_pow_32(7)]
fn mt_rand_sequence(#[case] index: usize) {
    let case = &DATA["mt_rand"][index];
    let recorded = case["values"].as_array().expect("values");
    assert_eq!(
        draws(case["seed"].as_i64().expect("seed"), recorded),
        *recorded
    );
}

//! `Faker\Generator::name()` and the person formatters against PHP.
//!
//! Upstream: none

use php2rs_fakerphp_faker::Factory;
use rstest::rstest;
use serde_json::Value;

use crate::DATA;

/// What the port makes after `seed($seed)`, as the recorder calls it.
fn names(seed: i64) -> Vec<Value> {
    let faker = Factory::create();
    faker.seed(Some(seed));
    let mut values: Vec<Value> = (0..20).map(|_| Value::from(faker.name(None))).collect();
    values.push(Value::from(faker.name(Some("male"))));
    values.push(Value::from(faker.name(Some("female"))));
    for format in ["firstName", "lastName", "title"] {
        values.push(Value::from(faker.format(format).expect(format)));
    }
    values.push(Value::from(
        faker
            .parse("{{ firstNameMale }} and {{lastName}} {{not valid}}")
            .expect("parse"),
    ));
    values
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
fn names_for_seed(#[case] index: usize) {
    let case = &DATA["names"][index];
    assert_eq!(
        names(case["seed"].as_i64().expect("seed")),
        case["values"].as_array().expect("values").clone()
    );
}

#[rstest]
fn unknown_format() {
    assert_eq!(
        Factory::create()
            .format("address")
            .map_err(|e| e.to_string()),
        Err("Unknown format \"address\"".to_owned())
    );
}

/// What the port makes after `seed($seed)`: `word()`, `city()`,
/// `randomElement()`, `sentence()` and `uuid()`, as the recorder calls them.
fn words(seed: i64) -> Vec<Value> {
    let faker = Factory::create();
    faker.seed(Some(seed));
    let mut values: Vec<Value> = (0..10).map(|_| Value::from(faker.word())).collect();
    values.extend((0..10).map(|_| Value::from(faker.city())));
    for format in ["cityPrefix", "citySuffix"] {
        values.push(Value::from(faker.format(format).expect(format)));
    }
    values.push(Value::from(faker.random_element(&["a", "b", "c"])));
    values.extend((0..10).map(|_| Value::from(faker.sentence(6, true))));
    values.push(Value::from(faker.sentence(3, false)));
    values.push(Value::from(faker.sentence(0, true)));
    values.extend((0..5).map(|_| Value::from(faker.uuid())));
    values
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
fn words_for_seed(#[case] index: usize) {
    let case = &DATA["words"][index];
    assert_eq!(
        words(case["seed"].as_i64().expect("seed")),
        case["values"].as_array().expect("values").clone()
    );
}

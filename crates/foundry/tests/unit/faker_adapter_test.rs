//! Upstream: zenstruck/foundry tests/Unit/FakerAdapterTest.php

use std::sync::Arc;

use php2rs_fakerphp_faker::{Factory, Generator};
use php2rs_zenstruck_foundry::faker_adapter::FakerAdapter;

use crate::fixture::{Booted, factories};

/// `tearDown()`, when dropped.
struct TearDown;

impl Drop for TearDown {
    fn drop(&mut self) {
        FakerAdapter::set_current_test_id(None);
    }
}

/// The `Factories` trait's `#[Before]` hook and `setUp()`; `tearDown()`
/// then the `#[After]` hook when the pair drops.
fn set_up() -> (TearDown, Booted) {
    let booted = factories();
    FakerAdapter::reset_faker_seed(None);
    (TearDown, booted)
}

fn generator() -> Arc<Generator> {
    Arc::new(Factory::create())
}

#[test]
fn faker_seed_is_automatically_generated_when_managed() {
    let _test = set_up();

    let adapter = FakerAdapter::new(generator(), None, None, true);

    assert_eq!(None, FakerAdapter::faker_seed());

    let _ = adapter.faker();

    let seed = FakerAdapter::faker_seed().expect("an int");
    assert!(seed >= 1);
    assert!(seed <= 1_000_000);
}

#[test]
fn faker_seed_is_not_generated_when_not_managed() {
    let _test = set_up();

    let adapter = FakerAdapter::new(generator(), None, None, false);

    assert_eq!(None, FakerAdapter::faker_seed());

    let _ = adapter.faker();

    assert_eq!(None, FakerAdapter::faker_seed());
}

#[test]
fn forced_seed_is_used_even_when_seed_is_not_managed() {
    let _test = set_up();

    let adapter = FakerAdapter::new(generator(), None, Some(4321), false);

    let _ = adapter.faker();

    assert_eq!(Some(4321), FakerAdapter::faker_seed());
}

#[test]
fn faker_is_left_untouched_when_seed_is_not_managed_but_was_already_generated() {
    let _test = set_up();

    // simulates a unit test booted by UnitTestConfig, which cannot know about the bundle's "manage_seed" config
    let _ = FakerAdapter::new(generator(), None, None, true).faker();
    FakerAdapter::reset();

    assert!(FakerAdapter::faker_seed().is_some());

    let faker = generator();
    faker.seed(Some(4321));
    let expected = faker.number_between(1, i64::MAX);
    faker.seed(Some(4321));

    let _ = FakerAdapter::new(Arc::clone(&faker), None, None, false).faker();

    assert_eq!(expected, faker.number_between(1, i64::MAX));
}

#[test]
fn forced_seed_stays_in_effect_for_the_whole_run_when_seed_is_not_managed() {
    let _test = set_up();

    let _ = FakerAdapter::new(generator(), None, Some(4321), false).faker();
    FakerAdapter::reset();

    let faker = generator();
    faker.seed(Some(4321));
    let expected = faker.number_between(1, i64::MAX);
    faker.seed(Some(1)); // move the rng away from the forced seed

    // this adapter has no forced seed of its own: the seed forced earlier in the run must still be applied
    let _ = FakerAdapter::new(Arc::clone(&faker), None, None, false).faker();

    assert_eq!(Some(4321), FakerAdapter::faker_seed());
    assert_eq!(expected, faker.number_between(1, i64::MAX));
}

#[test]
fn each_test_derives_its_own_reproducible_seed_from_the_run_seed() {
    let _test = set_up();

    let faker = generator();
    let word_for = |test_id: &str| {
        FakerAdapter::reset();
        FakerAdapter::set_current_test_id(Some(test_id.to_owned()));
        let _ = FakerAdapter::new(Arc::clone(&faker), None, Some(1234), true).faker();

        faker.word()
    };

    let first = word_for("App\\FooTest::first");
    let second = word_for("App\\FooTest::second");

    assert_eq!(
        Some(1234),
        FakerAdapter::faker_seed(),
        "the run seed is left untouched"
    );
    assert_ne!(first, second, "two tests do not generate the same values");
    assert_eq!(
        first,
        word_for("App\\FooTest::first"),
        "a given test replays identically"
    );
}

#[test]
fn forced_seed_from_config_is_used() {
    let _test = set_up();

    let adapter = FakerAdapter::new(generator(), Some(12345), None, true);

    let _ = adapter.faker();

    assert_eq!(Some(12345), FakerAdapter::faker_seed());
}

#[test]
fn forced_seed_from_env_takes_precedence_over_config() {
    let _test = set_up();

    let adapter = FakerAdapter::new(generator(), Some(12345), Some(99999), true);

    let _ = adapter.faker();

    assert_eq!(Some(99999), FakerAdapter::faker_seed());
}

#[test]
fn reset_faker_seed_resets_state() {
    let _test = set_up();

    let adapter = FakerAdapter::new(generator(), None, None, true);
    let _ = adapter.faker();
    let first_seed = FakerAdapter::faker_seed();

    FakerAdapter::reset_faker_seed(None);

    assert_eq!(None, FakerAdapter::faker_seed());

    let _ = adapter.faker();

    assert!(FakerAdapter::faker_seed().is_some());
    assert_ne!(first_seed, FakerAdapter::faker_seed());
}

#[test]
fn reset_faker_seed_can_set_forced_seed() {
    let _test = set_up();

    let adapter = FakerAdapter::new(generator(), None, None, true);
    let _ = adapter.faker();

    FakerAdapter::reset_faker_seed(Some(42));

    assert_eq!(Some(42), FakerAdapter::faker_seed());

    let _ = adapter.faker();

    assert_eq!(Some(42), FakerAdapter::faker_seed());
}

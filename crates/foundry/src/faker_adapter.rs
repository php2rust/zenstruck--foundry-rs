//! Port of `FakerAdapter`: the Faker generator, seeded once per test run
//! (or per test).
//!
//! The static state of the PHP class is per thread here: each Rust test
//! runs on its own thread, as each PHP test run is its own process.
//!
//! Upstream: zenstruck/foundry src/FakerAdapter.php

#![expect(
    clippy::disallowed_types,
    reason = "the generator is shared by the configuration and its users (Arc), as PHP shares objects"
)]

use std::cell::RefCell;
use std::sync::Arc;

use php2rs_fakerphp_faker::Generator;
use php2rs_fakerphp_faker::mt_rand::MtRand;

/// The static properties of `FakerAdapter`.
#[expect(clippy::struct_excessive_bools, reason = "upstream's static flags")]
#[derive(Debug, Default)]
struct Statics {
    faker_seed: Option<i64>,
    faker_seed_has_been_set: bool,
    faker_seed_is_forced: bool,
    current_test_id: Option<String>,
}

thread_local! {
    static STATICS: RefCell<Statics> = RefCell::new(Statics::default());
}

/// `Zenstruck\Foundry\FakerAdapter`.
#[derive(Debug)]
pub struct FakerAdapter {
    faker: Arc<Generator>,
    forced_faker_seed: Option<i64>,
    manage_faker_seed: bool,
}

impl FakerAdapter {
    /// `FakerAdapter::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\FakerAdapter";

    /// `new FakerAdapter($faker, $forcedFakerSeedFromConfig,
    /// $forcedFakerSeedFromEnv, $manageFakerSeed)`.
    #[must_use]
    pub fn new(
        faker: Arc<Generator>,
        forced_faker_seed_from_config: Option<i64>,
        forced_faker_seed_from_env: Option<i64>,
        manage_faker_seed: bool,
    ) -> Self {
        Self {
            faker,
            forced_faker_seed: forced_faker_seed_from_env.or(forced_faker_seed_from_config),
            manage_faker_seed,
        }
    }

    /// `FakerAdapter::fakerSeed()`.
    #[must_use]
    pub fn faker_seed() -> Option<i64> {
        STATICS.with_borrow(|statics| statics.faker_seed)
    }

    /// `faker()`.
    #[must_use]
    pub fn faker(&self) -> Arc<Generator> {
        if !STATICS.with_borrow(|statics| statics.faker_seed_has_been_set) {
            self.seed_faker();
        }

        Arc::clone(&self.faker)
    }

    /// `FakerAdapter::resetFakerSeed($forcedFakerSeed)`.
    pub fn reset_faker_seed(forced_faker_seed: Option<i64>) {
        STATICS.with_borrow_mut(|statics| {
            statics.faker_seed = forced_faker_seed;
            statics.faker_seed_is_forced = forced_faker_seed.is_some();
            statics.faker_seed_has_been_set = false;
        });
    }

    /// `FakerAdapter::reset()`.
    pub fn reset() {
        STATICS.with_borrow_mut(|statics| {
            statics.faker_seed_has_been_set = false;
            statics.current_test_id = None;
        });
    }

    /// `FakerAdapter::setCurrentTestId($testId)`.
    pub fn set_current_test_id(test_id: Option<String>) {
        STATICS.with_borrow_mut(|statics| statics.current_test_id = test_id);
    }

    /// `seedFaker()`.
    fn seed_faker(&self) {
        let seed = STATICS.with_borrow_mut(|statics| {
            statics.faker_seed_has_been_set = true;

            if self.forced_faker_seed.is_some() {
                statics.faker_seed_is_forced = true;
            }

            if !self.manage_faker_seed && !statics.faker_seed_is_forced {
                return None;
            }

            // random_int(1, 1000000)
            let seed = *statics.faker_seed.get_or_insert_with(|| {
                self.forced_faker_seed
                    .unwrap_or_else(|| MtRand::default().range(1, 1_000_000))
            });

            Some(seed_for_current_test(
                seed,
                statics.current_test_id.as_deref(),
            ))
        });
        if let Some(seed) = seed {
            self.faker.seed(Some(seed));
        }
    }
}

/// `seedForCurrentTest($runSeed)`: `crc32($runSeed.'::'.$testId)`.
fn seed_for_current_test(run_seed: i64, current_test_id: Option<&str>) -> i64 {
    current_test_id.map_or(run_seed, |test_id| {
        i64::from(crc32(format!("{run_seed}::{test_id}").as_bytes()))
    })
}

/// PHP's `crc32()` (IEEE 802.3).
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = 0u32.wrapping_sub(crc & 1);
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

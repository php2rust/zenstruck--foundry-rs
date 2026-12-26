//! `tests/Integration/Faker/`.
//!
//! The tests of a class that depend on one another (`#[Depends]`) share
//! the class's statics and `FakerAdapter`'s: each runs the tests it
//! depends on first.
//!
//! Upstream: zenstruck/foundry tests/Integration/Faker/ResetFakerTestTrait.php

mod faker_custom_service_kernel_test;
mod faker_seed_automatically_set_kernel_test;
mod faker_seed_automatically_set_unit_test;
mod faker_seed_do_not_conflict_with_data_provider_test;
mod faker_seed_is_not_reset_during_run_kernel_test;
mod faker_seed_set_from_env_var_kernel_test;
mod faker_seed_set_from_env_var_unit_test;
mod faker_seed_set_from_legacy_config_kernel_test;
mod faker_seed_should_not_change_if_seed_is_not_managed_by_foundry_test;

use std::sync::{Arc, Mutex};

use php2rs_zenstruck_foundry::faker_adapter::FakerAdapter;
use php2rs_zenstruck_foundry::functions::faker;
use symfony_dotenv::Globals;

use crate::kernel::globals;

/// `faker()->word()`.
fn word() -> String {
    super::persistence::generic_factory_test_case::ok(faker()).word()
}

/// `ResetFakerTestTrait::__saveAndResetFakerSeed()`: the globals without
/// `FOUNDRY_FAKER_SEED`, and the adapter's seed reset (each test has
/// globals and a thread of its own, so there is nothing to restore).
fn save_and_reset_faker_seed() -> Arc<Mutex<Globals>> {
    let globals = globals();
    set_faker_seed(&globals, None);
    FakerAdapter::reset_faker_seed(None);
    globals
}

/// Sets or removes `FOUNDRY_FAKER_SEED`.
fn set_faker_seed(globals: &Mutex<Globals>, seed: Option<&str>) {
    const NAME: &str = "FOUNDRY_FAKER_SEED";
    let mut globals = globals.lock().expect("globals");
    if let Some(seed) = seed {
        globals.env.insert(NAME, seed.into());
        globals.server.insert(NAME, seed.into());
        globals.putenv(format!("{NAME}={seed}").as_bytes());
    } else {
        globals.env.remove(&NAME.into());
        globals.server.remove(&NAME.into());
        globals.putenv(NAME.as_bytes());
    }
}

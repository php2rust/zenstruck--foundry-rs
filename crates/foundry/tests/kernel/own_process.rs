//! A test in a process of its own: PHPUnit's process starts with what
//! upstream's `.env` sets and without a database reset, which a test
//! binary's tests share.
//!
//! Upstream: none

use std::env;
use std::process::Command;

use super::one_at_a_time;

/// Set in the process [`in_own_process()`] starts.
const CHILD: &str = "FOUNDRY_TEST_OWN_PROCESS";

/// Runs `body`, the body of the test `name` of the module `module`
/// (`module_path!()`), in another process of this test binary, with the
/// environment variable `FOUNDRY_FAKER_SEED` as `faker_seed` says.
#[track_caller]
pub fn in_own_process(module: &str, name: &str, faker_seed: Option<&str>, body: impl FnOnce()) {
    if env::var_os(CHILD).is_some() {
        body();
        return;
    }

    // The test's name in the binary has no crate name.
    let module = module.split_once("::").map_or("", |(_, module)| module);
    let mut command = Command::new(env::current_exe().expect("the test binary"));
    command
        .args([&format!("{module}::{name}"), "--exact", "--nocapture"])
        .env(CHILD, "1")
        .env_remove("FOUNDRY_FAKER_SEED");
    if let Some(seed) = faker_seed {
        command.env("FOUNDRY_FAKER_SEED", seed);
    }
    // The two processes have the MongoDB server in common.
    let _one_at_a_time = one_at_a_time();
    let output = command.output().expect("the test process");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "{stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

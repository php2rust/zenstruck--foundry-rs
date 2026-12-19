//! Where the time of the kernel tests goes: with `FOUNDRY_TEST_TIMING` set,
//! each [`KernelTest`](super::foundry_test::KernelTest) writes a
//! `timing` line to the standard error when it ends, with the milliseconds
//! of each [`Phase`] and the number of times it ran.
//!
//! Upstream: none

use std::io::{self, Write as _};
use std::sync::LazyLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;
use std::{env, thread};

/// A part of a test.
#[derive(Debug, Clone, Copy)]
pub enum Phase {
    /// Configuring and compiling a container (the first of its
    /// configuration).
    Compile,
    /// Booting a kernel, with its container's configuration and compilation.
    Boot,
    /// `ResetDatabase`'s hooks, with their kernels' boots.
    ResetDatabase,
    /// The whole test.
    Test,
}

const PHASES: [(Phase, &str); 4] = [
    (Phase::Compile, "compile"),
    (Phase::Boot, "boot"),
    (Phase::ResetDatabase, "reset"),
    (Phase::Test, "test"),
];

static ENABLED: LazyLock<bool> = LazyLock::new(|| env::var_os("FOUNDRY_TEST_TIMING").is_some());

/// The microseconds and runs of each phase since the last line. The kernel
/// tests run one at a time, so they are the current test's.
static TOTALS: [(AtomicU64, AtomicU64); 4] =
    [const { (AtomicU64::new(0), AtomicU64::new(0)) }; 4];

/// A running phase; dropping it without [`Timer::stop()`] counts nothing.
#[derive(Debug)]
pub struct Timer {
    phase: Phase,
    started: Instant,
}

/// Starts `phase`.
pub fn start(phase: Phase) -> Timer {
    Timer {
        phase,
        started: Instant::now(),
    }
}

impl Timer {
    /// Ends the phase.
    pub fn stop(&self) {
        let (time, runs) = &TOTALS[self.phase as usize];
        let micros = u64::try_from(self.started.elapsed().as_micros()).unwrap_or(u64::MAX);
        time.fetch_add(micros, Ordering::Relaxed);
        runs.fetch_add(1, Ordering::Relaxed);
    }
}

/// Writes the line of the test that ends, on the standard error itself:
/// the test harness keeps what `eprintln!` prints.
pub fn report() {
    let totals = PHASES.map(|(phase, name)| {
        let (time, runs) = &TOTALS[phase as usize];
        let millis = time.swap(0, Ordering::Relaxed) / 1000;
        format!("{name}={millis}ms/{}", runs.swap(0, Ordering::Relaxed))
    });
    if *ENABLED {
        let name = thread::current().name().unwrap_or("?").to_owned();
        drop(writeln!(
            io::stderr(),
            "timing {name} {}",
            totals.join(" ")
        ));
    }
}

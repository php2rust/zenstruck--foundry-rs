//! Tests of php2rust-zenstruck-foundry: the upstream tests, ported. One
//! binary; each `tests/*.rs` file is a module.
//!
//! Upstream: none

#![allow(
    clippy::disallowed_types,
    clippy::expect_used,
    clippy::significant_drop_tightening,
    clippy::unwrap_used,
    non_snake_case,
    reason = "test code: PHPUnit's test names, a panic is a test failure, and a test keeps its kernel to its end"
)]

mod dump;
mod extension_recorded;
mod fixture;
mod integration;
mod kernel;
mod unit;

# zenstruck--foundry-rs

<a href="https://www.php2rust.io/"><img src="php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://www.php2rust.io/) · [All projects](https://github.com/php2rust)

## Purpose

The main purpose of php2rust is to support the migration of applications
built on PHP's Symfony framework to Rust. The long-term goal is to replace
all non-Rust code in those applications while preserving application behavior.

Dependencies are ported as separate projects to keep the code modular,
reduce complexity, and make each component easier to develop and maintain.

**These ports are migration components, not drop-in replacements for PHP
packages.** They provide building blocks for converting applications to Rust;
they are not intended to be installed in an existing PHP application as
package substitutes. Supported behavior is limited to each project's
documented scope.

An unofficial Rust port of [zenstruck/foundry](https://github.com/zenstruck/foundry),
2.18.0, in progress. The upstream revision is pinned in `parity/packages.tsv`; each crate's
README lists its contract, and [docs/differences.md](docs/differences.md) the known differences
from PHP. The old crate names forward to the new ones (`old-names/`).

| Crate | Package | Ports |
|---|---|---|
| [`crates/foundry/`](crates/foundry) | php2rs-zenstruck-foundry | zenstruck/foundry |
| [`crates/faker/`](crates/faker) | php2rs-fakerphp-faker | the parts of fakerphp/faker 1.24.1 that the factories of the ported tests use |

## Checks

There is no hosted CI. Run every gate locally, from any directory:

```sh
python scripts/port_check.py
```

It runs `cargo +nightly fmt --check` (rustfmt.toml has nightly-only options),
clippy with `-D warnings` (the workspace has no optional features, so
this covers `--all-features`), `cargo test --workspace --all-features`,
the script tests and the sources, parity and classes checks.
It reuses `dev_check.py full`, which runs the same with
the pinned toolchain's `cargo fmt`. Every check runs even after a
failure; the failures are listed at the end.

Not affiliated with or endorsed by the Foundry, Doctrine or Symfony projects. See LICENSE and LICENSE-UPSTREAM for the MIT licenses and copyright notices.

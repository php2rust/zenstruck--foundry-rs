//! Port of zenstruck/foundry's `config/command_stubs.php`: the
//! `make:factory` and `make:story` stubs when symfony/maker-bundle is
//! not a bundle of the kernel.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry config/command_stubs.php src/Command/StubCommand.php

#![expect(
    clippy::doc_markdown,
    reason = "the Upstream line names files as scripts/sources.sh reads them"
)]

use php2rs_compatibility_tools::value::php_array;
use symfony_dependency_injection::Result;
use symfony_dependency_injection::loader::ConfigArguments;

const STUB_COMMAND: &str = "Zenstruck\\Foundry\\Command\\StubCommand";

/// `return static function (ContainerConfigurator $container) { ... }`.
pub(super) fn configure(arguments: &ConfigArguments) -> Result<()> {
    let services = arguments.configurator.services()?;
    services
        .set(Some(".zenstruck_foundry.make_factory_command"), Some(STUB_COMMAND))?
        .args(php_array![
            "To run \"make:factory\" you need the \"MakerBundle\" which is currently not installed.\n\nTry running \"composer require symfony/maker-bundle --dev\".",
        ])?
        .tag(
            "console.command",
            php_array![
                "command" => "|make:factory",
                "description" => "Creates a Foundry object factory",
            ],
        )?;
    services
        .set(Some(".zenstruck_foundry.make_story_command"), Some(STUB_COMMAND))?
        .args(php_array![
            "To run \"make:story\" you need the \"MakerBundle\" which is currently not installed.\n\nTry running \"composer require symfony/maker-bundle --dev\".",
        ])?
        .tag(
            "console.command",
            php_array![
                "command" => "|make:story",
                "description" => "Creates a Foundry story",
            ],
        )?;
    Ok(())
}

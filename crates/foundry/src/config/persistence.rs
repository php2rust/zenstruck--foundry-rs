//! Port of zenstruck/foundry's `config/persistence.php`: the persistence
//! manager, the database reset manager, the fixtures command and resolver,
//! and the persisted objects tracker (PHP 8.4).
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry config/persistence.php

use php2rs_compatibility_tools::value::php_array;
use symfony_dependency_injection::Result;
use symfony_dependency_injection::loader::ConfigArguments;
use symfony_dependency_injection::loader::configurator::{abstract_arg, service, tagged_iterator};

/// `return static function (ContainerConfigurator $container) { ... }`.
#[expect(
    clippy::too_many_lines,
    reason = "one function, as config/persistence.php is one closure"
)]
pub(super) fn configure(arguments: &ConfigArguments) -> Result<()> {
    let services = arguments.configurator.services()?;
    services
        .set(
            Some(".zenstruck_foundry.persistence_manager"),
            Some("Zenstruck\\Foundry\\Persistence\\PersistenceManager"),
        )?
        .args(php_array![
            tagged_iterator(".foundry.persistence_strategy", None, php_array![], true),
            service(".zenstruck_foundry.persistence.reset_database_manager"),
        ])?;
    services
        .set(
            Some(".zenstruck_foundry.persistence.reset_database_manager"),
            Some("Zenstruck\\Foundry\\Persistence\\ResetDatabase\\ResetDatabaseManager"),
        )?
        .args(php_array![
            tagged_iterator(
                ".foundry.persistence.database_resetter",
                None,
                php_array![],
                true
            ),
            tagged_iterator(
                ".foundry.persistence.schema_resetter",
                None,
                php_array![],
                true
            ),
        ])?;
    services
        .set(
            Some(".zenstruck_foundry.command.load_fixtures"),
            Some("Zenstruck\\Foundry\\Command\\LoadFixturesCommand"),
        )?
        .arg(
            "$fixtureStoryResolver",
            service(".zenstruck_foundry.story.fixture_resolver"),
        )?
        .arg(
            "$databaseResetters",
            tagged_iterator(
                ".foundry.persistence.database_resetter",
                None,
                php_array![],
                true,
            ),
        )?
        .arg("$kernel", service("kernel"))?
        .arg(
            "$persistenceManager",
            service(".zenstruck_foundry.persistence_manager"),
        )?
        .tag(
            "console.command",
            php_array![
                "command" => "foundry:load-fixtures|foundry:load-stories|foundry:load-story",
                "description" => "Load stories which are marked with #[AsFixture] attribute.",
            ],
        )?;
    services
        .set(
            Some(".zenstruck_foundry.story.fixture_resolver"),
            Some("Zenstruck\\Foundry\\Story\\FixtureStoryResolver"),
        )?
        .args(php_array![
            abstract_arg("fixtureStories"),
            abstract_arg("groupedStories")
        ])?;

    // PHP_VERSION_ID >= 80400: the oracle's PHP is 8.4.
    services
        .set(
            Some(".foundry.persistence.objects_tracker"),
            Some("Zenstruck\\Foundry\\Persistence\\PersistedObjectsTracker"),
        )?
        .tag("kernel.reset", php_array!["method" => "refresh"])?
        .tag(
            "kernel.event_listener",
            php_array![
                "event" => "Symfony\\Component\\HttpKernel\\Event\\TerminateEvent",
                "method" => "refresh",
            ],
        )?
        .tag(
            "kernel.event_listener",
            php_array![
                "event" => "Symfony\\Component\\Console\\Event\\ConsoleTerminateEvent",
                "method" => "refresh",
            ],
        )?
        .tag(
            "kernel.event_listener",
            php_array![
                "event" => "Symfony\\Component\\Messenger\\Event\\WorkerMessageHandledEvent",
                "method" => "refresh",
            ],
        )?
        .tag(
            "kernel.event_listener",
            php_array![
                "method" => "afterPersistHook",
                "event" => "Zenstruck\\Foundry\\Persistence\\Event\\AfterPersist",
            ],
        )?;
    Ok(())
}

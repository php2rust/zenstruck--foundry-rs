# Differences from PHP

This is the list of the known differences between `php2rs-zenstruck-foundry` and
`zenstruck/foundry` 2.18.0, and between `php2rs-fakerphp-faker` and `fakerphp/faker`
1.24.1. Each one has its reason, and the test that fixes the behaviour of the port where
there is one.

Review: the ported code and tests compared with the PHP source of 2.18.0 on 2026-12-26.
Differences 1 to 3 are the parts that are not ported; the tests of these parts are `n/a`
in `parity/zenstruck/foundry.tsv`.
Approved by the owner on 2026-12-26.

## zenstruck/foundry

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | Proxy objects (`Proxy`, `PersistentProxyObjectFactory`). | Not ported. A proxy factory gives the exception that PHP gives with `symfony/var-exporter` 8. | `symfony/var-exporter` 8 has no `LazyProxyTrait::createLazyProxy()`, so PHPUnit skips the proxy tests of the package too. | `generic_entity_factory_test.rs::it_throws_when_proxy_is_used_with_symfony_8` |
| 2 | The Behat extension and the Rector rules. | Not ported. | Behat and Rector are tools for PHP code. | None |
| 3 | A database reset works on SQLite, MySQL and PostgreSQL. It can run migrations (modes `migrate` and `auto`), and it works with the bundle of DAMA. | It works on SQLite, MySQL and PostgreSQL. The mode `auto` works without the migrations bundle only. With this bundle, `auto` gives an error. The mode `migrate` has no resetter. | Doctrine Migrations and the DAMA bundle are not ported. | `auto_database_resetter_test.rs`, `reset_database_with_traits_test.rs` |
| 4 | The PHPUnit extension reads the attributes `#[ResetDatabase]`, `#[WithStory]` and `#[AsInMemoryTest]`. | A test calls `reset_database_before_first_test()`, `reset_database_before_each_test()`, `build_stories()` and `enable_in_memory()`. The module `phpunit` gives the order. | A Rust test has no attributes at run time and no event system. | `with_story_test.rs`, `in_memory_test.rs` |
| 5 | Factories are a class hierarchy (`ArrayFactory`, `ObjectFactory`, `PersistentObjectFactory`) that a project extends. | One type `Factory` with a `FactoryDefinition` (the functions of the project's class) and a `FactoryKind`. | Rust has no class inheritance. | `factory_test.rs` |
| 6 | Stories extend `Story`. The loaded stories belong to the process. | A trait `Story` with a `StoryClass` (name and constructor). The loaded stories belong to the thread. | Rust has no class inheritance, and Rust runs tests in threads. | `story_test.rs` |
| 7 | A story that is named by a string is loaded by the class autoloader. | `StoryClass::declare()` must name it first. If not, the result is the PHP error `Class "X" not found`. | Rust has no autoloader. | `load_fixtures_command_test.rs` |
| 8 | The instantiator reads the parameters of a constructor by reflection. | `register_constructor()` gives them. | Rust has no reflection. | `instantiator_test.rs` |
| 9 | The hydrator uses Symfony's `PropertyAccessor`. | It uses the adder and remover, the setter or the public property. It does not use `__set()` or `__call()`. | The entities are the entity objects of the ORM port. They have no magic methods. | `instantiator_test.rs`, `standard_entity_factory_relationship_test.rs` |
| 10 | A private property of a class and a private property with the same name in its parent have two values. | They have one value. | An entity object of the ORM port has one value for each property name. | None |
| 11 | `hasChanges()` computes the changes on a clone of the unit of work. | It compares the fields and the to-one associations with the original data. A change in a collection only is not a change. | The unit of work of the ORM port cannot be cloned. | `refresh_dirty_check_test.rs` |
| 12 | A test that does not use the trait `Factories` gets a deprecation (`FactoriesTraitNotUsed`). | No deprecation. | A Rust function cannot find the test class that calls it. | None |
| 13 | `Story::addState()` dispatches the event `StateAddedToStory`. | It does not. | The event is internal. Only the Behat extension uses it. | None |
| 14 | `foundry:load-fixtures` stops the static connections of the DAMA bundle. | It does not. | The DAMA bundle is not ported. | None |
| 15 | `FactoryCollection::range()` uses the global generator of `mt_rand()`, so a Faker seed fixes its result. | It has its own generator, without a seed. | The port has no generator that all code of the process shares. | None |
| 16 | `RepositoryDecorator::random()` uses `random_int()`. | It uses the generator of the crate `rand`. | The two are random generators without a seed. | `generic_entity_factory_test.rs::random` |
| 17 | The list of the tracked objects for auto-refresh belongs to the process. PHP frees tracked objects that hold each other, and they go out of the list. | The list belongs to the thread. Such objects stay in the list until Foundry shuts down. | Rust runs tests in threads, and it has no collector for objects that hold each other. | `auto_refresh_test.rs::tracker_keeps_reference_only_for_objects_in_current_scope` |
| 18 | PHPUnit calls the data providers before the first test, and Foundry's extension boots Foundry for them. | A test calls `phpunit::data_provider()` for its provider, and `phpunit::trigger_data_provider_persistence()` with the result. | A Rust test has no event system. | `data_provider_with_persistent_entity_factory_test.rs` |
| 21 | MongoDB documents and the maker commands work when their bundles are installed. | They are the optional features `mongodb` and `maker` of the crate. A kernel with one of these bundles and without the feature gets an error. | A project that does not use them does not compile their dependencies. | None |
| 22 | The maker commands read the classes of the application by reflection. | The application declares the classes and enums in `symfony_type_info::class_table`. | Rust has no reflection. | `make_factory_test.rs` |
| 23 | The maker commands write factories and stories for the PHP application. | They write the same PHP files. They do not write Rust code. | The commands are ports of the PHP commands. | `recorded_test.rs` |

## fakerphp/faker

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 19 | All languages and all providers. | English (`en_US`), and only the formatters that the factories in the ported tests use. Another formatter gives the PHP exception for an unknown format. | The package is a dependency of the Foundry tests. | `generator_test.rs::unknown_format` |
| 20 | `mt_rand()` has one state for the process, so a Faker seed changes it for all code. | Each `Generator` has its own state. | A seed of one test must not change a test in another thread. | `mt_rand_test.rs` |

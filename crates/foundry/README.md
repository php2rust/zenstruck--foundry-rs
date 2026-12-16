# Foundry

Private workspace crate: a port of `zenstruck/foundry` v2.17.1 (`47fb8260`), the
version symfony/ux-live-component's test kernel installs. MIT; Foundry source
and tests copyright Kevin Bond. Unofficial, not affiliated with or endorsed
by the Foundry, Doctrine or Symfony projects.

Each PHP file ported adds a row here; nothing outside this table is
claimed. The bundle wires Foundry's classes into the container by name;
`class_exists()` and `is_a()` look in the container's class registry (what
the application has installed). `PHP_VERSION_ID` is that of the oracle
(8.4).

The recorded vectors come from PHP 8.4.27 on a Composer install of
`oracle/composer.json` (`scripts/record.sh extension`,
`tests/data/extension.json`). The extension tests run on the class
metadata that the recorder takes from PHP's reflection of the classes the
port names, on the ux test kernel's install (DoctrineBundle, doctrine/orm,
symfony/form, validator and security-core; no maker-bundle, no
MongoDB bundle, no migrations bundle).

The service files `config/command_stubs.php`, `config/in_memory.php`,
`config/orm.php`, `config/persistence.php` and `config/services.php` are
embedded under `vendor://zenstruck/foundry/config` with their Rust ports,
which the `PhpFileLoader` that loads them runs (`config::php_files()`).

| Contract | Source | Evidence |
|---|---|---|
| The `zenstruck_foundry` tree: every option with upstream's defaults, normalizations, validation rules and messages | `src/ZenstruckFoundryBundle.php` (`configure()`) | the 12 recorded cases |
| `ZenstruckFoundryBundle::loadExtension()`: autoconfiguration of factories, stories, persistence strategies and hooks; the instantiator, faker, global state, persistence, ORM (reset modes, migrations configuration checks), in-memory and fixture story services; auto-refresh with lazy objects; upstream's messages and exception classes | `src/ZenstruckFoundryBundle.php`, `config/*.php` above, `src/ORM/DoctrineOrmVersionGuesser.php` | 12 recorded containers or exceptions (`loadExtension()` alone and with `build()` and `compile()`), including the ux test kernel's configuration |
| `ZenstruckFoundryBundle::build()` and its passes: the bundle pass (faker providers, hooks), `InMemoryCompilerPass`, `AsFixtureStoryCompilerPass` | `src/ZenstruckFoundryBundle.php`, `src/InMemory/DependencyInjection/InMemoryCompilerPass.php`, `src/DependencyInjection/AsFixtureStoryCompilerPass.php` | the compiled recorded containers |

| `Configuration` (`instance()`, `boot()` with a configuration or a closure that gets it, `shutdown()`, `persistence()`, `isPersistenceAvailable()`, `isPersistenceEnabled()`), `FakerAdapter`, `LazyValue` | `src/Configuration.php`, `src/FakerAdapter.php`, `src/LazyValue.php` | symfony--ux-rs's Doctrine tests |
| `Instantiator` (`withConstructor()`, `withoutConstructor()`, extra attributes allowed or not; constructor parameter names given with `register_constructor()`), `Hydrator` (an adder and remover pair for a collection, a public setter or property; `add()` for an inverse side), `PropertyLocator` | `src/Object/Instantiator.php`, `src/Object/Hydrator.php`, `src/Object/Mapping/PropertyLocator.php` | `hydrator.rs` unit tests; symfony--ux-rs's Doctrine tests |
| `PersistentObjectFactory` (`createOne()`, `createMany()`, `many()`, `with()`, `defaults()`, persist modes, the before/after instantiate and after persist hooks, normalized attributes and lazy values), `FactoryCollection`, the `persist()`, `persistent_factory()`, `refresh()` and `delete()` functions | `src/Persistence/PersistentObjectFactory.php`, `src/ObjectFactory.php`, `src/Factory.php`, `src/FactoryCollection.php`, `src/Persistence/functions.php`, `src/AnonymousFactoryGenerator.php` | symfony--ux-rs's Doctrine tests |
| `PersistenceManager` (`save()`, scheduled inserts, `flush()`, `refresh()`, `reattach()`, `delete()` (no proxies or lazy objects), `isPersisted()`), `PersistenceStrategy`, `OrmV3PersistenceStrategy` | `src/Persistence/PersistenceManager.php`, `src/Persistence/PersistenceStrategy.php`, `src/ORM/OrmV3PersistenceStrategy.php`, `src/ORM/AbstractORMPersistenceStrategy.php` | symfony--ux-rs's Doctrine tests |
| `ResetDatabaseManager` and `SchemaDatabaseResetter` (SQLite: the database file emptied, then the schema created by `SchemaTool`); the `Factories` and `ResetDatabase` traits as `test::factories` and `test::reset_database` | `src/Persistence/ResetDatabase/ResetDatabaseManager.php`, `src/ORM/ResetDatabase/SchemaDatabaseResetter.php`, `src/Test/Factories.php`, `src/Test/ResetDatabase.php` | symfony--ux-rs's Doctrine tests |
| The run-time services' constructors (`services::run_time_classes()`, adopted by `build()`) | `config/*.php` | symfony--ux-rs's test kernel |

## Known differences from PHP

| Area | PHP | This port | Why |
|---|---|---|---|
| Relationships | Inverse sides and collections wired when a factory makes related objects | The inverse side of a `ManyToOne` is wired (after instantiate, as upstream); the inverse side of a `OneToOne` or a `OneToMany`, and `skipInverseWiringFor()`, fail with a `LogicException` ("... is not ported") | symfony--ux-rs's tests use only `ManyToOne` |
| `Hydrator` | Symfony's `PropertyAccessor` | Its `writeCollection()` with the adder and remover of a singular (`EnglishInflector`), else the public setter (the ORM's registered method body) or the public property; no `__set()` or `__call()` | The entities are php2rust-doctrine-orm `EntityObject`s |
| `hasChanges()` | `computeChangeSet()` on a clone of the unit of work | The entity's fields and to-one associations compared with its original data | php2rust-doctrine-orm's unit of work cannot be cloned |
| Database resetters | SQLite, MySQL, PostgreSQL; migrations | SQLite with `SchemaTool` | The ux test kernel's database |
| Proxies, stories, in-memory repositories, makers | Ported | Not ported | No ported test uses them |

Not ported: `config/makers.php` and `config/mongo.php` (a kernel with
symfony/maker-bundle or `DoctrineMongoDBBundle` gets an error), the Behat
extension, stories, proxies and in-memory repositories. The upstream PHPUnit
tests are listed in `parity/zenstruck/foundry.tsv`; none is ported one by
one yet: they need Foundry's own test kernels and fixtures.

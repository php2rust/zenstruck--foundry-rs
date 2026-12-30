<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# Foundry

A port of `zenstruck/foundry` v2.18.0 (`c8a3dd53`). MIT; Foundry source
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

Optional features: `mongodb` (documents of the MongoDB ODM) and `maker`
(`make:factory` and `make:story`). The tests need the two.

The service files `config/command_stubs.php`, `config/in_memory.php`,
`config/makers.php`, `config/mongo.php`, `config/orm.php`, `config/persistence.php` and `config/services.php` are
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
| `PersistenceManager` (`save()`, scheduled inserts, `flush()`, `refresh()`, `reattach()`, `delete()` (no proxies), `isPersisted()`), `PersistenceStrategy`, `OrmV3PersistenceStrategy` | `src/Persistence/PersistenceManager.php`, `src/Persistence/PersistenceStrategy.php`, `src/ORM/OrmV3PersistenceStrategy.php`, `src/ORM/AbstractORMPersistenceStrategy.php` | symfony--ux-rs's Doctrine tests |
| `ResetDatabaseManager` and `SchemaDatabaseResetter` (SQLite: the database file emptied; MySQL and PostgreSQL: the database dropped and created with the commands of DoctrineBundle; then the schema created by `SchemaTool`); the `Factories` and `ResetDatabase` traits as `test::factories` and `test::reset_database` | `src/Persistence/ResetDatabase/ResetDatabaseManager.php`, `src/ORM/ResetDatabase/SchemaDatabaseResetter.php`, `src/Test/Factories.php`, `src/Test/ResetDatabase.php` | symfony--ux-rs's Doctrine tests |
| The run-time services' constructors (`services::run_time_classes()`, adopted by `build()`) | `config/*.php` | symfony--ux-rs's test kernel |
| `Factory` (`new()`, `createOne()`, `createMany()`, `createRange()`, `createSequence()`, `many()`, `range()`, `sequence()`, `distribute()`, `with()`, the create helpers called on an instance (deprecated), undefined static and instance methods), `ArrayFactory`, `ObjectFactory` (`instantiateWith()`, `beforeInstantiate()`, `afterInstantiate()`, `reuse()`), `FactoryCollection` (`applyStateMethod()` with upstream's messages), `LazyValue` (`lazy()`, `memoize()`, `force()`), the `factory()`, `object()`, `set()` and `get()` functions | `src/Factory.php`, `src/ArrayFactory.php`, `src/ObjectFactory.php`, `src/FactoryCollection.php`, `src/LazyValue.php`, `src/functions.php` | `tests/unit/` (`ArrayFactoryTest`, `FactoryCollectionTest`, `FactoryTest`, `LazyValueTest`, `ObjectFactoryTest`, `ReuseEntityTest`) |
| `Instantiator` (named constructors, callables, variadic parameters, `allowExtra()`, `alwaysForce()`, hydration disabled), `Hydrator` (`set()`, `force()`, `hydrateFromSnapshot()` with mangled private and protected names) | `src/Object/Instantiator.php`, `src/Object/Hydrator.php` | `InstantiatorTest`, `HydratorTest` |
| `FakerAdapter` seeds (managed, forced from the configuration or the environment, per test), `UnitTestConfig`, `StoryRegistry` without the bundle | `src/FakerAdapter.php`, `src/Test/UnitTestConfig.php`, `src/StoryRegistry.php` | `FakerAdapterTest`, `ServiceStoryTest` |
| `PersistentObjectFactory` without persistence (`findOrCreate()`, `randomOrCreate()`, `withoutDoctrineEvents()`), `DoctrineEventsScope`, `PersistenceManager::transactional()`, `AbstractORMPersistenceStrategy::transactional()` | `src/Persistence/PersistentObjectFactory.php`, `src/Persistence/DoctrineEventsScope.php`, `src/Persistence/PersistenceManager.php`, `src/ORM/AbstractORMPersistenceStrategy.php` | `PersistentObjectFactoryTest`, `WithoutDoctrineEventsUnitTest`, `DoctrineEventsScopeTest`, `PersistenceManagerTransactionalTest`, `OrmTransactionalTest` |
| The bundle's configuration defaults and `loadExtension()` services (faker, instantiator, reset modes) | `src/ZenstruckFoundryBundle.php` | `ZenstruckFoundryBundleTest` |
| `RepositoryDecorator` (`find()` by id or criteria, `findOrFail()`, `findAll()`, `findBy()` with factories in the criteria, `findOneBy()`, `first()`, `last()`, `count()`, `truncate()`, `random()`, `randomSet()`, `randomRange()`, iteration), `RepositoryAssertions` (zenstruck/assert's messages, recorded), `PersistentObjectFactory`'s repository helpers (`repository()`, `assert()`, `find()`, `findBy()`, `first()`, `last()`, `random()`, `randomSet()`, `randomRange()`, `count()`, `truncate()`, `all()`, `findOrCreate()`, `randomOrCreate()`, `randomRangeOrCreate()`), `PersistenceManager::flushAfter()`, `repositoryFor()` and `truncate()`, the ORM strategy's `truncate()`, the `save()`, `flush_after()`, `repository()`, `disable_persisting()` and `enable_persisting()` functions | `src/Persistence/RepositoryDecorator.php`, `src/Persistence/RepositoryAssertions.php`, `src/Persistence/PersistentObjectFactory.php`, `src/Persistence/PersistenceManager.php`, `src/ORM/AbstractORMPersistenceStrategy.php`, `src/Persistence/functions.php` | `tests/integration/orm/` (`GenericEntityFactoryTest`, `GenericEntityRepositoryDecoratorTest`, `PersistenceManagerTest`, `RefreshDirtyCheckTest`) |
| `FactoryRegistry` (factories taken from the container, `InMemoryFactoryRegistry` delegating to it), `Story` (`load()`, `get()`, states, pools, `getPool()`, `getRandom()`, `getRandomSet()`, `getRandomRange()`, upstream's messages), `StoryRegistry` (story services, then `new $class()`) | `src/FactoryRegistry.php`, `src/InMemory/InMemoryFactoryRegistry.php`, `src/Story.php`, `src/StoryRegistry.php` | `ArrayFactoryTest`, `ObjectFactoryTest`, `ServiceStoryTest`, `FactoryWithHooksInInitializeTest`, `StoryTest` (`tests/integration/`) |
| `PersistentObjectFactory`'s relationships: the inverse side of a `OneToOne` (nullable checks with `PropertyLocator`, upstream's messages), of a `OneToMany` (`skipInverseWiringFor()`, indexed collections, `Hydrator::addAll()`), `NO_PERSIST_BUT_SCHEDULE_FOR_INSERT`; `Hydrator` with `PropertyAccessor`'s getter-setter methods (`addContact` as an attribute); `RepositoryDecorator` criteria with embeddables expanded (`embeddablePropertiesFor()`) | `src/Persistence/PersistentObjectFactory.php`, `src/Object/Hydrator.php`, `src/Persistence/RepositoryDecorator.php`, `src/Persistence/PersistenceManager.php`, `src/ORM/AbstractORMPersistenceStrategy.php` | `ORM/EntityRelationship/` (`Standard*`, `StandardEntityFlushOnceDisabled*`, `Polymorphic*`), `ORM/ReuseEntityTest`, `ORM/AccessorDirectionalityTest`, `ORM/EmbeddableEntityFactoryTest` |
| Foundry's test kernel (`TestKernel` on `FoundryTestKernel`): FrameworkBundle, DoctrineBundle with `DATABASE_URL` on a SQLite file in a temporary directory, DoctrineMongoDBBundle with `MONGO_URL`, MakerBundle, the bundle, the fixture services and the `config/*.yaml` environments | `tests/Fixture/TestKernel.php`, `tests/Fixture/FoundryTestKernel.php`, `tests/Fixture/config/*.yaml` | `tests/kernel/` on `tests/data/kernel.json` (`scripts/record.sh kernel`: the classes PHP declared, the fixture entities' mapping, each environment's public services or compile error) |
| Doctrine events turned off while a factory creates (`withoutDoctrineEvents()`: global listeners and the entity listeners of a class hierarchy, all or by class), collections indexed by a join column, deferred persists of `create()` calls in hooks | `src/ORM/AbstractORMPersistenceStrategy.php`, `src/ORM/OrmV3PersistenceStrategy.php`, `src/Persistence/PersistentObjectFactory.php` | `WithoutDoctrineEventsTest`, `EdgeCasesRelationshipTest`, `DeferredPersistTest`, `CascadePersistPermutationsTest` |
| Foundry's events (`BeforeInstantiate`, `AfterInstantiate`, `AfterPersist`) dispatched on the application's dispatcher, and the `#[AsFoundryHook]` listeners | `src/Object/Event/*.php`, `src/Persistence/Event/AfterPersist.php`, `src/ObjectFactory.php`, `src/Persistence/PersistentObjectFactory.php` | `EventsTest` |
| `foundry:load-fixtures` (names and groups, `--append`, `--no-transaction`, the questions) and `FixtureStoryResolver` | `src/Command/LoadFixturesCommand.php`, `src/Story/FixtureStoryResolver.php`, `src/Story/FixtureStoryNotFound.php` | `LoadFixturesCommandTest` |
| In-memory repositories: `enable_in_memory()` (`#[AsInMemoryTest]`), the registry of the application's repositories, `GenericInMemoryRepository`, and the Doctrine repository on them | `src/InMemory/*.php`, `src/PHPUnit/EnableInMemoryOnPreparationStarted.php` | `tests/integration/in_memory/` |
| Auto-refresh of the persisted objects with lazy ghosts (`enable_auto_refresh_with_lazy_objects`, `withAutorefresh()`, `withoutAutorefresh()`, `refresh_all()`) | `src/Persistence/PersistedObjectsTracker.php`, `src/Persistence/InitializeTrackedGhostsBeforeFlushListener.php`, `src/Persistence/PersistenceManager.php` | `tests/integration/orm/auto_refresh_test.rs` |
| Factories in data providers (`phpunit::data_provider()`, `phpunit::trigger_data_provider_persistence()`) | `src/PHPUnit/DataProvider/*.php`, `src/Persistence/ProxyGenerator.php` (`wrapFactory()`, `unwrap()`) | `tests/integration/data_provider/` |
| `build_stories()` (`#[WithStory]` of a class, its parents and a method) | `src/PHPUnit/BuildStoryOnTestPrepared.php` | `tests/integration/attribute/with_story_test.rs` |
| Global stories (`global_state`: story classes and invokable services), loaded at each database reset; the application's own resetters (`ResetterService`) | `src/StoryRegistry.php`, `src/Persistence/ResetDatabase/ResetDatabaseManager.php` | `tests/integration/reset_database/` on `ResetDatabaseTestKernel` |
| `AutoDatabaseResetter` without the migrations bundle | `src/ORM/ResetDatabase/AutoDatabaseResetter.php` | `AutoDatabaseResetterTest` |
| Documents of the MongoDB ODM (feature `mongodb`): persistence, repositories, auto-refresh, embedded documents, Doctrine events turned off, `MongoSchemaResetter` | `src/Mongo/*.php`, `config/mongo.php` | `tests/integration/mongo/`, `DataProviderWithPersistentDocumentFactoryTest`, the `ResetDatabase/` classes |
| `make:factory` and `make:story` (feature `maker`), which write the PHP classes that upstream's commands write | `src/Maker/`, `config/makers.php`, `skeleton/*.tpl.php` | `tests/integration/maker/`: upstream's tests with its expected files, and `tests/data/makers.json` (`scripts/record.sh makers`), the files that PHP writes |

## Known differences from PHP

See [docs/differences.md](../../docs/differences.md).

Not ported: the Behat extension, the Rector rules, the migrations and DAMA
resetters, and proxies. The upstream PHPUnit
tests are listed in `parity/zenstruck/foundry.tsv`. The unit tests
(`tests/Unit/`) are ported in `tests/unit/`, on the fixture classes and
factories of `tests/fixture/`, except:

- the proxy tests (`ProxyGeneratorTest`, four of `FactoryTest`,
  `ReuseEntityTest::it_can_reuse_a_proxy_object`): `n/a` in the ledger, see
  below;
- `ZenstruckFoundryBundleTest::cannot_enable_auto_refresh_with_lazy_objects_if_not_php84`:
  it requires PHP < 8.4;
- two tests of `AutoDatabaseResetterTest`, and `DamaDatabaseResetterTest`:
  they need doctrine/migrations and dama/doctrine-test-bundle, which are not
  ported;
- `HydratorTest::can_hydrate_from_snapshot_with_inherited_properties`: see
  difference 10.

The integration tests (`tests/Integration/`) run in `tests/integration/` on
Foundry's test kernel (`tests/kernel/`), with `DATABASE_URL` on SQLite and,
for the tests with documents, `MONGO_URL` from `MONGODB_URI`.
`FOUNDRY_DATABASE_URL` gives another database, for example of MySQL or
PostgreSQL; the tests drop it and create it again. Each test takes the kernel lock, as PHPUnit runs one test
at a time. Ported: `ArrayFactoryTest`, `ObjectFactoryTest`,
`ServiceStoryTest`, `Persistence/FactoryWithHooksInInitializeTest`,
`Persistence/GenericFactoryUsingBeforeHooksAndResetDatabaseTraitTest`,
`Persistence/StoryTest`, `EventsTest`, `Command/LoadFixturesCommandTest`,
`Faker/` and `ForceFactoriesTraitUsage/` (except as below),
`ORM/GenericEntityFactoryTest`, `ORM/GenericEntityRepositoryDecoratorTest`,
`ORM/PersistenceManagerTest`, `ORM/RefreshDirtyCheckTest`,
`ORM/EntityRelationship/` (`Standard*`, `StandardEntityFlushOnceDisabled*`,
`Polymorphic*`), `ORM/ReuseEntityTest`, `ORM/AccessorDirectionalityTest`,
`ORM/EmbeddableEntityFactoryTest`, `ORM/DeferredPersistTest`,
`ORM/EdgeCasesRelationshipTest`, `ORM/WithoutDoctrineEventsTest`,
`ORM/CascadePersistPermutationsTest`, `InMemory/`, `Attribute/WithStory/`,
`Persistence/GenericFactoryUsingBeforeHooksAndResetDatabaseAttributeTest`,
`ORM/AutoRefreshTest` and `DataProvider/` (with `USE_PHP_84_LAZY_OBJECTS=1`
where upstream requires it), `tests/WebTestCase/` and
the classes of `ResetDatabase/`, on their own kernel (`ResetDatabaseTestKernel`). The tests
that need a PHP process of their own run in a child process of the test
binary (`tests/kernel/own_process.rs`).
`#[UsingRelationships]` gives no data sets: phpunit.xml.dist does not
register the extension whose parser makes them, so each relationship test
runs once on the entities' mapping (`CascadePersistPermutationsTest`, which
requires PHPUnit 13.1 and that extension, on the one data set it gives
without DAMA's bundle). Not ported:

- `it_runs_the_migrations_of_every_configuration_file` of the
  `ResetDatabase/` classes: Doctrine Migrations is not ported;
- `can_create_object_in_another_schema` of the same classes: upstream skips
  it without PostgreSQL.

`n/a` in the ledger (220 rows): these 4, the 3 resetter tests above, 9 tests of the deprecation for a test class
without the `Factories` trait (difference 12), an incomplete upstream test, a
test of PHPUnit's event objects, `HydratorTest`'s and the PHP < 8.4 test above,
and 200 rows because symfony/var-exporter 8.2.2 has no
`LazyProxyTrait::createLazyProxy()` and PHPUnit skips them:
`GenericEntityProxyFactoryTest`, `GenericDocumentProxyFactoryTest`,
`ProxyEntityFactoryRelationshipTest`,
`ProxyGenericEntityRepositoryDecoratorTest`, `ProxyGeneratorTest`,
`DataProviderWithProxyPersistentEntityFactoryTest`,
`DataProviderWithProxyPersistentDocumentFactoryTest`, four tests of
`FactoryTest`, `ReuseEntityTest::it_can_reuse_a_proxy_object` and
`DataProviderWithInMemoryTest::it_can_create_in_memory_objects_in_data_provider_with_legacy_proxy`.

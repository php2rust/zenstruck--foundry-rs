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
MongoDB bundle, no migrations bundle). The MongoDB tests run against a
server (`MONGO_URL`); without one they are skipped, as PHPUnit skips them.

The service files `config/command_stubs.php`, `config/in_memory.php`,
`config/mongo.php`, `config/orm.php`, `config/persistence.php` and
`config/services.php` are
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
| `PersistenceManager` (`save()`, scheduled inserts, `flush()`, `refresh()`, `reattach()`, `delete()`, `isPersisted()`), `PersistenceStrategy`, `OrmV3PersistenceStrategy` | `src/Persistence/PersistenceManager.php`, `src/Persistence/PersistenceStrategy.php`, `src/ORM/OrmV3PersistenceStrategy.php`, `src/ORM/AbstractORMPersistenceStrategy.php` | symfony--ux-rs's Doctrine tests |
| `ResetDatabaseManager` and `SchemaDatabaseResetter` (SQLite: the database file emptied, then the schema created by `SchemaTool`); the `Factories` and `ResetDatabase` traits as `test::factories` and `test::reset_database` | `src/Persistence/ResetDatabase/ResetDatabaseManager.php`, `src/ORM/ResetDatabase/SchemaDatabaseResetter.php`, `src/Test/Factories.php`, `src/Test/ResetDatabase.php` | symfony--ux-rs's Doctrine tests |
| The run-time services' constructors (`services::run_time_classes()`, adopted by `build()`) | `config/*.php` | symfony--ux-rs's test kernel |
| `Factory` (`new()`, `createOne()`, `createMany()`, `createRange()`, `createSequence()`, `many()`, `range()`, `sequence()`, `distribute()`, `with()`, the create helpers called on an instance (deprecated), undefined static and instance methods), `ArrayFactory`, `ObjectFactory` (`instantiateWith()`, `beforeInstantiate()`, `afterInstantiate()`, `reuse()`), `FactoryCollection` (`applyStateMethod()` with upstream's messages), `LazyValue` (`lazy()`, `memoize()`, `force()`), the `factory()`, `object()`, `set()` and `get()` functions | `src/Factory.php`, `src/ArrayFactory.php`, `src/ObjectFactory.php`, `src/FactoryCollection.php`, `src/LazyValue.php`, `src/functions.php` | `tests/unit/` (`ArrayFactoryTest`, `FactoryCollectionTest`, `FactoryTest`, `LazyValueTest`, `ObjectFactoryTest`, `ReuseEntityTest`) |
| `Instantiator` (named constructors, callables, variadic parameters, `allowExtra()`, `alwaysForce()`, hydration disabled), `Hydrator` (`set()`, `force()`, `hydrateFromSnapshot()` with mangled private and protected names) | `src/Object/Instantiator.php`, `src/Object/Hydrator.php` | `InstantiatorTest`, `HydratorTest` |
| `FakerAdapter` seeds (managed, forced from the configuration or the environment, per test), `UnitTestConfig`, `StoryRegistry` without the bundle | `src/FakerAdapter.php`, `src/Test/UnitTestConfig.php`, `src/StoryRegistry.php` | `FakerAdapterTest`, `ServiceStoryTest` |
| `PersistentObjectFactory` without persistence (`findOrCreate()`, `randomOrCreate()`, `withoutDoctrineEvents()`), `DoctrineEventsScope`, `PersistenceManager::transactional()`, `AbstractORMPersistenceStrategy::transactional()` | `src/Persistence/PersistentObjectFactory.php`, `src/Persistence/DoctrineEventsScope.php`, `src/Persistence/PersistenceManager.php`, `src/ORM/AbstractORMPersistenceStrategy.php` | `PersistentObjectFactoryTest`, `WithoutDoctrineEventsUnitTest`, `DoctrineEventsScopeTest`, `PersistenceManagerTransactionalTest`, `OrmTransactionalTest` |
| The bundle's configuration defaults and `loadExtension()` services (faker, instantiator, reset modes) | `src/ZenstruckFoundryBundle.php` | `ZenstruckFoundryBundleTest` |
| `RepositoryDecorator` (`find()` by id or criteria, `findOrFail()`, `findAll()`, `findBy()` with factories in the criteria, `findOneBy()`, `first()`, `last()`, `count()`, `truncate()`, `random()`, `randomSet()`, `randomRange()`, iteration), `RepositoryAssertions` (zenstruck/assert's messages, recorded), `PersistentObjectFactory`'s repository helpers (`repository()`, `assert()`, `find()`, `findBy()`, `first()`, `last()`, `random()`, `randomSet()`, `randomRange()`, `count()`, `truncate()`, `all()`, `findOrCreate()`, `randomOrCreate()`, `randomRangeOrCreate()`), `PersistenceManager::flushAfter()`, `repositoryFor()` and `truncate()`, the ORM strategy's `truncate()`, the `save()`, `flush_after()`, `repository()`, `disable_persisting()` and `enable_persisting()` functions | `src/Persistence/RepositoryDecorator.php`, `src/Persistence/RepositoryAssertions.php`, `src/Persistence/PersistentObjectFactory.php`, `src/Persistence/PersistenceManager.php`, `src/ORM/AbstractORMPersistenceStrategy.php`, `src/Persistence/functions.php` | `tests/integration/orm/` (`GenericEntityFactoryTest`, `GenericEntityRepositoryDecoratorTest`, `PersistenceManagerTest`, `RefreshDirtyCheckTest`) |
| `FactoryRegistry` (factories taken from the container, `InMemoryFactoryRegistry` delegating to it), `Story` (`load()`, `get()`, states, pools, `getPool()`, `getRandom()`, `getRandomSet()`, `getRandomRange()`, upstream's messages), `StoryRegistry` (story services, then `new $class()`) | `src/FactoryRegistry.php`, `src/InMemory/InMemoryFactoryRegistry.php`, `src/Story.php`, `src/StoryRegistry.php` | `ArrayFactoryTest`, `ObjectFactoryTest`, `ServiceStoryTest`, `FactoryWithHooksInInitializeTest`, `StoryTest` (`tests/integration/`) |
| `PersistentObjectFactory`'s relationships: the inverse side of a `OneToOne` (nullable checks with `PropertyLocator`, upstream's messages), of a `OneToMany` (`skipInverseWiringFor()`, indexed collections, `Hydrator::addAll()`), `NO_PERSIST_BUT_SCHEDULE_FOR_INSERT`; `Hydrator` with `PropertyAccessor`'s getter-setter methods (`addContact` as an attribute); `RepositoryDecorator` criteria with embeddables expanded (`embeddablePropertiesFor()`) | `src/Persistence/PersistentObjectFactory.php`, `src/Object/Hydrator.php`, `src/Persistence/RepositoryDecorator.php`, `src/Persistence/PersistenceManager.php`, `src/ORM/AbstractORMPersistenceStrategy.php` | `ORM/EntityRelationship/` (`Standard*`, `StandardEntityFlushOnceDisabled*`, `Polymorphic*`), `ORM/ReuseEntityTest`, `ORM/AccessorDirectionalityTest`, `ORM/EmbeddableEntityFactoryTest` |
| Foundry's test kernel (`TestKernel` on `FoundryTestKernel`): FrameworkBundle, DoctrineBundle with `DATABASE_URL` on a SQLite file in a temporary directory, DoctrineMongoDBBundle when `MONGO_URL` is set, the bundle, the fixture services, controllers and routes, and the `config/*.yaml` environments | `tests/Fixture/TestKernel.php`, `tests/Fixture/FoundryTestKernel.php`, `tests/Fixture/config/*.yaml` | `tests/kernel/` on `tests/data/kernel.json` (`scripts/record.sh kernel`: the classes PHP declared, the fixture entities' mapping, each environment's public services or compile error) |
| Doctrine events turned off while a factory creates (`withoutDoctrineEvents()`: global listeners and the entity listeners of a class hierarchy, all or by class), collections indexed by a join column, deferred persists of `create()` calls in hooks | `src/ORM/AbstractORMPersistenceStrategy.php`, `src/ORM/OrmV3PersistenceStrategy.php`, `src/Persistence/PersistentObjectFactory.php` | `WithoutDoctrineEventsTest`, `EdgeCasesRelationshipTest`, `DeferredPersistTest`, `CascadePersistPermutationsTest` |
| Foundry's events (`BeforeInstantiate`, `AfterInstantiate`, `AfterPersist`) dispatched on the application's dispatcher, and the `#[AsFoundryHook]` listeners | `src/Object/Event/*.php`, `src/Persistence/Event/AfterPersist.php`, `src/ObjectFactory.php`, `src/Persistence/PersistentObjectFactory.php` | `EventsTest` |
| `foundry:load-fixtures` (names and groups, `--append`, `--no-transaction`, the questions) and `FixtureStoryResolver` | `src/Command/LoadFixturesCommand.php`, `src/Story/FixtureStoryResolver.php`, `src/Story/FixtureStoryNotFound.php` | `LoadFixturesCommandTest` |
| Global stories (`global_state`: story classes and invokable services), loaded at each database reset; the application's own resetters (`ResetterService`) | `src/StoryRegistry.php`, `src/Persistence/ResetDatabase/ResetDatabaseManager.php` | `tests/integration/reset_database/` on `ResetDatabaseTestKernel` |
| `MongoPersistenceStrategy` and `MongoSchemaResetter` (the bundle's `doctrine:mongodb:schema:drop` and `:create` commands for each document manager) | `src/Mongo/MongoPersistenceStrategy.php`, `src/Mongo/MongoSchemaResetter.php`, `src/Mongo/MongoResetter.php`, `config/mongo.php` | `tests/integration/mongo/`, with a server |
| Auto-refresh with PHP 8.4's lazy objects (`PersistedObjectsTracker`, `assert_persisted()`, `assert_not_persisted()`) | `src/Persistence/PersistedObjectsTracker.php`, `src/Persistence/PersistenceManager.php`, `src/Persistence/functions.php` | `Mongo/AutoRefreshTest` (the ORM's is pending, see below) |
| In-memory repositories (`InMemoryRepository`, `GenericInMemoryRepository`, the registries and the Doctrine adapter; `find()` by id refused, one `orderBy` field) | `src/InMemory/*.php` | `tests/integration/in_memory/` |
| The PHPUnit extension: `phpunit::foundry_extension::FoundryExtension`, called by the test harness at PHPUnit's events, with the `#[ResetDatabase]`, `#[WithStory]` and `#[AsInMemoryTest]` attributes as `phpunit::Attribute` values and `enabled-auto-reset` | `src/PHPUnit/FoundryExtension.php`, `src/PHPUnit/*.php`, `src/PHPUnit/ResetDatabase/*.php`, `src/Attribute/ResetDatabase.php`, `src/Attribute/WithStory.php`, `src/InMemory/AsInMemoryTest.php` | `Attribute/WithStory/`, `InMemory/`, the classes of `ResetDatabase/` with the attribute, `ForceFactoriesTraitUsage/UsingExtension/` |
| Factories in data providers: a lazy ghost that its factory creates when the test is prepared (`ProxyGenerator::wrapFactory()`, `unwrap()`) | `src/Persistence/ProxyGenerator.php`, `src/PHPUnit/DataProvider/*.php` | `tests/integration/data_provider/`, `FakerSeedDoNotConflictWithDataProviderTest` |
| `ZenstruckFoundryBundle::boot()`: boots Foundry with the container's configuration when nothing booted it | `src/ZenstruckFoundryBundle.php` | `tests/integration/` |
| `FactoriesTraitNotUsed`: the deprecation for a kernel test case without the `Factories` trait | `src/Exception/FactoriesTraitNotUsed.php` | `ForceFactoriesTraitUsage/` |

## Known differences from PHP

| Area | PHP | This port | Why |
|---|---|---|---|
| `Hydrator` | Symfony's `PropertyAccessor` | Its `writeCollection()` with the adder and remover of a singular (`EnglishInflector`), else the public setter (the ORM's registered method body) or the public property; no `__set()` or `__call()` | The entities are php2rust-doctrine-orm `EntityObject`s |
| `hasChanges()` | `computeChangeSet()` on a clone of the unit of work | The entity's fields and to-one associations compared with its original data | php2rust-doctrine-orm's unit of work cannot be cloned |
| Database resetters | SQLite, MySQL, PostgreSQL; migrations | SQLite with `SchemaTool` | The ux test kernel's database |
| Proxy classes (`ProxyGenerator::wrap()`, `PersistentProxyObjectFactory`), makers | Ported | Not ported | The pinned install's symfony/var-exporter 8.2 has no `LazyProxyTrait` (recorded: `canUseLegacyProxy()` is false), so PHPUnit skips the proxy tests; symfony/maker-bundle is not ported |
| Story classes named by a string (`#[AsFixture]` stories, `global_state`) | `$class::load()`, the class autoloaded | `StoryClass::declare()` first; PHP's `Error` (`Class "X" not found`) for another name | Rust has no class autoloading |
| `FactoriesTraitNotUsed` | Finds the running test case in `debug_backtrace()` | The harness names it with `set_running_kernel_test_case()` | A Rust function cannot find the test class that calls it |
| The PHPUnit extension | Subscribers to PHPUnit's events, which reflect on the test class | The harness calls a method per event with a `TestMethod` (class, method, attributes); a failed first reset is returned to it (no `exit-on-reset-database-failure`), and the faker seed is not displayed at the end | Rust's test runner emits no events |
| Statics (`Configuration`, `FakerAdapter`, `PersistedObjectsTracker`, `FoundryExtension::$enabled`) | One per process | One per thread | Each Rust test runs on its own thread |
| `StateAddedToStory` | Dispatched by `addState()` | Not dispatched | An internal event; its listener is in the Behat extension, which is not ported |
| `LoadFixturesCommand` | Turns DAMA's static connections off | Does not | dama/doctrine-test-bundle is not ported |
| Stories | A `Story` subclass with `build()` and its own methods | A `StoryClass` (name and constructor) and a `Story` trait (`build()` on a `StoryObject` that holds the states and pools); the instances are per thread | Rust has no inheritance; PHP's static `$instances` belong to the process, a test thread here |
| Factory classes | A class hierarchy (`ArrayFactory`, `ObjectFactory`, `PersistentObjectFactory`) with user subclasses | One `Factory` type over a `FactoryDefinition` (the user class: `defaults()`, `initialize()`, its state methods as `FactoryMethod`s) and a `FactoryKind` | Rust has no inheritance; `applyStateMethod()` reflects on the declared methods |
| `FactoryCollection::range()` | `mt_rand()` | Its own Mersenne Twister, not seeded by Faker | The PHP engine's generator is per process |
| `transactional()` on the ORM | `Connection` mocked by PHPUnit | `TransactionalConnection` (implemented by php2rust-dbal's `Connection`), so `OrmTransactionalTest` runs `transactional_on()` with counting doubles | php2rust-dbal's `Connection` is a concrete type |
| `random()` | `random_int()` | `rand`'s thread generator | php2rust-value has no `random_int()`; the objects picked are random in both (`shuffle()` and `mt_rand()` of `randomRange()`, `randomRangeOrCreate()` and stories are php2rust-value's) |
| Test kernel | MakerBundle registered; the compiled container is read from the cache directory | No MakerBundle (not in the oracle's install either); a compiled container is kept in memory per kernel configuration and reused by the tests of the process (`tests/kernel/container_cache.rs`) | Nothing runs makers; the port has no dumped container to load |
| `hydrateFromSnapshot()` | One slot per declaring class for a private property shadowed by a parent's | One slot per name | php2rust-doctrine-orm's `EntityObject` keeps one value per property name |

Not ported: `config/makers.php` (a kernel with symfony/maker-bundle gets
an error), the Behat extension and proxy classes. The upstream PHPUnit
tests are listed in `parity/zenstruck/foundry.tsv`. The unit tests
(`tests/Unit/`) are ported in `tests/unit/`, on the fixture classes and
factories of `tests/fixture/`, except:

- the proxy tests (`ProxyGeneratorTest`, four of `FactoryTest`,
  `ReuseEntityTest::it_can_reuse_a_proxy_object`): `n/a` in the ledger, see
  below;
- `ZenstruckFoundryBundleTest::cannot_enable_auto_refresh_with_lazy_objects_if_not_php84`:
  it requires PHP < 8.4;
- `AutoDatabaseResetterTest` and `DamaDatabaseResetterTest`: they need
  doctrine/migrations and dama/doctrine-test-bundle, which the install has
  not (PHPUnit skips them);
- `HydratorTest::can_hydrate_from_snapshot_with_inherited_properties`: see
  `hydrateFromSnapshot()` above.

The integration tests (`tests/Integration/`) run in `tests/integration/` on
Foundry's test kernel (`tests/kernel/`), with `DATABASE_URL` on SQLite. The
MongoDB tests take the server from `MONGO_URL` and are skipped without it.
Each test takes the kernel lock, as PHPUnit runs one test at a time.
`FOUNDRY_TEST_TIMING=1` prints where the time goes. The tests that require
`FoundryExtension` or `USE_PHP_84_LAZY_OBJECTS=1` run with them, though
phpunit.xml.dist's defaults skip them. Ported: `ArrayFactoryTest`, `ObjectFactoryTest`,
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
`ORM/CascadePersistPermutationsTest`, `Mongo/`, `Attribute/WithStory/`,
`InMemory/`, `DataProvider/`, `WebTestCase/` and the classes of
`ResetDatabase/`, on their own kernel (`ResetDatabaseTestKernel`). The tests
that need a PHP process of their own run in a child process of the test
binary (`tests/kernel/own_process.rs`).
`#[UsingRelationships]` gives no data sets: phpunit.xml.dist does not
register the extension whose parser makes them, so each relationship test
runs once on the entities' mapping (`CascadePersistPermutationsTest`, which
requires PHPUnit 13.1 and that extension, on the one data set it gives
without DAMA's bundle). Pending:

- `ORM/AutoRefreshTest`: it needs `ReflectionClass::resetAsLazyGhost()`,
  which php2rust-doctrine-orm's `EntityObject` does not have;
- `ClassExtendingBaseTestCaseUsingFactoriesTest`,
  `ClassExtendingBaseTestCaseNotUsingFactoriesTest::using_foundry_should_trigger_deprecation`
  and `DoctrineInMemoryDecoratorTest::it_can_find_by_entity_proxified`,
  which require `LazyProxyTrait::createLazyProxy()`: proxies are not
  ported;
- `ForceFactoriesTraitUsage`'s
  `using_a_story_without_factories_trait_should_throw`: it requires the
  extension, in classes that are skipped with it;
- `ResetDatabaseTest` and
  `ResetDatabaseWithTraitsTest::can_create_object_in_another_schema`:
  PostgreSQL only;
- `EdgeCasesRelationshipTest::inversed_multiple_mandatory_relationship_to_same_entity`:
  upstream marks it incomplete;
- `FakerCustomServiceKernelTest`: its service is a subclass of
  `Faker\Generator` with a method of its own;
- `CascadePersistPermutationsTest::its_events_can_be_serialized`: PHPUnit's
  event objects;
- the maker tests: symfony/maker-bundle is not ported.

`n/a` in the ledger (197 rows), because symfony/var-exporter 8.2.2 has no
`LazyProxyTrait::createLazyProxy()` and PHPUnit skips them:
`GenericEntityProxyFactoryTest`, `GenericDocumentProxyFactoryTest`,
`ProxyEntityFactoryRelationshipTest`,
`ProxyGenericEntityRepositoryDecoratorTest`, `ProxyGeneratorTest`,
`DataProviderWithProxyPersistentEntityFactoryTest`,
`DataProviderWithProxyPersistentDocumentFactoryTest`, four tests of
`FactoryTest`, `ReuseEntityTest::it_can_reuse_a_proxy_object` and
`DataProviderWithInMemoryTest::it_can_create_in_memory_objects_in_data_provider_with_legacy_proxy`.

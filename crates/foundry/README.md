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
| `Factory` (`new()`, `createOne()`, `createMany()`, `createRange()`, `createSequence()`, `many()`, `range()`, `sequence()`, `distribute()`, `with()`, the create helpers called on an instance (deprecated), undefined static and instance methods), `ArrayFactory`, `ObjectFactory` (`instantiateWith()`, `beforeInstantiate()`, `afterInstantiate()`, `reuse()`), `FactoryCollection` (`applyStateMethod()` with upstream's messages), `LazyValue` (`lazy()`, `memoize()`, `force()`), the `factory()`, `object()`, `set()` and `get()` functions | `src/Factory.php`, `src/ArrayFactory.php`, `src/ObjectFactory.php`, `src/FactoryCollection.php`, `src/LazyValue.php`, `src/functions.php` | `tests/unit/` (`ArrayFactoryTest`, `FactoryCollectionTest`, `FactoryTest`, `LazyValueTest`, `ObjectFactoryTest`, `ReuseEntityTest`) |
| `Instantiator` (named constructors, callables, variadic parameters, `allowExtra()`, `alwaysForce()`, hydration disabled), `Hydrator` (`set()`, `force()`, `hydrateFromSnapshot()` with mangled private and protected names) | `src/Object/Instantiator.php`, `src/Object/Hydrator.php` | `InstantiatorTest`, `HydratorTest` |
| `FakerAdapter` seeds (managed, forced from the configuration or the environment, per test), `UnitTestConfig`, `StoryRegistry` without the bundle | `src/FakerAdapter.php`, `src/Test/UnitTestConfig.php`, `src/StoryRegistry.php` | `FakerAdapterTest`, `ServiceStoryTest` |
| `PersistentObjectFactory` without persistence (`findOrCreate()`, `randomOrCreate()`, `withoutDoctrineEvents()`), `DoctrineEventsScope`, `PersistenceManager::transactional()`, `AbstractORMPersistenceStrategy::transactional()` | `src/Persistence/PersistentObjectFactory.php`, `src/Persistence/DoctrineEventsScope.php`, `src/Persistence/PersistenceManager.php`, `src/ORM/AbstractORMPersistenceStrategy.php` | `PersistentObjectFactoryTest`, `WithoutDoctrineEventsUnitTest`, `DoctrineEventsScopeTest`, `PersistenceManagerTransactionalTest`, `OrmTransactionalTest` |
| The bundle's configuration defaults and `loadExtension()` services (faker, instantiator, reset modes) | `src/ZenstruckFoundryBundle.php` | `ZenstruckFoundryBundleTest` |
| `RepositoryDecorator` (`find()` by id or criteria, `findOrFail()`, `findAll()`, `findBy()` with factories in the criteria, `findOneBy()`, `first()`, `last()`, `count()`, `truncate()`, `random()`, `randomSet()`, `randomRange()`, iteration), `RepositoryAssertions` (zenstruck/assert's messages, recorded), `PersistentObjectFactory`'s repository helpers (`repository()`, `assert()`, `find()`, `findBy()`, `first()`, `last()`, `random()`, `randomSet()`, `randomRange()`, `count()`, `truncate()`, `all()`, `findOrCreate()`, `randomOrCreate()`, `randomRangeOrCreate()`), `PersistenceManager::flushAfter()`, `repositoryFor()` and `truncate()`, the ORM strategy's `truncate()`, the `save()`, `flush_after()`, `repository()`, `disable_persisting()` and `enable_persisting()` functions | `src/Persistence/RepositoryDecorator.php`, `src/Persistence/RepositoryAssertions.php`, `src/Persistence/PersistentObjectFactory.php`, `src/Persistence/PersistenceManager.php`, `src/ORM/AbstractORMPersistenceStrategy.php`, `src/Persistence/functions.php` | `tests/integration/orm/` (`GenericEntityFactoryTest`, `GenericEntityRepositoryDecoratorTest`, `PersistenceManagerTest`, `RefreshDirtyCheckTest`) |
| Foundry's test kernel (`TestKernel` on `FoundryTestKernel`): FrameworkBundle, DoctrineBundle with `DATABASE_URL` on a SQLite file in a temporary directory, the bundle, the fixture services and the `config/*.yaml` environments; `MONGO_URL` unset | `tests/Fixture/TestKernel.php`, `tests/Fixture/FoundryTestKernel.php`, `tests/Fixture/config/*.yaml` | `tests/kernel/` on `tests/data/kernel.json` (`scripts/record.sh kernel`: the classes PHP declared, the fixture entities' mapping, each environment's public services or compile error) |

## Known differences from PHP

| Area | PHP | This port | Why |
|---|---|---|---|
| Relationships | Inverse sides and collections wired when a factory makes related objects | The inverse side of a `ManyToOne` is wired (after instantiate, as upstream); the inverse side of a `OneToOne` or a `OneToMany`, and `skipInverseWiringFor()`, fail with a `LogicException` ("... is not ported") | symfony--ux-rs's tests use only `ManyToOne` |
| `Hydrator` | Symfony's `PropertyAccessor` | Its `writeCollection()` with the adder and remover of a singular (`EnglishInflector`), else the public setter (the ORM's registered method body) or the public property; no `__set()` or `__call()` | The entities are php2rust-doctrine-orm `EntityObject`s |
| `hasChanges()` | `computeChangeSet()` on a clone of the unit of work | The entity's fields and to-one associations compared with its original data | php2rust-doctrine-orm's unit of work cannot be cloned |
| Database resetters | SQLite, MySQL, PostgreSQL; migrations | SQLite with `SchemaTool` | The ux test kernel's database |
| Proxies, stories, in-memory repositories, makers, auto-refresh, data providers, the factory registry | Ported | Not ported (stories: `StoryRegistry` only); factories are made from their Rust definition, not taken from the container | No ported test uses them; the pinned install's symfony/var-exporter 8.2 has no `LazyProxyTrait` (recorded: `canUseLegacyProxy()` is false), so PHPUnit skips the proxy tests |
| Factory classes | A class hierarchy (`ArrayFactory`, `ObjectFactory`, `PersistentObjectFactory`) with user subclasses | One `Factory` type over a `FactoryDefinition` (the user class: `defaults()`, `initialize()`, its state methods as `FactoryMethod`s) and a `FactoryKind` | Rust has no inheritance; `applyStateMethod()` reflects on the declared methods |
| `FactoryCollection::range()` | `mt_rand()` | Its own Mersenne Twister, not seeded by Faker | The PHP engine's generator is per process |
| `transactional()` on the ORM | `Connection` mocked by PHPUnit | `TransactionalConnection` (implemented by php2rust-dbal's `Connection`), so `OrmTransactionalTest` runs `transactional_on()` with counting doubles | php2rust-dbal's `Connection` is a concrete type |
| `RepositoryDecorator::count()` | A `COUNT` query of the `EntityRepository` | The number of objects `findBy()` finds | The same number; php2rust-doctrine-orm's repository counts asynchronously |
| `random()`, `randomRange()`, `randomRangeOrCreate()` | `random_int()`, `shuffle()`, `mt_rand()` | `rand`'s thread generator | The objects picked are random in both |
| Criteria with embeddables | Expanded to `field.subField` | Passed as they are | Embeddables in criteria are not ported |
| Test kernel | `configureRoutes()` imports the fixture controllers; MakerBundle registered | No routes; no MakerBundle (not in the oracle's install either) | No ported test makes requests or runs makers |
| `doctrine.orm.*_listeners.attach_entity_listeners` | `addEntityListener()` method calls on `AttachEntityListenersListener` | The test kernel replaces DoctrineBundle-rs's service with one that has `addEntityListener()` | DoctrineBundle-rs's service has no such method |
| `hydrateFromSnapshot()` | One slot per declaring class for a private property shadowed by a parent's | One slot per name | php2rust-doctrine-orm's `EntityObject` keeps one value per property name |

Not ported: `config/makers.php` and `config/mongo.php` (a kernel with
symfony/maker-bundle or `DoctrineMongoDBBundle` gets an error), the Behat
extension, stories, proxies and in-memory repositories. The upstream PHPUnit
tests are listed in `parity/zenstruck/foundry.tsv`. The unit tests
(`tests/Unit/`) are ported in `tests/unit/`, on the fixture classes and
factories of `tests/fixture/`, except:

- the proxy tests (`ProxyGeneratorTest`, four of `FactoryTest`,
  `ReuseEntityTest::it_can_reuse_a_proxy_object`): proxies are not ported,
  and PHPUnit skips them on the pinned install;
- `ZenstruckFoundryBundleTest::cannot_enable_auto_refresh_with_lazy_objects_if_not_php84`:
  it requires PHP < 8.4;
- `AutoDatabaseResetterTest` and `DamaDatabaseResetterTest`: they need
  doctrine/migrations and dama/doctrine-test-bundle, which the install has
  not (PHPUnit skips them);
- `HydratorTest::can_hydrate_from_snapshot_with_inherited_properties`: see
  `hydrateFromSnapshot()` above.

The integration tests (`tests/Integration/`) run in `tests/integration/` on
Foundry's test kernel (`tests/kernel/`), with `DATABASE_URL` on SQLite and
`MONGO_URL` unset; each test takes the kernel lock, as PHPUnit runs one test
at a time. Ported: `ORM/GenericEntityFactoryTest` (all but one),
`ORM/GenericEntityRepositoryDecoratorTest`, `ORM/PersistenceManagerTest` and
`ORM/RefreshDirtyCheckTest`. Pending:

- every Mongo row (`Mongo/`, the document data providers): `MONGO_URL` is
  unset, so PHPUnit skips them;
- the proxy rows (`GenericEntityProxyFactoryTest`,
  `ProxyGenericEntityRepositoryDecoratorTest`, the proxy data providers,
  `GenericEntityFactoryTest::it_throws_when_proxy_is_used_with_symfony_8`):
  proxies and `PersistentProxyObjectFactory` are not ported;
- `ArrayFactoryTest`, `ObjectFactoryTest`, `ServiceStoryTest`,
  `FactoryWithHooksInInitializeTest`: they take factories and stories from
  the container (the factory registry is not ported);
- stories (`StoryTest`, `WithStory*`, `GlobalStory*`), `EventsTest`
  (Foundry's events are not dispatched), the Faker seed tests (per-test seed
  management in the kernel), the in-memory tests, `AutoRefreshTest`,
  `DeferredPersistTest`, `ReuseEntityTest`, `EmbeddableEntityFactoryTest`,
  `WithoutDoctrineEventsTest`, `EdgeCasesRelationshipTest`,
  `CascadePersistPermutationsTest`, `AccessorDirectionalityTest` (the inverse
  side of a `OneToMany`), `GenericFactoryUsingBeforeHooks*`, the
  `ResetDatabase` and `ForceFactoriesTraitUsage` tests, `LoadFixturesCommandTest`
  and the data provider tests: the Foundry features they test are not ported
  yet;
- the maker tests: symfony/maker-bundle is not ported.

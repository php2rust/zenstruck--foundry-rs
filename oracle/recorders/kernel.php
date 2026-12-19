<?php
// Foundry's test kernel (tests/Fixture/TestKernel.php) on the oracle's
// Composer install (scripts/record.sh kernel), booted as the integration
// tests boot it: in the test environment with debug, with the variables of
// upstream's .env (DATABASE_URL is SQLite) and MONGO_URL empty, as a
// .env.local disabling MongoDB would set it. The install has no
// symfony/maker-bundle: the kernel is TestKernel.php without MakerBundle.
//
// The checkout is mounted read-only, so the package's tests are copied to
// /tmp/foundry (the kernel's project directory, where it writes var/),
// with that TestKernel.php, and loaded from there.
//
// Records:
// - "versions": vendor/composer/installed.php's versions (package name to
//   normalized version, null for a package only provided or replaced);
// - "env": the environment variables the kernels read;
// - "platform": what FrameworkExtension asks of PHP: the loaded
//   extensions and the OPENSSL_CIPHER_* constants;
// - "environments": for each environment the tests boot ("test" and the
//   ones of tests/Fixture/config), the public services of the compiled
//   container with the class of each, or the class and message of what
//   the compilation throws;
// - "reset_database": the same for the kernel of the reset-database test
//   suite (tests/Fixture/ResetDatabase/ResetDatabaseTestKernel.php);
// - "mongo": the same for both kernels with MONGO_URL set (no server is
//   needed to compile them, nor to boot them and load the mapping);
// - "classes": every class PHP declared once the containers were
//   compiled and the fixture classes loaded (lib/declared_classes.php);
// - "orm_classes": the fixture classes (tests/Fixture/Entity, Model and
//   the plain objects, and the Doctrine listeners the entities name) in
//   the format of php2rust-doctrine-orm's model
//   recorder (lib/orm_classes.php);
// - "legacy_proxy": FoundryTestKernel::canUseLegacyProxy(), the condition
//   of the proxy tests.
//
// Paths are written from ROOT: the vendor directory is ROOT/vendor, the
// package ROOT/project.
//
// Output: crates/foundry/tests/data/kernel.json

namespace {
    ini_set('display_errors', 'stderr');
    error_reporting(E_ALL & ~E_DEPRECATED & ~E_USER_DEPRECATED);
    require '/oracle/vendor/autoload.php';
    require __DIR__.'/lib/declared_classes.php';
    require __DIR__.'/lib/orm_classes.php';

    use Composer\InstalledVersions;
    use Symfony\Component\DependencyInjection\Argument\ArgumentInterface;
    use Symfony\Component\DependencyInjection\ContainerBuilder;
    use Symfony\Component\DependencyInjection\Definition;
    use Symfony\Component\Filesystem\Filesystem;
    use Zenstruck\Foundry\Tests\Fixture\FoundryTestKernel;
    use Zenstruck\Foundry\Tests\Fixture\ResetDatabase\ResetDatabaseTestKernel;
    use Zenstruck\Foundry\Tests\Fixture\TestKernel;

    const PROJECT = '/tmp/foundry';

    $fs = new Filesystem();
    $fs->remove(PROJECT);
    $fs->mirror('/work/upstream/zenstruck/foundry/tests', PROJECT.'/tests');
    $fs->copy('/work/upstream/zenstruck/foundry/composer.json', PROJECT.'/composer.json');
    // TestKernel.php without MakerBundle (not installed).
    $kernel = file_get_contents(PROJECT.'/tests/Fixture/TestKernel.php');
    $kernel = str_replace(
        ["use Symfony\\Bundle\\MakerBundle\\MakerBundle;\n", "\n        yield new MakerBundle();\n"],
        ['', ''],
        $kernel,
        $count,
    );
    if (2 !== $count) {
        throw new \RuntimeException('TestKernel.php changed');
    }
    file_put_contents(PROJECT.'/tests/Fixture/TestKernel.php', $kernel);

    // composer.json's autoload-dev
    spl_autoload_register(static function (string $class): void {
        $prefix = 'Zenstruck\\Foundry\\Tests\\';
        if (str_starts_with($class, $prefix)) {
            $file = PROJECT.'/tests/'.str_replace('\\', '/', substr($class, strlen($prefix))).'.php';
            if (is_file($file)) {
                require $file;
            }
        }
    });

    $root = static fn (string $s): string => str_replace(
        [PROJECT, '/oracle/vendor'],
        ['ROOT/project', 'ROOT/vendor'],
        $s,
    );

    $versions = [];
    foreach (InstalledVersions::getAllRawData() as $data) {
        foreach ($data['versions'] as $name => $package) {
            $versions[$name] = $package['version'] ?? null;
        }
    }
    ksort($versions);

    // upstream's .env, MONGO_URL disabled.
    $env = [
        'DATABASE_URL' => 'sqlite:///%kernel.project_dir%/var/data.db',
        'MONGO_URL' => '',
        'USE_DAMA_DOCTRINE_TEST_BUNDLE' => '0',
        'USE_FOUNDRY_PHPUNIT_EXTENSION' => '0',
        'USE_PHP_84_LAZY_OBJECTS' => '0',
        'DATABASE_RESET_MODE' => 'schema',
        'FOUNDRY_FAKER_SEED' => '1234',
        'APP_ENV' => 'test',
    ];
    foreach ($env as $name => $value) {
        $_SERVER[$name] = $_ENV[$name] = $value;
        putenv("{$name}={$value}");
    }

    // The classes of the services, which the autoloader loads when a
    // test makes a service: declared here so that "classes" has them.
    $load = static function (mixed $value) use (&$load): void {
        if (is_array($value)) {
            array_walk($value, $load);
        } elseif ($value instanceof Definition) {
            $class = $value->getClass();
            if (is_string($class) && !str_contains($class, '%')) {
                try {
                    class_exists($class) || interface_exists($class);
                } catch (\Throwable) {
                }
            }
            $load($value->getArguments());
            $load($value->getMethodCalls());
            $load($value->getProperties());
            $load($value->getFactory());
        } elseif ($value instanceof ArgumentInterface) {
            $load($value->getValues());
        }
    };

    $environments = ['test'];
    foreach (glob(PROJECT.'/tests/Fixture/config/*.yaml') as $file) {
        $environments[] = basename($file, '.yaml');
    }

    $compile = \Closure::bind(static function (FoundryTestKernel $kernel): ContainerBuilder {
        $kernel->initializeBundles();
        $container = $kernel->buildContainer();
        $container->compile();

        return $container;
    }, null, FoundryTestKernel::class);
    $record = static function (FoundryTestKernel $kernel) use ($compile, $load, $root): array {
        try {
            $container = $compile($kernel);
        } catch (\Throwable $e) {
            return ['throws', $e::class, $root($e->getMessage())];
        }
        $load($container->getDefinitions());
        $services = [];
        foreach ($container->getDefinitions() as $id => $definition) {
            if ($definition->isPublic() && !$definition->isAbstract()) {
                $services[$id] = $definition->getClass();
            }
        }
        ksort($services);

        return ['services', $services];
    };
    $compiled = [];
    foreach ($environments as $environment) {
        $compiled[$environment] = $record(new TestKernel($environment, true));
    }
    $resetDatabase = $record(new ResetDatabaseTestKernel('test', true));

    // The kernel booted, as KernelTestCase boots it, with every mapping
    // loaded.
    $boot = static function (string $environment, array $registries): void {
        $kernel = new TestKernel($environment, true);
        $kernel->boot();
        foreach ($registries as $registry) {
            $kernel->getContainer()->get('test.service_container')->get($registry)->getManager()->getMetadataFactory()->getAllMetadata();
        }
        $kernel->shutdown();
        restore_exception_handler();
    };
    $boot('test', ['doctrine']);

    // The same with MongoDB.
    $_SERVER['MONGO_URL'] = $_ENV['MONGO_URL'] = 'mongodb://127.0.0.1:27017/';
    putenv('MONGO_URL=mongodb://127.0.0.1:27017/');
    $mongo = [
        'test' => $record(new TestKernel('test', true)),
        'enable_auto_refresh_with_lazy_objects' => $record(new TestKernel('enable_auto_refresh_with_lazy_objects', true)),
        'reset_database' => $record(new ResetDatabaseTestKernel('test', true)),
    ];
    $boot('enable_auto_refresh_with_lazy_objects', ['doctrine', 'doctrine_mongodb']);

    // The controllers, whose attribute routes the router loads at the first
    // request.
    foreach (glob(PROJECT.'/tests/Fixture/App/Controller/*.php') as $file) {
        class_exists('Zenstruck\\Foundry\\Tests\\Fixture\\App\\Controller\\'.basename($file, '.php'));
    }

    // The fixture classes the ORM maps and Foundry makes, and the id
    // generator their mapping names.
    $fixtures = [\Symfony\Bridge\Doctrine\IdGenerator\UlidGenerator::class];
    $files = new \RecursiveIteratorIterator(new \RecursiveDirectoryIterator(PROJECT.'/tests/Fixture/Entity', \FilesystemIterator::SKIP_DOTS));
    foreach ([...$files, ...glob(PROJECT.'/tests/Fixture/Model/*.php'), ...glob(PROJECT.'/tests/Fixture/*.php'), ...glob(PROJECT.'/tests/Fixture/DoctrineEvents/*Listener.php')] as $file) {
        $file = (string) $file;
        $class = 'Zenstruck\\Foundry\\Tests\\'.str_replace('/', '\\', substr($file, strlen(PROJECT.'/tests/'), -4));
        if (str_ends_with($class, 'Kernel')) {
            continue;
        }
        if (class_exists($class) || interface_exists($class) || enum_exists($class)) {
            $fixtures[] = $class;
        }
    }
    sort($fixtures);

    // One class per line: the classes are most of the file.
    $json = static fn (mixed $v, int $flags = 0): string => json_encode($v, $flags | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR);
    $lines = static fn (array $list): string => "[\n".implode(",\n", array_map($json, $list))."\n]";
    echo "{\n";
    foreach ([
        'versions' => $versions,
        'env' => $env,
        'platform' => [
            'extensions' => get_loaded_extensions(),
            'openssl_ciphers' => array_filter(
                get_defined_constants(),
                static fn (string $name): bool => str_starts_with($name, 'OPENSSL_CIPHER_'),
                \ARRAY_FILTER_USE_KEY,
            ),
        ],
        'legacy_proxy' => FoundryTestKernel::canUseLegacyProxy(),
        'environments' => $compiled,
        'reset_database' => $resetDatabase,
        'mongo' => $mongo,
    ] as $key => $value) {
        echo $json($key), ': ', $json($value, JSON_PRETTY_PRINT), ",\n";
    }
    echo '"classes": ', $lines(declared_classes($root)), ",\n";
    echo '"orm_classes": ', $lines(array_map(
        static fn (array $class): array => $class + ['file' => $root((new ReflectionClass($class['name']))->getFileName())],
        describe_ordered($fixtures),
    )), "\n}\n";
}

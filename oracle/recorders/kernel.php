<?php
// Foundry's test kernel (tests/Fixture/TestKernel.php) on the oracle's
// Composer install (scripts/record.sh kernel), booted as the integration
// tests boot it: in the test environment with debug, with the variables of
// upstream's .env (DATABASE_URL is SQLite) and MONGO_URL empty, as a
// .env.local disabling MongoDB would set it; then with MongoDB alone, with
// both and with neither. No server is asked: the kernels are only
// compiled, and the mapping is read from the attributes.
//
// The kernel's project directory is a copy of the package's tests
// (lib/project.php).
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
// - "persistences": the same for the kernel in the test environment, with
//   MongoDB alone ("mongo"), with the ORM too ("orm_mongo") and with
//   neither ("none"), and "reset_database_orm_mongo" for the kernel of the
//   reset-database test suite with both;
// - "classes": every class PHP declared once the containers were
//   compiled and the fixture classes loaded (lib/declared_classes.php);
// - "orm_classes": the fixture classes (tests/Fixture/Entity, Maker/Entity, Model and
//   the plain objects, and the Doctrine listeners the entities name) in
//   the format of php2rust-doctrine-orm's model
//   recorder (lib/orm_classes.php);
// - "document_classes": the classes MongoDB ODM maps (tests/Fixture/Document
//   and Model) and their enums in the same format, with the arguments of
//   their ODM attributes;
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
    require __DIR__.'/lib/project.php';
    require __DIR__.'/lib/declared_classes.php';
    require __DIR__.'/lib/orm_classes.php';

    use Composer\InstalledVersions;
    use Symfony\Component\DependencyInjection\Argument\ArgumentInterface;
    use Symfony\Component\DependencyInjection\ContainerBuilder;
    use Symfony\Component\DependencyInjection\Definition;
    use Zenstruck\Foundry\Tests\Fixture\FoundryTestKernel;
    use Zenstruck\Foundry\Tests\Fixture\ResetDatabase\ResetDatabaseTestKernel;
    use Zenstruck\Foundry\Tests\Fixture\TestKernel;

    $versions = [];
    foreach (InstalledVersions::getAllRawData() as $data) {
        foreach ($data['versions'] as $name => $package) {
            $versions[$name] = $package['version'] ?? null;
        }
    }
    ksort($versions);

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

    $persistences = [];
    foreach (['none' => [false, false], 'orm_mongo' => [true, true], 'mongo' => [false, true]] as $name => [$orm, $mongo]) {
        $persistence($orm, $mongo);
        $persistences[$name] = $record(new TestKernel('test', true));
        if ('orm_mongo' === $name) {
            $persistences['reset_database_orm_mongo'] = $record(new ResetDatabaseTestKernel('test', true));
        }
    }

    // The kernel booted with MongoDB, with every mapping loaded.
    $kernel = new TestKernel('test', true);
    $kernel->boot();
    $documents = [];
    foreach ($kernel->getContainer()->get('test.service_container')->get('doctrine_mongodb')->getManager()->getMetadataFactory()->getAllMetadata() as $metadata) {
        $documents[] = $metadata->getName();
    }
    $kernel->shutdown();
    restore_exception_handler();
    $persistence(true, false);
    $fs->remove(PROJECT.'/var');

    // The kernel booted, as KernelTestCase boots it, with every mapping
    // loaded.
    $kernel = new TestKernel('test', true);
    $kernel->boot();
    $kernel->getContainer()->get('test.service_container')->get('doctrine')->getManager()->getMetadataFactory()->getAllMetadata();
    $kernel->shutdown();
    restore_exception_handler();

    // The fixture classes the ORM maps and Foundry makes, and the id
    // generators their mapping names.
    $fixtures = [
        \Symfony\Bridge\Doctrine\IdGenerator\UlidGenerator::class,
        \Symfony\Bridge\Doctrine\IdGenerator\UuidGenerator::class,
        ...fixture_classes(),
    ];
    sort($fixtures);

    // The documents, and the parents, the embedded documents and the enums
    // of their properties.
    for ($i = 0; $i < count($documents); ++$i) {
        $class = new \ReflectionClass($documents[$i]);
        $names = $class->getParentClass() ? [$class->getParentClass()->name] : [];
        foreach ($class->getProperties() as $property) {
            $type = $property->getType();
            $names[] = $type instanceof \ReflectionNamedType && !$type->isBuiltin() ? $type->getName() : null;
            foreach ($property->getAttributes() as $attribute) {
                $names[] = $attribute->getArguments()['enumType'] ?? null;
            }
        }
        foreach (array_filter($names) as $name) {
            if (str_starts_with($name, 'Zenstruck\\') && !in_array($name, $documents, true)) {
                $documents[] = $name;
            }
        }
    }
    sort($documents);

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
        'persistences' => $persistences,
    ] as $key => $value) {
        echo $json($key), ': ', $json($value, JSON_PRETTY_PRINT), ",\n";
    }
    echo '"classes": ', $lines(declared_classes($root)), ",\n";
    echo '"orm_classes": ', $lines(array_map(
        static fn (array $class): array => $class + ['file' => $root((new ReflectionClass($class['name']))->getFileName())],
        describe_ordered($fixtures),
    )), ",\n";
    echo '"document_classes": ', $lines(array_map(
        static fn (array $class): array => $class + ['file' => $root((new ReflectionClass($class['name']))->getFileName())],
        describe_ordered($documents, odm_attributes(...)),
    )), "\n}\n";
}

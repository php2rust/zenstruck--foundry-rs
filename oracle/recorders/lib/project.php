<?php
// The project directory of Foundry's test kernel (kernel.php, makers.php):
// the package's tests, copied to /tmp/foundry because the checkout is
// mounted read-only, their autoloader, upstream's .env and the fixture
// classes.

use Symfony\Component\Filesystem\Filesystem;

const PROJECT = '/tmp/foundry';

$fs = new Filesystem();
$fs->remove(PROJECT);
$fs->mirror('/work/upstream/zenstruck/foundry/tests', PROJECT.'/tests');
$fs->copy('/work/upstream/zenstruck/foundry/composer.json', PROJECT.'/composer.json');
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

// The variables of the persistence layers, as a .env.local sets them.
$persistence = static function (bool $orm, bool $mongo) use ($env): void {
    foreach (['DATABASE_URL' => $orm ? $env['DATABASE_URL'] : '', 'MONGO_URL' => $mongo ? 'mongodb://127.0.0.1:27017/dbName?compressors=disabled&gssapiServiceName=mongodb' : ''] as $name => $value) {
        $_SERVER[$name] = $_ENV[$name] = $value;
        putenv("{$name}={$value}");
    }
};

// The classes of tests/Fixture that the ORM maps and Foundry makes: a function,
// because its use loads them.
function fixture_classes(): array
{
    $fixtures = [];
    $files = new \RecursiveIteratorIterator(new \RecursiveDirectoryIterator(PROJECT.'/tests/Fixture/Entity', \FilesystemIterator::SKIP_DOTS));
    foreach ([...$files, ...glob(PROJECT.'/tests/Fixture/Model/*.php'), ...glob(PROJECT.'/tests/Fixture/*.php'), ...glob(PROJECT.'/tests/Fixture/Maker/Entity/*.php'), ...glob(PROJECT.'/tests/Fixture/DoctrineEvents/*Listener.php')] as $file) {
        $file = (string) $file;
        $class = 'Zenstruck\\Foundry\\Tests\\'.str_replace('/', '\\', substr($file, strlen(PROJECT.'/tests/'), -4));
        if (str_ends_with($class, 'Kernel')) {
            continue;
        }
        if (class_exists($class) || interface_exists($class) || enum_exists($class)) {
            $fixtures[] = $class;
        }
    }

    return $fixtures;
}

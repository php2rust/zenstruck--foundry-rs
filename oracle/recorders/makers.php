<?php
// The make:factory command of Foundry's test kernel
// (tests/Fixture/TestKernel.php, in the environment "maker_no_hints") with
// each fixture class, not only with those of upstream's tests.
//
// Records:
// - "classes": the fixture classes and the classes they name
//   (lib/reflected_classes.php);
// - "runs": for each combination of options, the kernel with the ORM and
//   MongoDB booted once, and the command run without interaction for one
//   class after the other: the class, the display (or the class and message
//   of what the command throws) and the files the command wrote. A factory
//   that a run made is known to the next ones;
// - "autocomplete": what NoPersistenceObjectsAutoCompleter gives for the
//   entities and the models of the fixtures;
// - "formatters": which formatters of FakerFormatterGuesserTest Faker has;
// - "all": for the ORM, MongoDB and both, the files of the choice "All",
//   path to SHA-1 of the content.
//
// Paths are written from ROOT, as in kernel.php.
//
// Output: crates/foundry/tests/data/makers.json

ini_set('display_errors', 'stderr');
error_reporting(E_ALL & ~E_DEPRECATED & ~E_USER_DEPRECATED);
$loader = require '/oracle/vendor/autoload.php';
require __DIR__.'/lib/project.php';
require __DIR__.'/lib/reflected_classes.php';

use Symfony\Bundle\FrameworkBundle\Console\Application;
use Symfony\Component\Console\Tester\CommandTester;
use Zenstruck\Foundry\Maker\Factory\NoPersistenceObjectsAutoCompleter;
use Zenstruck\Foundry\Tests\Fixture\TestKernel;
use Zenstruck\Foundry\Tests\Unit\Maker\Factory\FakerFormatterGuesserTest;

const TMP = PROJECT.'/tests/Fixture/Maker/tmp';

// composer.json's autoload-dev, for the generated classes
// PHPUnit is not installed; the data provider needs only the class
class_exists(PHPUnit\Framework\TestCase::class) || eval('namespace PHPUnit\\Framework; abstract class TestCase {}');
$loader->addPsr4('App\\', TMP.'/src');
$loader->addPsr4('App\\Tests\\', TMP.'/tests');
putenv('COLUMNS=120');

$command = static function (): CommandTester {
    $kernel = new TestKernel('maker_no_hints', true);
    $application = new Application($kernel);
    $tester = new CommandTester($application->find('make:factory'));
    restore_exception_handler();

    return $tester;
};
$written = static function (): array {
    $files = [];
    if (is_dir(TMP)) {
        foreach (new RecursiveIteratorIterator(new RecursiveDirectoryIterator(TMP, FilesystemIterator::SKIP_DOTS)) as $file) {
            $files[substr((string) $file, strlen(TMP) + 1)] = file_get_contents((string) $file);
        }
    }
    ksort($files);

    return $files;
};
$persistence(true, true);
$fixtures = array_values(array_filter(
    fixture_classes(),
    static fn (string $class): bool => class_exists($class) && !str_ends_with($class, 'Factory'),
));
$documents = [];
foreach (glob(PROJECT.'/tests/Fixture/Document/*.php') as $file) {
    $documents[] = 'Zenstruck\\Foundry\\Tests\\Fixture\\Document\\'.basename($file, '.php');
}
$fixtures = array_unique([...$fixtures, ...$documents]);
sort($fixtures);

// The classes of packages that make:factory --no-persistence makes a factory of.
const REFLECTED_PACKAGE_CLASSES = [Symfony\Component\Uid\Ulid::class, Symfony\Component\Uid\Uuid::class];

$persistences = ['orm' => [true, false], 'mongo' => [false, true], 'orm_mongo' => [true, true]];

// The generated classes stay declared in a process, so each kernel runs in
// one of its own: this file, with the options or the persistence layers.
[$file, $kind, $argument] = $argv + [1 => null, 2 => null];
if ('run' === $kind) {
    $options = json_decode($argument);
    $tester = $command();
    $results = [];
    $known = [];
    foreach ($fixtures as $class) {
        try {
            $tester->execute(['class' => $class] + array_fill_keys($options, true), ['interactive' => false]);
            $result = ['display', $root($tester->getDisplay(true))];
        } catch (Throwable $e) {
            $result = ['throws', $e::class, $root($e->getMessage())];
        }
        $files = array_diff_key($written(), $known);
        $known += $files;
        $results[] = [$class, $result, (object) $files];
    }
    fwrite(STDOUT, serialize($results));
    exit(0);
}
if ('all' === $kind) {
    $persistence(...$persistences[$argument]);
    $command()->execute(['class' => 'All'], ['interactive' => false]);
    fwrite(STDOUT, serialize(array_map(sha1(...), $written())));
    exit(0);
}
$process = static function (string ...$arguments) use ($file): mixed {
    $process = proc_open([PHP_BINARY, '-d', 'display_errors=stderr', $file, ...$arguments], [1 => ['pipe', 'w']], $pipes);
    $output = stream_get_contents($pipes[1]);
    if (0 !== $status = proc_close($process)) {
        throw new RuntimeException(sprintf('"%s" failed: %d', implode(' ', $arguments), $status));
    }

    return unserialize($output);
};

$runs = [];
foreach ([[], ['--all-fields'], ['--no-persistence'], ['--all-fields', '--no-persistence']] as $options) {
    $runs[] = [$options, $process('run', json_encode($options))];
}
$all = [];
foreach (array_keys($persistences) as $name) {
    $all[$name] = $process('all', $name);
}

// A project directory with this composer.json.
$prefix = 'Zenstruck\\Foundry\\Tests\\Fixture\\';
$composer = json_encode(['autoload' => [
    'psr-4' => ["{$prefix}Entity\\" => 'tests/Fixture/Entity/', "{$prefix}Model\\" => 'tests/Fixture/Model'],
    'files' => ['tests/Fixture/Entity/Category.php'],
]], JSON_THROW_ON_ERROR);
file_put_contents(PROJECT.'/composer.json', $composer);
$autocomplete = (new NoPersistenceObjectsAutoCompleter(PROJECT))->getAutocompleteValues();

$formatters = [];
foreach (FakerFormatterGuesserTest::guessableProperties() as [$formatter]) {
    $formatters[$formatter] = null !== Faker\Factory::create()->format($formatter);
}

$json = static fn (mixed $v): string => json_encode($v, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR);
echo "{\n\"classes\": [\n", implode(",\n", array_map($json, reflected_classes([...$fixtures, ...REFLECTED_PACKAGE_CLASSES], $root))), "\n],\n\"runs\": [\n";
echo implode(",\n", array_map(
    static fn (array $run): string => '['.$json($run[0]).", [\n".implode(",\n", array_map($json, $run[1]))."\n]]",
    $runs,
));
echo "\n],\n\"autocomplete\": ", $json([$composer, $autocomplete]);
echo ",\n\"formatters\": ", $json($formatters);
echo ",\n\"all\": ", $json($all), "\n}\n";

<?php
// ZenstruckFoundryBundle's extension on the oracle's Composer install
// (scripts/record.sh extension).
//
// Each case builds a container with the kernel parameters the extension
// reads, and records it, or the exception:
// - "load": the bundle's extension (AbstractBundle's BundleExtension)
//   load() with the configs only;
// - "compile": the bundle's build(), load(), then compile() with the
//   optimization passes reduced to ResolveChildDefinitionsPass and no
//   removing passes.
// "kernel.bundles" holds DoctrineBundle unless the case says otherwise.
//
// Records:
// - "versions": the installed versions the tree asks Composer about;
// - "cases": [name, mode, bundles, configs (lib/typed.php), outcome]; the
//   outcome is the container (definitions, aliases and parameters, as
//   lib/dump.php writes them) or ["throws", class, message];
// - "classes": what PHP's reflection says of the classes the port names
//   (every quoted class name in crates/foundry/src) and their ancestors,
//   in the form of symfony_dependency_injection::recorded_classes.
//
// Output: crates/foundry/tests/data/extension.json

ini_set('display_errors', 'stderr');
error_reporting(E_ALL & ~E_DEPRECATED & ~E_USER_DEPRECATED);
require '/oracle/vendor/autoload.php';
require __DIR__.'/lib/typed.php';
require __DIR__.'/lib/dump.php';

use Composer\InstalledVersions;
use Symfony\Component\DependencyInjection\Compiler\ResolveChildDefinitionsPass;
use Symfony\Component\DependencyInjection\ContainerBuilder;
use Symfony\Component\DependencyInjection\ParameterBag\ParameterBag;
use Zenstruck\Foundry\ZenstruckFoundryBundle;

$doctrine = ['DoctrineBundle' => 'Doctrine\Bundle\DoctrineBundle\DoctrineBundle'];

// [mode, bundles, configs]
$cases = [
    'ux kernel' => ['load', $doctrine, [[]]],
    'ux kernel compiled' => ['compile', $doctrine, [[]]],
    'no configs' => ['load', $doctrine, []],
    'without doctrine' => ['load', [], [[]]],
    'without doctrine compiled' => ['compile', [], [[]]],
    'options' => ['load', $doctrine, [[
        'faker' => ['locale' => 'fr_FR', 'seed' => 1234, 'manage_seed' => false],
        'instantiator' => ['use_constructor' => false, 'allow_extra_attributes' => true, 'always_force_properties' => true],
        'global_state' => ['App\Story\GlobalStory', 'Zenstruck\Foundry\Story'],
        'persistence' => ['flush_once' => true],
        'enable_auto_refresh_with_lazy_objects' => true,
        'orm' => ['reset' => ['connections' => ['default', 'other'], 'entity_managers' => ['em'], 'mode' => 'migrate', 'migrations' => ['configurations' => ['Cargo.toml']]]],
    ]]],
    'options compiled' => ['compile', $doctrine, [[
        'enable_auto_refresh_with_lazy_objects' => true,
        'orm' => ['reset' => ['mode' => 'schema']],
    ]]],
    'mode auto' => ['load', $doctrine, [['orm' => ['reset' => ['mode' => 'auto']]]]],
    'mode auto with configurations' => ['load', $doctrine, [['orm' => ['reset' => ['mode' => 'auto', 'migrations' => ['configurations' => ['Cargo.toml']]]]]]],
    'missing migrations file' => ['load', $doctrine, [['orm' => ['reset' => ['mode' => 'migrate', 'migrations' => ['configurations' => ['/nope.php']]]]]]],
    'invalid mode' => ['load', $doctrine, [['orm' => ['reset' => ['mode' => 'nope']]]]],
    'services' => ['load', $doctrine, [['faker' => ['service' => 'my_faker'], 'instantiator' => ['service' => 'my_instantiator']]]],
];

$dumpContainer = static function (ContainerBuilder $c) use ($value, $definition): array {
    $definitions = [];
    foreach ($c->getDefinitions() as $id => $d) {
        if ('service_container' === $id) {
            continue;
        }
        $definitions[] = ['id' => $id] + $definition($d, $id);
    }
    $aliases = [];
    foreach ($c->getAliases() as $id => $a) {
        if ('Psr\Container\ContainerInterface' === $id || 'Symfony\Component\DependencyInjection\ContainerInterface' === $id) {
            continue;
        }
        $aliases[] = [$id, (string) $a, $a->isPublic(), $a->isDeprecated() ? array_values($a->getDeprecation($id)) : null];
    }
    $parameters = [];
    foreach ($c->getParameterBag()->all() as $name => $v) {
        $parameters[] = [$name, $value($v)];
    }

    return ['definitions' => $definitions, 'aliases' => $aliases, 'parameters' => $parameters];
};


$container = static function (array $bundles): ContainerBuilder {
    return new ContainerBuilder(new ParameterBag([
        'kernel.debug' => false,
        'kernel.bundles' => $bundles,
        'kernel.bundles_metadata' => [],
        'kernel.cache_dir' => '/tmp/cache',
        'kernel.build_dir' => '/tmp/build',
        'kernel.environment' => 'test',
        'kernel.project_dir' => '/work',
    ]));
};

$out = [];
foreach ($cases as $name => [$mode, $bundles, $configs]) {
    try {
        $c = $container($bundles);
        $bundle = new ZenstruckFoundryBundle();
        if ('compile' === $mode) {
            $bundle->build($c);
        }
        $bundle->getContainerExtension()->load($configs, $c);
        if ('compile' === $mode) {
            $c->getCompilerPassConfig()->setOptimizationPasses([new ResolveChildDefinitionsPass()]);
            $c->getCompilerPassConfig()->setRemovingPasses([]);
            $c->compile();
        }
        $outcome = $dumpContainer($c);
    } catch (\Throwable $e) {
        $outcome = ['throws', $e::class, $e->getMessage()];
    }
    $out[] = [$name, $mode, typed_value($bundles), typed_value($configs), $outcome];
}

// The classes the port names, and their ancestors.
$names = ['stdClass'];
$sources = new \RecursiveIteratorIterator(new \RecursiveDirectoryIterator('/work/crates/foundry/src', \FilesystemIterator::SKIP_DOTS));
foreach ($sources as $file) {
    if ('rs' !== $file->getExtension()) {
        continue;
    }
    preg_match_all('/"([A-Z][A-Za-z0-9]*(?:\\\\\\\\[A-Za-z0-9_]+)+)"/', file_get_contents($file->getPathname()), $m);
    foreach ($m[1] as $quoted) {
        $names[] = str_replace('\\\\', '\\', $quoted);
    }
}
$names = array_values(array_unique($names));
sort($names);

function attributes_of(array $attributes): array
{
    $list = [];
    foreach ($attributes as $attribute) {
        try {
            $arguments = typed_value($attribute->getArguments());
        } catch (\Throwable $e) {
            $arguments = ['unsupported', $e->getMessage()];
        }
        $list[] = [$attribute->getName(), $arguments];
    }

    return $list;
}

function type_of(?\ReflectionType $type): ?string
{
    return null === $type ? null : (string) $type;
}

function visibility(\ReflectionMethod|\ReflectionProperty $member): string
{
    return $member->isPublic() ? 'public' : ($member->isProtected() ? 'protected' : 'private');
}

$root = static fn (string $s): string => str_replace(['/oracle/vendor'], ['ROOT/vendor'], $s);
$seen = [];
$classes = [];
// A class whose ancestors are not installed cannot load: it is left out.
$exists = static function (string $n): bool {
    try {
        return class_exists($n) || interface_exists($n) || trait_exists($n);
    } catch (\Throwable) {
        return false;
    }
};
$queue = array_values(array_filter($names, $exists));
while ($queue) {
    $name = array_shift($queue);
    if (isset($seen[strtolower($name)])) {
        continue;
    }
    $seen[strtolower($name)] = true;
    $r = new \ReflectionClass($name);
    $kind = $r->isEnum() ? 'enum' : ($r->isInterface() ? 'interface' : ($r->isTrait() ? 'trait' : 'class'));
    $parent = $r->getParentClass() ?: null;
    $interfaces = $r->isInterface() ? $r->getInterfaceNames() : array_values(array_diff($r->getInterfaceNames(), $parent?->getInterfaceNames() ?? []));
    foreach ([...$interfaces, ...$r->getTraitNames(), ...($parent ? [$parent->name] : [])] as $ancestor) {
        $queue[] = $ancestor;
    }
    if ($r->isInternal()) {
        $classes[] = ['name' => $r->name, 'kind' => $kind, 'internal' => true, 'parent' => $parent?->name, 'interfaces' => $interfaces];
        continue;
    }
    $methods = [];
    foreach ($r->getMethods() as $method) {
        if ($method->class !== $r->name) {
            continue;
        }
        $parameters = [];
        foreach ($method->getParameters() as $p) {
            $default = null;
            if ($p->isDefaultValueAvailable()) {
                try {
                    $default = typed_value($p->getDefaultValue());
                } catch (\Throwable $e) {
                    $default = ['unsupported', $e->getMessage()];
                }
            }
            $parameters[] = [
                'name' => $p->name,
                'type' => type_of($p->getType()),
                'default' => $default,
                'optional' => $p->isOptional(),
                'variadic' => $p->isVariadic(),
                'reference' => $p->isPassedByReference(),
                'attributes' => attributes_of($p->getAttributes()),
            ];
        }
        $methods[] = [
            'name' => $method->name,
            'returns' => null,
            'visibility' => visibility($method),
            'static' => $method->isStatic(),
            'abstract' => $method->isAbstract(),
            'parameters' => $parameters,
            'return' => type_of($method->getReturnType()),
            'doc' => null,
            'attributes' => attributes_of($method->getAttributes()),
        ];
    }
    $properties = [];
    foreach ($r->getProperties() as $property) {
        if ($property->class !== $r->name) {
            continue;
        }
        $properties[] = [
            'name' => $property->name,
            'visibility' => visibility($property),
            'static' => $property->isStatic(),
            'readonly' => $property->isReadOnly(),
            'type' => type_of($property->getType()),
            'attributes' => attributes_of($property->getAttributes()),
            'default' => null,
        ];
    }
    $classes[] = [
        'name' => $r->name,
        'kind' => $kind,
        'internal' => false,
        'file' => $root($r->getFileName()),
        'abstract' => $r->isAbstract() && !$r->isInterface() && !$r->isTrait(),
        'final' => $r->isFinal(),
        'parent' => $parent?->name,
        'interfaces' => $interfaces,
        'traits' => $r->getTraitNames(),
        'doc' => null,
        'attributes' => attributes_of($r->getAttributes()),
        'methods' => $methods,
        'properties' => $properties,
        'constants' => [],
    ];
}
usort($classes, static fn ($a, $b) => strcmp($a['name'], $b['name']));

echo json_encode([
    'versions' => array_map(static fn ($p) => InstalledVersions::getVersion($p), array_combine($v = ['zenstruck/foundry', 'doctrine/doctrine-bundle', 'doctrine/orm'], $v)),
    'cases' => $out,
    'classes' => $classes,
], \JSON_UNESCAPED_SLASHES | \JSON_UNESCAPED_UNICODE | \JSON_THROW_ON_ERROR), "\n";

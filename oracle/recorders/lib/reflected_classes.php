<?php
// What ReflectionClass says of classes, as Rust's
// symfony_type_info::class_table holds it (tests/kernel/reflected_classes.rs
// declares it there): kind, file, parents, interfaces, all properties and
// methods in PHP's order (the inherited ones too, with the class that
// declares each), and the parents' private properties, which
// getProperties() leaves out. The classes and enums that their types name
// are listed too, without members.

function reflected_visibility(ReflectionMethod|ReflectionProperty $member): string
{
    return $member->isPublic() ? 'public' : ($member->isProtected() ? 'protected' : 'private');
}

function reflected_property(ReflectionProperty $property): array
{
    return [
        'name' => $property->name,
        'class' => $property->class,
        'visibility' => reflected_visibility($property),
        'set_visibility' => $property->isPrivateSet() ? 'private' : ($property->isProtectedSet() ? 'protected' : null),
        'static' => $property->isStatic(),
        'readonly' => $property->isReadOnly(),
        'virtual' => $property->isVirtual(),
        'type' => null === $property->getType() ? null : (string) $property->getType(),
        'has_default' => $property->hasDefaultValue() && !($property->isPromoted() || null === $property->getType()),
        'promoted' => $property->isPromoted(),
    ];
}

function reflected_method(ReflectionMethod $method): array
{
    return [
        'name' => $method->name,
        'class' => $method->class,
        'visibility' => reflected_visibility($method),
        'static' => $method->isStatic(),
        'abstract' => $method->isAbstract(),
        'return' => null === $method->getReturnType() ? null : (string) $method->getReturnType(),
        'parameters' => array_map(static fn (ReflectionParameter $parameter): array => [
            'name' => $parameter->name,
            'type' => null === $parameter->getType() ? null : (string) $parameter->getType(),
            'optional' => $parameter->isOptional(),
            'has_default' => $parameter->isDefaultValueAvailable(),
            'variadic' => $parameter->isVariadic(),
        ], $method->getParameters()),
    ];
}

/** The classes, interfaces and enums a type names. */
function reflected_type_names(?ReflectionType $type): array
{
    if ($type instanceof ReflectionNamedType) {
        return $type->isBuiltin() || in_array($type->getName(), ['self', 'static', 'parent'], true) ? [] : [$type->getName()];
    }

    return null === $type ? [] : array_merge(...array_map(reflected_type_names(...), $type->getTypes()));
}

/** @return list<array> the classes $names, and the classes they name */
function reflected_classes(array $names, callable $root): array
{
    $described = [];
    $others = [];
    foreach ($names as $name) {
        $class = new ReflectionClass($name);
        $entry = reflected_class($class, $root);
        $parentPrivate = [];
        for ($parent = $class->getParentClass(); $parent; $parent = $parent->getParentClass()) {
            foreach ($parent->getProperties(ReflectionProperty::IS_PRIVATE) as $property) {
                if ($property->class === $parent->name) {
                    $parentPrivate[] = reflected_property($property);
                }
            }
        }
        $described[$name] = $entry + [
            'properties' => array_map(reflected_property(...), $class->getProperties()),
            'parent_private_properties' => $parentPrivate,
            'methods' => array_map(reflected_method(...), $class->getMethods()),
        ];
        $types = [];
        foreach ($class->getProperties() as $property) {
            $types[] = $property->getType();
        }
        foreach ($class->getMethods() as $method) {
            $types[] = $method->getReturnType();
            foreach ($method->getParameters() as $parameter) {
                $types[] = $parameter->getType();
            }
        }
        array_push($others, ...$entry['parents'], ...$entry['interfaces'], ...array_merge(...array_map(reflected_type_names(...), $types)));
    }
    foreach (array_unique($others) as $name) {
        if (!isset($described[$name]) && (class_exists($name) || interface_exists($name))) {
            $described[$name] = reflected_class(new ReflectionClass($name), $root);
        }
    }
    ksort($described);

    return array_values($described);
}

function reflected_class(ReflectionClass $class, callable $root): array
{
    $parents = [];
    for ($parent = $class->getParentClass(); $parent; $parent = $parent->getParentClass()) {
        $parents[] = $parent->name;
    }

    return [
        'name' => $class->name,
        'kind' => $class->isEnum() ? 'enum' : ($class->isInterface() ? 'interface' : ($class->isTrait() ? 'trait' : 'class')),
        'backing' => $class->isEnum() && (new ReflectionEnum($class->name))->isBacked() ? (string) (new ReflectionEnum($class->name))->getBackingType() : null,
        'abstract' => $class->isAbstract() && !$class->isInterface(),
        'internal' => $class->isInternal(),
        'file' => $class->isInternal() ? null : $root($class->getFileName()),
        'parents' => $parents,
        'interfaces' => $class->getInterfaceNames(),
    ];
}

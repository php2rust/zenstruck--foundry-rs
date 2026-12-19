<?php

// Records PHP's mt_rand() sequences and Faker's names, words, cities, sentences
// and UUIDs for seeds, for crates/faker/tests/data/faker.json.

require '/oracle/vendor/autoload.php';

$seeds = [0, 1, 42, 12345, 999999, 2147483647, -1, 4294967296];

$mtRand = [];
foreach ($seeds as $seed) {
    mt_srand($seed);
    $values = [];
    for ($i = 0; $i < 5; ++$i) {
        $values[] = mt_rand();
    }
    foreach ([[0, 9], [1, 100], [0, 1], [-50, 50], [1, \PHP_INT_MAX], [0, 4294967295], [5, 5], [0, 1023]] as [$min, $max]) {
        $values[] = ['min' => $min, 'max' => $max, 'value' => mt_rand($min, $max)];
    }
    $mtRand[] = ['seed' => $seed, 'values' => $values];
}

$names = [];
foreach ($seeds as $seed) {
    $faker = Faker\Factory::create();
    $faker->seed($seed);
    $values = [];
    for ($i = 0; $i < 20; ++$i) {
        $values[] = $faker->name();
    }
    $values[] = $faker->name('male');
    $values[] = $faker->name('female');
    $values[] = $faker->firstName();
    $values[] = $faker->lastName();
    $values[] = $faker->title();
    $values[] = $faker->parse('{{ firstNameMale }} and {{lastName}} {{not valid}}');
    $names[] = ['seed' => $seed, 'values' => $values];
}

$words = [];
foreach ($seeds as $seed) {
    $faker = Faker\Factory::create();
    $faker->seed($seed);
    $values = [];
    for ($i = 0; $i < 10; ++$i) {
        $values[] = $faker->word();
    }
    for ($i = 0; $i < 10; ++$i) {
        $values[] = $faker->city();
    }
    $values[] = $faker->cityPrefix();
    $values[] = $faker->citySuffix();
    $values[] = $faker->randomElement(['a', 'b', 'c']);
    for ($i = 0; $i < 10; ++$i) {
        $values[] = $faker->sentence();
    }
    $values[] = $faker->sentence(3, false);
    $values[] = $faker->sentence(0);
    for ($i = 0; $i < 5; ++$i) {
        $values[] = $faker->uuid();
    }
    $words[] = ['seed' => $seed, 'values' => $values];
}

echo json_encode(['mt_rand' => $mtRand, 'names' => $names, 'words' => $words], \JSON_PRETTY_PRINT | \JSON_UNESCAPED_SLASHES | \JSON_UNESCAPED_UNICODE)."\n";

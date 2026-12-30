<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# Faker

A port of `fakerphp/faker` v1.24.1 (`e0ee18eb`),
only the parts Foundry's factories in the ported tests use. MIT;
Faker source copyright François Zaninotto. Unofficial, not affiliated with
or endorsed by the Faker project.

The recorded vectors come from PHP 8.4.27 (`scripts/record.sh faker`,
`oracle/recorders/faker.php`, `tests/data/`).

| Contract | Source | Evidence |
|---|---|---|
| `Factory::create()` (the `en_US` locale) and `Generator`: `seed()`, `numberBetween()`, `format()` and `parse()` of `{{format}}` tokens, `__call` by format name, upstream's `InvalidArgumentException` for an unknown format | `src/Factory.php`, `src/Generator.php`, `src/Provider/Base.php` | the recorded names for 17 seeds (`generator_test.rs`) |
| The `en_US` person provider's `name()` (the formats and name lists, `firstName()`, `lastName()`, `title()`, `suffix()`) | `src/Provider/Person.php`, `src/Provider/en_US/Person.php` | the recorded names |
| `mt_rand()`, `mt_srand()` (MT19937 with PHP's range scaling) | PHP's `mt_rand()` | the recorded sequences (`mt_rand_test.rs`) |

## Known differences from PHP

See [docs/differences.md](../../docs/differences.md).

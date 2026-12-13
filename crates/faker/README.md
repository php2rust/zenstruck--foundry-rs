# Faker

Private workspace crate: a port of `fakerphp/faker` v1.24.1 (`e0ee18eb`),
only the parts Foundry's factories in symfony--ux-rs's test kernel use. MIT;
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

| Area | PHP | This port | Why |
|---|---|---|---|
| `mt_rand()` state | One global state per process | One state per `Generator` | Rust code has no global PHP state; a `Generator` is what Foundry seeds |
| Locales and providers | Every locale and provider | `en_US` and the person provider's `name()` | Only what the ported tests use |

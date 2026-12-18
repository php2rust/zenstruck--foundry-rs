//! Port of `Faker\Provider\Address` with the `en_US` data
//! (`Faker\Provider\en_US\Address`): `city()`.
//!
//! Upstream: fakerphp/faker src/Faker/Provider/Address.php src/Faker/Provider/en_US/Address.php

#![expect(
    clippy::doc_markdown,
    reason = "the Upstream line names upstream's `en_US` path"
)]

use crate::mt_rand::MtRand;
use crate::provider::base::random_element;

/// `en_US\Address::$cityPrefix`.
pub const CITY_PREFIX: &[&str] = &["North", "East", "West", "South", "New", "Lake", "Port"];

/// `en_US\Address::$citySuffix`.
pub const CITY_SUFFIX: &[&str] = &[
    "town", "ton", "land", "ville", "berg", "burgh", "borough", "bury", "view", "port", "mouth",
    "stad", "furt", "chester", "mouth", "fort", "haven", "side", "shire",
];

/// `en_US\Address::$cityFormats`.
pub const CITY_FORMATS: &[&str] = &[
    "{{cityPrefix}} {{firstName}}{{citySuffix}}",
    "{{cityPrefix}} {{firstName}}",
    "{{firstName}}{{citySuffix}}",
    "{{lastName}}{{citySuffix}}",
];

/// `cityPrefix()`.
pub fn city_prefix(mt: &mut MtRand) -> &'static str {
    random_element(mt, CITY_PREFIX).unwrap_or_default()
}

/// `citySuffix()`.
pub fn city_suffix(mt: &mut MtRand) -> &'static str {
    random_element(mt, CITY_SUFFIX).unwrap_or_default()
}

/// The format of `city()`, to parse.
pub fn city_format(mt: &mut MtRand) -> &'static str {
    random_element(mt, CITY_FORMATS).unwrap_or_default()
}

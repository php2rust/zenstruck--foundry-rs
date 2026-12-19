//! Port of `Faker\Generator`: the formatters of its providers, `seed()`
//! and `parse()`.
//!
//! Upstream: fakerphp/faker src/Faker/Generator.php

use std::error::Error;
use std::fmt;
use std::sync::{Mutex, PoisonError};

use crate::mt_rand::MtRand;
use crate::provider::{address, base, lorem, person, uuid};

/// An unknown formatter: `InvalidArgumentException`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownFormat(pub String);

impl fmt::Display for UnknownFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Unknown format \"{}\"", self.0)
    }
}

impl Error for UnknownFormat {}

/// `Faker\Generator` with the ported `en_US` providers (person,
/// address's `city()`, lorem's `word()` and `sentence()`, `uuid()`).
#[derive(Debug, Default)]
pub struct Generator {
    mt: Mutex<MtRand>,
}

impl Generator {
    /// A generator seeded at random.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn with_mt<R>(&self, f: impl FnOnce(&mut MtRand) -> R) -> R {
        let mut mt = self.mt.lock().unwrap_or_else(ignore_poison);
        f(&mut mt)
    }

    /// `seed($seed)`: `mt_srand((int) $seed)`, or a random seed.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "mt_srand() takes the low 32 bits"
    )]
    pub fn seed(&self, seed: Option<i64>) {
        // `mt_srand()` takes the low 32 bits.
        let mt = seed.map_or_else(MtRand::default, |seed| MtRand::new(seed as u32));
        self.with_mt(|state| *state = mt);
    }

    /// `numberBetween($int1, $int2)`.
    pub fn number_between(&self, int1: i64, int2: i64) -> i64 {
        self.with_mt(|mt| base::number_between(mt, int1, int2))
    }

    /// `format($format)`: the formatter `format` of a provider.
    ///
    /// # Errors
    ///
    /// [`UnknownFormat`] for a formatter that is not ported.
    pub fn format(&self, format: &str) -> Result<String, UnknownFormat> {
        Ok(match format {
            "name" => return Ok(self.name(None)),
            "firstName" => {
                return self.parse(self.with_mt(|mt| {
                    base::random_element(mt, person::FIRST_NAME_FORMAT).unwrap_or_default()
                }));
            }
            "title" => {
                return self.parse(self.with_mt(|mt| {
                    base::random_element(mt, person::TITLE_FORMAT).unwrap_or_default()
                }));
            }
            "firstNameMale" => self.with_mt(person::first_name_male).to_owned(),
            "firstNameFemale" => self.with_mt(person::first_name_female).to_owned(),
            "lastName" => self.with_mt(person::last_name).to_owned(),
            "titleMale" => self.with_mt(person::title_male).to_owned(),
            "titleFemale" => self.with_mt(person::title_female).to_owned(),
            "suffix" => self.with_mt(person::suffix).to_owned(),
            "word" => self.word(),
            "sentence" => self.sentence(6, true),
            "uuid" => self.uuid(),
            "city" => self.city(),
            "cityPrefix" => self.with_mt(address::city_prefix).to_owned(),
            "citySuffix" => self.with_mt(address::city_suffix).to_owned(),
            other => return Err(UnknownFormat(other.to_owned())),
        })
    }

    /// `parse($string)`: replaces each `{{formatter}}` with its value.
    ///
    /// # Errors
    ///
    /// [`UnknownFormat`] for a formatter that is not ported.
    pub fn parse(&self, string: &str) -> Result<String, UnknownFormat> {
        // preg_replace_callback('/{{\s?(\w+|[\w\\\]+->\w+?)\s?}}/u', ...)
        let mut out = String::with_capacity(string.len());
        let mut rest = string;
        while let Some(start) = rest.find("{{") {
            out.push_str(&rest[..start]);
            let after = &rest[start + 2..];
            let Some(end) = after.find("}}") else {
                out.push_str(&rest[start..]);
                return Ok(out);
            };
            let inner = &after[..end];
            let name = inner.strip_prefix(char::is_whitespace).unwrap_or(inner);
            let name = name.strip_suffix(char::is_whitespace).unwrap_or(name);
            if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
                out.push_str("{{");
                rest = after;
                continue;
            }
            out.push_str(&self.format(name)?);
            rest = &after[end + 2..];
        }
        out.push_str(rest);
        Ok(out)
    }

    /// `word()`.
    pub fn word(&self) -> String {
        self.with_mt(lorem::word).to_owned()
    }

    /// `sentence($nbWords, $variableNbWords)` (by default 6 and `true`).
    pub fn sentence(&self, nb_words: i64, variable_nb_words: bool) -> String {
        self.with_mt(|mt| lorem::sentence(mt, nb_words, variable_nb_words))
    }

    /// `uuid()`.
    pub fn uuid(&self) -> String {
        self.with_mt(uuid::uuid)
    }

    /// `city()`.
    pub fn city(&self) -> String {
        let format = self.with_mt(address::city_format);
        // The city formats name only ported formatters.
        self.parse(format).unwrap_or_default()
    }

    /// `randomElement($array)` on a list of strings: `None` for an empty
    /// list.
    pub fn random_element(&self, elements: &[&str]) -> Option<String> {
        self.with_mt(|mt| base::random_element(mt, elements).map(str::to_owned))
    }

    /// `name($gender)`.
    pub fn name(&self, gender: Option<&str>) -> String {
        let format = self.with_mt(|mt| person::name_format(mt, gender));
        // The name formats name only ported formatters.
        self.parse(format).unwrap_or_default()
    }
}

/// The guard of a poisoned lock: the state as the panic left it.
#[expect(
    clippy::disallowed_methods,
    reason = "a panic in another thread leaves the generator usable"
)]
fn ignore_poison<T>(error: PoisonError<T>) -> T {
    error.into_inner()
}

//! Port of `Faker\Provider\Person` with the `en_US` data
//! (`Faker\Provider\en_US\Person`).
//!
//! Upstream: fakerphp/faker src/Faker/Provider/Person.php src/Faker/Provider/en_US/Person.php

#![expect(
    clippy::doc_markdown,
    reason = "the Upstream line names upstream's `en_US` path"
)]

use crate::mt_rand::MtRand;
use crate::provider::base::random_element;
use crate::provider::en_us::person as en_us;

/// `Person::GENDER_MALE`.
pub const GENDER_MALE: &str = "male";

/// `Person::GENDER_FEMALE`.
pub const GENDER_FEMALE: &str = "female";

/// `Person::$titleFormat`.
pub const TITLE_FORMAT: &[&str] = &["{{titleMale}}", "{{titleFemale}}"];

/// `Person::$firstNameFormat`.
pub const FIRST_NAME_FORMAT: &[&str] = &["{{firstNameMale}}", "{{firstNameFemale}}"];

/// `Person::$titleMale`.
pub const TITLE_MALE: &[&str] = &["Mr.", "Dr.", "Prof."];

/// `Person::$titleFemale`.
pub const TITLE_FEMALE: &[&str] = &["Mrs.", "Ms.", "Miss", "Dr.", "Prof."];

/// The format of `name($gender)`, to parse.
pub fn name_format(mt: &mut MtRand, gender: Option<&str>) -> &'static str {
    let format = match gender {
        Some(GENDER_MALE) => random_element(mt, en_us::MALE_NAME_FORMATS),
        Some(GENDER_FEMALE) => random_element(mt, en_us::FEMALE_NAME_FORMATS),
        _ => {
            let formats: Vec<&'static str> = en_us::MALE_NAME_FORMATS
                .iter()
                .chain(en_us::FEMALE_NAME_FORMATS)
                .copied()
                .collect();
            random_element(mt, &formats)
        }
    };
    format.unwrap_or_default()
}

/// `firstNameMale()`.
pub fn first_name_male(mt: &mut MtRand) -> &'static str {
    random_element(mt, en_us::FIRST_NAME_MALE).unwrap_or_default()
}

/// `firstNameFemale()`.
pub fn first_name_female(mt: &mut MtRand) -> &'static str {
    random_element(mt, en_us::FIRST_NAME_FEMALE).unwrap_or_default()
}

/// `lastName()`.
pub fn last_name(mt: &mut MtRand) -> &'static str {
    random_element(mt, en_us::LAST_NAME).unwrap_or_default()
}

/// `titleMale()`.
pub fn title_male(mt: &mut MtRand) -> &'static str {
    random_element(mt, TITLE_MALE).unwrap_or_default()
}

/// `titleFemale()`.
pub fn title_female(mt: &mut MtRand) -> &'static str {
    random_element(mt, TITLE_FEMALE).unwrap_or_default()
}

/// `suffix()` (`en_US`).
pub fn suffix(mt: &mut MtRand) -> &'static str {
    random_element(mt, en_us::SUFFIX).unwrap_or_default()
}

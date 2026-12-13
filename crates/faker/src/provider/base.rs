//! Port of `Faker\Provider\Base`: the random helpers the ported
//! providers use.
//!
//! Upstream: fakerphp/faker src/Faker/Provider/Base.php

use crate::mt_rand::MtRand;

/// `numberBetween($int1, $int2)`.
pub fn number_between(mt: &mut MtRand, int1: i64, int2: i64) -> i64 {
    let min = if int1 < int2 { int1 } else { int2 };
    let max = if int1 < int2 { int2 } else { int1 };

    mt.range(min, max)
}

/// `randomElement($array)`: `None` for an empty list.
pub fn random_element<'a>(mt: &mut MtRand, elements: &[&'a str]) -> Option<&'a str> {
    if elements.is_empty() {
        return None;
    }

    random_elements(mt, elements, 1).first().copied()
}

/// `randomElements($array, $count)` without duplicates, for a `count`
/// of at most the number of elements.
pub fn random_elements<'a>(mt: &mut MtRand, elements: &[&'a str], count: usize) -> Vec<&'a str> {
    let number_of_elements = elements.len();
    let mut random_elements = Vec::with_capacity(count);
    if number_of_elements < count {
        return random_elements;
    }

    let max_index = i64::try_from(number_of_elements).unwrap_or(i64::MAX) - 1;
    let mut element_has_been_selected_already = vec![false; number_of_elements];

    while random_elements.len() < count {
        let index = usize::try_from(mt.range(0, max_index)).unwrap_or_default();

        if element_has_been_selected_already[index] {
            continue;
        }
        element_has_been_selected_already[index] = true;

        random_elements.push(elements[index]);
    }

    random_elements
}

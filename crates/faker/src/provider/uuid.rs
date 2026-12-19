//! Port of the UUID provider.
//!
//! Upstream: fakerphp/faker src/Faker/Provider/Uuid.php

use md5::{Digest, Md5};

use crate::mt_rand::MtRand;
use crate::provider::base;

/// `uuid()`: a name based MD5 UUID (version 3).
pub fn uuid(mt: &mut MtRand) -> String {
    let high = base::number_between(mt, 0, 2_147_483_647);
    let low = base::number_between(mt, 0, 2_147_483_647);

    // Hash the seed and convert to a byte array
    let mut bytes: [u8; 16] = Md5::digest(format!("{high}#{low}")).into();

    // correct byte order for big endian architecture
    if cfg!(target_endian = "big") {
        bytes[0..4].reverse();
        bytes[4..6].reverse();
        bytes[6..8].reverse();
    }

    // apply version number
    bytes[6] = (bytes[6] & 0x0f) | 0x30;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;

    // cast to string
    let hex = bytes.map(|byte| format!("{byte:02x}")).concat();
    [
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..],
    ]
    .join("-")
}

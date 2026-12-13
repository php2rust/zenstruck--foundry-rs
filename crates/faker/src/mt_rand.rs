//! PHP's `mt_srand()` and `mt_rand()` (`MT_RAND_MT19937` mode): the
//! Mersenne Twister of `ext/random`, with its uniform ranges.
//!
//! Upstream: none

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher as _, Hasher as _};
use std::time::{SystemTime, UNIX_EPOCH};

const N: usize = 624;
const M: usize = 397;

/// The state of PHP's Mersenne Twister.
#[derive(Debug, Clone)]
pub struct MtRand {
    state: [u32; N],
    count: usize,
}

impl Default for MtRand {
    /// A generator seeded at random, as PHP seeds `mt_rand()` on first
    /// use.
    fn default() -> Self {
        Self::new(random_seed())
    }
}

/// A random 32-bit seed (PHP: `php_random_bytes`).
#[expect(clippy::cast_possible_truncation, reason = "the low 32 bits")]
fn random_seed() -> u32 {
    let mut hasher = RandomState::new().build_hasher();
    hasher.write_u64(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs()),
    );
    let bits = hasher.finish();
    // The low half, mixed with the high half.
    (bits ^ (bits >> 32)) as u32
}

const fn hi_bit(u: u32) -> u32 {
    u & 0x8000_0000
}

const fn lo_bit(u: u32) -> u32 {
    u & 0x0000_0001
}

const fn lo_bits(u: u32) -> u32 {
    u & 0x7fff_ffff
}

const fn mix_bits(u: u32, v: u32) -> u32 {
    hi_bit(u) | lo_bits(v)
}

/// `twist(m, u, v)` of `MT_RAND_MT19937`.
const fn twist(m: u32, u: u32, v: u32) -> u32 {
    m ^ (mix_bits(u, v) >> 1) ^ (0u32.wrapping_sub(lo_bit(v)) & 0x9908_b0df)
}

impl MtRand {
    /// `mt_srand($seed)`.
    #[must_use]
    pub fn new(seed: u32) -> Self {
        let mut state = [0u32; N];
        state[0] = seed;
        for i in 1..N {
            let previous = state[i - 1];
            state[i] = 1_812_433_253u32
                .wrapping_mul(previous ^ (previous >> 30))
                .wrapping_add(u32::try_from(i).unwrap_or_default());
        }
        let mut mt = Self { state, count: 0 };
        mt.reload();
        mt
    }

    /// `mt_srand($seed)` on this generator.
    pub fn seed(&mut self, seed: u32) {
        *self = Self::new(seed);
    }

    /// `php_mt_reload()`.
    fn reload(&mut self) {
        let s = &mut self.state;
        for i in 0..N - M {
            s[i] = twist(s[i + M], s[i], s[i + 1]);
        }
        for i in N - M..N - 1 {
            s[i] = twist(s[i + M - N], s[i], s[i + 1]);
        }
        s[N - 1] = twist(s[M - 1], s[N - 1], s[0]);
        self.count = 0;
    }

    /// The next 32 bits (`php_mt_rand()`).
    pub fn next_u32(&mut self) -> u32 {
        if self.count >= N {
            self.reload();
        }
        let mut s1 = self.state[self.count];
        self.count += 1;
        s1 ^= s1 >> 11;
        s1 ^= (s1 << 7) & 0x9d2c_5680;
        s1 ^= (s1 << 15) & 0xefc6_0000;
        s1 ^ (s1 >> 18)
    }

    /// `mt_rand()`: 31 bits.
    pub fn mt_rand(&mut self) -> i64 {
        i64::from(self.next_u32() >> 1)
    }

    /// `mt_rand($min, $max)` (and `rand($min, $max)`), for `$min <= $max`.
    pub fn range(&mut self, min: i64, max: i64) -> i64 {
        let umax = max.wrapping_sub(min).cast_unsigned();
        let offset = if umax > u64::from(u32::MAX) {
            self.range64(umax)
        } else {
            u64::from(self.range32(u32::try_from(umax).unwrap_or(u32::MAX)))
        };
        min.wrapping_add(offset.cast_signed())
    }

    /// `php_random_range32()`.
    fn range32(&mut self, umax: u32) -> u32 {
        let mut result = self.next_u32();
        if umax == u32::MAX {
            return result;
        }
        let umax = umax + 1;
        if umax.is_power_of_two() {
            return result & (umax - 1);
        }
        let ceiling = u32::MAX - (u32::MAX % umax) - 1;
        while result > ceiling {
            result = self.next_u32();
        }
        result % umax
    }

    fn next_u64(&mut self) -> u64 {
        let low = u64::from(self.next_u32());
        let high = u64::from(self.next_u32());
        low | (high << 32)
    }

    /// `php_random_range64()`.
    fn range64(&mut self, umax: u64) -> u64 {
        let mut result = self.next_u64();
        if umax == u64::MAX {
            return result;
        }
        let umax = umax + 1;
        if umax.is_power_of_two() {
            return result & (umax - 1);
        }
        let ceiling = u64::MAX - (u64::MAX % umax) - 1;
        while result > ceiling {
            result = self.next_u64();
        }
        result % umax
    }
}

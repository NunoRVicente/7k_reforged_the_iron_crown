//! Synchronised random number generator. Port of `OMISC.cpp`: `Misc::random`, `Misc::rand`, seed functions.
//!
//! The C++ game has two generators: `misc` (synchronised, part of the game state) and `misc2` (local, for
//! display). Only `misc` lives here. The client has its own generator for cosmetic randomness, so display
//! code can never change the game, which the C++ enforced at runtime with `lock_seed()`.

/// The game's 32-bit linear congruential generator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SimRng {
    seed: i32,
}

const MULTIPLIER: i32 = 0x015a_4e35;
const INCREMENT: i32 = 1;
const RANDOM_MAX: u32 = 0x7FFF;

impl SimRng {
    pub const fn new(seed: i32) -> Self {
        Self { seed }
    }

    // port of OMISC.cpp: Misc::get_random_seed()
    pub const fn seed(&self) -> i32 {
        self.seed
    }

    // port of OMISC.cpp: Misc::set_random_seed()
    pub fn set_seed(&mut self, seed: i32) {
        self.seed = seed;
    }

    fn advance(&mut self) -> u32 {
        // C++: random_seed = MULTIPLIER * random_seed + INCREMENT (relies on wrapping signed overflow)
        self.seed = MULTIPLIER.wrapping_mul(self.seed).wrapping_add(INCREMENT);
        ((self.seed >> 16) as u32) & RANDOM_MAX
    }

    // port of OMISC.cpp: Misc::random()
    /// A number in `0..max_num`. `max_num` must be in `0..=0x7FFF`, as the C++ asserts.
    pub fn random(&mut self, max_num: i32) -> i32 {
        debug_assert!((0..=0x7FFF).contains(&max_num), "Misc::random({max_num})");
        let r = self.advance();
        // C++: maxNum * r / (RANDOM_MAX+1) is evaluated in unsigned arithmetic (RANDOM_MAX is 0x7FFFU).
        ((max_num as u32).wrapping_mul(r) / (RANDOM_MAX + 1)) as i32
    }

    // port of OMISC.cpp: Misc::rand()
    /// A number in `0..=0x7FFF`.
    pub fn rand(&mut self) -> i32 {
        self.advance() as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Vectors generated from the C++ expressions in `Misc::random`/`Misc::rand`, compiled with clang -fwrapv.
    /// Each row: start seed, 12 calls to random() with max cycling [1, 2, 7, 100, 1000, 0x7FFF],
    /// then one rand(), then the final seed.
    #[rustfmt::skip]
    const VECTORS: &[(i32, &[i32], i32, i32)] = &[
        (1, &[0, 0, 2, 3, 355, 7116, 0, 0, 4, 94, 274, 14557], 3571, 234047114),
        (1234, &[0, 1, 4, 82, 927, 13798, 0, 1, 5, 65, 872, 14462], 22037, -703265889),
        (-1891219991, &[0, 1, 5, 47, 863, 10027, 0, 1, 2, 98, 613, 29650], 16162, 1059236882),
        (2147483647, &[0, 0, 4, 63, 710, 16194, 0, 1, 4, 45, 625, 3449], 25546, -473293696),
        (-2147483648, &[0, 0, 0, 33, 33, 11655, 0, 1, 1, 70, 949, 9003], 14558, 954118533),
    ];

    #[test]
    fn matches_cpp_vectors() {
        let maxes = [1, 2, 7, 100, 1000, 0x7FFF];
        for &(seed, randoms, rand, final_seed) in VECTORS {
            let mut rng = SimRng::new(seed);
            for (i, &expected) in randoms.iter().enumerate() {
                assert_eq!(rng.random(maxes[i % 6]), expected, "seed {seed} call {i}");
            }
            assert_eq!(rng.rand(), rand, "seed {seed} rand()");
            assert_eq!(rng.seed(), final_seed, "seed {seed} final");
        }
    }

    #[test]
    fn random_zero_max_is_zero() {
        let mut rng = SimRng::new(99);
        assert_eq!(rng.random(0), 0);
    }
}

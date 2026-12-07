//! The game's random numbers.
//!
//! The generator is the one in the runtime library the 1995 game was built with. The same
//! seed has to give the same game, so its constants and the places it is reseeded are part of
//! the rules.

use crate::host::TickClock;

const MULTIPLIER: u32 = 0x015A_4E35;
const INCREMENT: u32 = 1;
const VALUE_BITS: u32 = 15;
const VALUE_MASK: u32 = (1 << VALUE_BITS) - 1;
/// A reseed keeps this much of the seed it is given.
const SEED_MASK: u16 = 0x7fff;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RandomGenerator {
    pub state: u32,
}

impl RandomGenerator {
    pub fn seeded_with(seed: u16) -> RandomGenerator {
        RandomGenerator {
            state: u32::from(seed),
        }
    }

    /// The next value, from 0 to 32767.
    pub fn next_value(&mut self) -> i16 {
        self.state = self.state.wrapping_mul(MULTIPLIER).wrapping_add(INCREMENT);
        ((self.state >> 16) & VALUE_MASK) as i16
    }
}

/// The original's `rand_range`: a random whole number from `lowest` to `highest`.
pub fn rand_range(random: &mut RandomGenerator, lowest: i16, highest: i16) -> i16 {
    let span = highest.wrapping_sub(lowest).wrapping_add(1);
    let scaled_to_span = (i32::from(random.next_value()) * i32::from(span)) >> VALUE_BITS;
    (scaled_to_span as i16).wrapping_add(lowest)
}

/// The original's `random_reseed`: restarts the generator from the low bits of `seed`, which
/// the game derives from a position so that a place looks the same each time it is visited.
pub fn random_reseed(random: &mut RandomGenerator, seed: i32) {
    *random = RandomGenerator::seeded_with(seed as u16 & SEED_MASK);
}

/// The original's `randmize`: restarts the generator from the time the program has been running.
pub fn randmize(random: &mut RandomGenerator, clock: &mut dyn TickClock) {
    *random = RandomGenerator::seeded_with(clock.ticks() as u16 & SEED_MASK);
}

/// The original's `random_activate`. The original takes an argument and ignores it; this
/// leaves it out.
pub fn random_activate(random: &mut RandomGenerator, clock: &mut dyn TickClock) {
    randmize(random, clock);
}

/// The original's `crc`: one step of a shift register: the state moved one bit down,
/// keeping its sign, and combined with the taps when the bit moved out was set.
pub fn crc(state: i16, taps: i16) -> i16 {
    let moved_down = state >> 1;
    let is_bit_moved_out_set = state & 1 != 0;
    if is_bit_moved_out_set {
        moved_down ^ taps
    } else {
        moved_down
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rand_range_stays_inside_its_bounds() {
        let mut random = RandomGenerator::seeded_with(1);
        for _ in 0..10_000 {
            let value = rand_range(&mut random, 3, 8);
            assert!((3..=8).contains(&value), "{value} is outside 3..=8");
        }
    }
}

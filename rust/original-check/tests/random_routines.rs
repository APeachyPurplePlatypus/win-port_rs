//! The ported random-number routines give the same results as the original ones.

use colonization_rules::host::TickClock;
use colonization_rules::random::{
    rand_range, randmize, random_activate, random_reseed, RandomGenerator,
};
use original_check::assert_matches_original;

/// Generator states spread over the whole 32-bit range, including the ends.
fn generator_states() -> Vec<u32> {
    const SPREAD_STEP: u32 = 0x00c0_ffee;
    const SPREAD_COUNT: u32 = 2000;
    let mut states = vec![
        0,
        1,
        0x7fff,
        0x8000,
        0xffff,
        0x0001_0000,
        u32::MAX - 1,
        u32::MAX,
    ];
    states.extend((0..SPREAD_COUNT).map(|step| step.wrapping_mul(SPREAD_STEP)));
    states
}

/// Bounds the game uses and awkward ones, each with a span that fits 16 bits (the 32-bit
/// oracle cannot show what the 16-bit original does past that).
const BOUNDS: [(i16, i16); 14] = [
    (0, 0),
    (0, 1),
    (1, 6),
    (0, 99),
    (1, 100),
    (0, 0xc),
    (2, 4),
    (-5, 5),
    (-100, -1),
    (0, i16::MAX - 1),
    (-16000, 16000),
    (5, 4),
    (10, 3),
    (300, -300),
];

#[test]
fn rand_range_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for state in generator_states() {
        for (lowest, highest) in BOUNDS {
            oracle_input.extend(state.to_le_bytes());
            oracle_input.extend(lowest.to_le_bytes());
            oracle_input.extend(highest.to_le_bytes());

            let mut random = RandomGenerator { state };
            let drawn = rand_range(&mut random, lowest, highest);
            ported_results.extend(drawn.to_le_bytes());
            ported_results.extend(random.state.to_le_bytes());
        }
    }
    assert_matches_original("rand_range", &oracle_input, &ported_results);
}

/// Seeds and tick counts: every low 16-bit pattern class, negative values, and the extremes.
fn seeds() -> Vec<i32> {
    const SPREAD_STEP: i32 = 0x0001_2345;
    const SPREAD_COUNT: i32 = 4000;
    let mut seeds = vec![
        0,
        1,
        0x7fff,
        0x8000,
        0xffff,
        0x0001_0000,
        -1,
        i32::MIN,
        i32::MAX,
    ];
    seeds.extend((0..SPREAD_COUNT).map(|step| step.wrapping_mul(SPREAD_STEP)));
    seeds
}

struct ClockReporting {
    ticks: i32,
}

impl TickClock for ClockReporting {
    fn ticks(&mut self) -> i32 {
        self.ticks
    }
}

/// A generator in a state no reseed produces, so a reseed that does nothing is caught.
fn generator_before_reseed() -> RandomGenerator {
    RandomGenerator { state: 0xdead_beef }
}

fn seeds_as_oracle_input() -> Vec<u8> {
    seeds().into_iter().flat_map(i32::to_le_bytes).collect()
}

#[test]
fn random_reseed_matches_the_original() {
    let mut ported_results = Vec::new();
    for seed in seeds() {
        let mut random = generator_before_reseed();
        random_reseed(&mut random, seed);
        ported_results.extend(random.state.to_le_bytes());
    }
    assert_matches_original("random_reseed", &seeds_as_oracle_input(), &ported_results);
}

fn assert_clock_reseed_matches(
    routine: &str,
    ported_routine: fn(&mut RandomGenerator, &mut dyn TickClock),
) {
    let mut ported_results = Vec::new();
    for ticks in seeds() {
        let mut random = generator_before_reseed();
        ported_routine(&mut random, &mut ClockReporting { ticks });
        ported_results.extend(random.state.to_le_bytes());
    }
    assert_matches_original(routine, &seeds_as_oracle_input(), &ported_results);
}

#[test]
fn randmize_matches_the_original() {
    assert_clock_reseed_matches("randmize", randmize);
}

#[test]
fn random_activate_matches_the_original() {
    assert_clock_reseed_matches("random_activate", random_activate);
}

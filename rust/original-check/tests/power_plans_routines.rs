//! What a European power's computer player judges of the other powers and of founding
//! colonies comes out as in the original.
//!
//! Every nation named in a case is one of the four powers: for any other the original
//! reads past its tables, and the port stops. The numbers are kept as small as a game has
//! them, so every sum fits 16 bits and the oracle's wider `int` gives the same answers. A
//! leader whose expansion is 4 is left out: the original divides by zero for it.

use colonization_rules::diplomacy::is_enemy;
use colonization_rules::expansion::build_another_colony;
use colonization_rules::game::Game;
use colonization_rules::leader::LeaderTraits;
use original_check::assert_matches_original;

const POWERS: usize = 4;
const REGIONS: usize = 16;
const CASE_COUNT: usize = 20_000;
const HEADER_TURN_COUNTER_OFFSET: usize = 14;
const HEADER_PLAYER_NATION_OFFSET: usize = 24;
const HEADER_COLONY_COUNT_OFFSET: usize = 30;
const NATION_FLAGS_OFFSET: usize = 0;
const NATION_TREATIES_OFFSET: usize = 52;
const INDEPENDENT_FLAG: u8 = 0x04;
const TREATY_TERMS_WEIGHED: [u8; 4] = [0, 0x20, 0x40, 0x60];
const TREATY_TERMS_NOT_WEIGHED: u8 = 0x9f;

struct Dice(u32);

impl Dice {
    fn roll(&mut self, sides: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.0 >> 16) % sides
    }

    fn between(&mut self, lowest: i16, highest: i16) -> i16 {
        lowest + self.roll((highest - lowest + 1) as u32) as i16
    }

    fn one_in(&mut self, chances: u32) -> bool {
        self.roll(chances) == 0
    }

    fn for_each_power<Number>(
        &mut self,
        mut roll: impl FnMut(&mut Dice) -> Number,
    ) -> [Number; POWERS] {
        std::array::from_fn(|_| roll(self))
    }

    /// A power is on half the bodies of land, so that two powers meet on some and not on
    /// others.
    fn for_each_region(&mut self, highest: i16) -> [u8; REGIONS] {
        std::array::from_fn(|_| {
            if self.one_in(2) {
                0
            } else {
                self.between(0, highest) as u8
            }
        })
    }
}

struct PowerCase {
    nation: i16,
    other_nation: i16,
    player_nation: i16,
    turn_counter: i16,
    colony_count: i16,
    strongest_nation: i16,
    colony_populations: [u8; POWERS],
    populations: [u8; POWERS],
    colony_counts: [u8; POWERS],
    cargo_capacities: [u8; POWERS],
    colonies_with_room: [i8; POWERS],
    military_powers: [u16; POWERS],
    average_colony_sizes: [i16; POWERS],
    leader_traits: [[u8; 4]; POWERS],
    flags: [u8; POWERS],
    treaties: [[u8; POWERS]; POWERS],
    region_colonies: [[u8; REGIONS]; POWERS],
    region_units: [[u8; REGIONS]; POWERS],
    region_attacks: [[u8; REGIONS]; POWERS],
}

impl PowerCase {
    /// Each early way out of the two routines is taken now and then, and the numbers
    /// compared lie close enough for ties and for either side to win.
    fn rolled(dice: &mut Dice) -> PowerCase {
        let player_nation = dice.between(0, 3);
        PowerCase {
            nation: dice.between(0, 3),
            other_nation: dice.between(0, 3),
            player_nation,
            turn_counter: if dice.one_in(8) {
                dice.between(38, 40)
            } else {
                dice.between(41, 400)
            },
            colony_count: if dice.one_in(8) {
                dice.between(47, 49)
            } else {
                dice.between(0, 46)
            },
            strongest_nation: if dice.one_in(8) {
                player_nation
            } else {
                dice.between(0, 3)
            },
            colony_populations: dice.for_each_power(|dice| dice.between(5, 14) as u8),
            populations: dice.for_each_power(|dice| dice.between(0, 40) as u8),
            colony_counts: dice.for_each_power(|dice| dice.between(0, 9) as u8),
            cargo_capacities: dice.for_each_power(|dice| dice.between(0, 30) as u8),
            colonies_with_room: dice.for_each_power(|dice| dice.between(-1, 3) as i8),
            military_powers: dice.for_each_power(|dice| dice.between(0, 6) as u16 * 100),
            average_colony_sizes: dice.for_each_power(|dice| dice.between(-3, 22)),
            leader_traits: dice.for_each_power(|dice| {
                [
                    dice.between(-3, 3) as u8,
                    dice.between(-4, 3) as u8,
                    dice.roll(256) as u8,
                    dice.roll(256) as u8,
                ]
            }),
            flags: dice.for_each_power(|dice| {
                let other_flags = dice.roll(256) as u8 & !INDEPENDENT_FLAG;
                if dice.one_in(16) {
                    other_flags | INDEPENDENT_FLAG
                } else {
                    other_flags
                }
            }),
            treaties: dice.for_each_power(|dice| {
                dice.for_each_power(|dice| {
                    TREATY_TERMS_WEIGHED[dice.roll(4) as usize]
                        | (dice.roll(256) as u8 & TREATY_TERMS_NOT_WEIGHED)
                })
            }),
            region_colonies: dice.for_each_power(|dice| dice.for_each_region(3)),
            region_units: dice.for_each_power(|dice| dice.for_each_region(9)),
            region_attacks: dice.for_each_power(|dice| dice.for_each_region(9)),
        }
    }

    fn oracle_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        let numbers = [
            self.nation,
            self.other_nation,
            self.player_nation,
            self.turn_counter,
            self.colony_count,
            self.strongest_nation,
        ];
        for number in numbers {
            bytes.extend(number.to_le_bytes());
        }
        bytes.extend(self.colony_populations);
        bytes.extend(self.populations);
        bytes.extend(self.colony_counts);
        bytes.extend(self.cargo_capacities);
        bytes.extend(self.colonies_with_room.map(|count| count as u8));
        for military_power in self.military_powers {
            bytes.extend(military_power.to_le_bytes());
        }
        for average_colony_size in self.average_colony_sizes {
            bytes.extend(average_colony_size.to_le_bytes());
        }
        bytes.extend(self.leader_traits.as_flattened());
        bytes.extend(self.flags);
        bytes.extend(self.treaties.as_flattened());
        bytes.extend(self.region_colonies.as_flattened());
        bytes.extend(self.region_units.as_flattened());
        bytes.extend(self.region_attacks.as_flattened());
        bytes
    }

    fn game(&self) -> Game {
        let mut game = Game::blank();
        let header_numbers = [
            (HEADER_TURN_COUNTER_OFFSET, self.turn_counter),
            (HEADER_PLAYER_NATION_OFFSET, self.player_nation),
            (HEADER_COLONY_COUNT_OFFSET, self.colony_count),
        ];
        for (offset, number) in header_numbers {
            game.header.0[offset..offset + 2].copy_from_slice(&number.to_le_bytes());
        }
        game.standings.nations_by_rank[POWERS - 1] = self.strongest_nation;
        game.standings.colony_populations = self.colony_populations;
        game.standings.populations = self.populations;
        game.standings.colony_counts = self.colony_counts;
        game.standings.cargo_capacities = self.cargo_capacities;
        game.standings.colonies_with_room = self.colonies_with_room;
        game.standings.military_powers = self.military_powers;
        game.standings.average_colony_sizes = self.average_colony_sizes;
        game.leader_traits = self.leader_traits.map(LeaderTraits);
        for (power, nation) in game.nations.iter_mut().enumerate() {
            nation.0[NATION_FLAGS_OFFSET] = self.flags[power];
            nation.0[NATION_TREATIES_OFFSET..NATION_TREATIES_OFFSET + POWERS]
                .copy_from_slice(&self.treaties[power]);
        }
        game.regions.colony_counts = self.region_colonies;
        game.regions.unit_counts = self.region_units;
        game.regions.attacks = self.region_attacks;
        game
    }
}

fn assert_judgement_matches(routine: &str, judge: impl Fn(&Game, &PowerCase) -> i16) {
    let mut dice = Dice(routine.len() as u32);
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for _ in 0..CASE_COUNT {
        let case = PowerCase::rolled(&mut dice);
        oracle_input.extend(case.oracle_bytes());
        ported_results.extend(judge(&case.game(), &case).to_le_bytes());
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn is_enemy_matches_the_original() {
    assert_judgement_matches("is_enemy", |game, case| {
        i16::from(is_enemy(game, case.nation, case.other_nation))
    });
}

#[test]
fn build_another_colony_matches_the_original() {
    assert_judgement_matches("build_another_colony", |game, case| {
        build_another_colony(game, case.nation)
    });
}

#[test]
#[should_panic(expected = "build_another_colony reads what is kept for nation 4")]
fn a_nation_that_is_no_power_stops_with_the_routine_named() {
    build_another_colony(&Game::blank(), 4);
}

#[test]
#[should_panic(expected = "build_another_colony divides by zero for a leader whose expansion is 4")]
fn a_leader_the_original_divides_by_zero_for_stops_with_the_routine_named() {
    let mut game = Game::blank();
    game.standings.colony_counts[0] = 1;
    game.standings.colonies_with_room[0] = 1;
    game.leader_traits[0] = LeaderTraits([0, 4, 0, 0]);
    build_another_colony(&game, 0);
}

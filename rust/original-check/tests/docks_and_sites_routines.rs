//! The ported routines for who next appears on a power's docks, what can be bought there,
//! where a colony's buildings are drawn and the order of a colony's people give the same
//! results as the original ones.

use colonization_rules::building_sites::{compute_colony_screen, make_building_table};
use colonization_rules::colony_people::sort_colonists_by_profession;
use colonization_rules::game::{Game, SITE_COUNT};
use colonization_rules::host::TickClock;
use colonization_rules::purchase::{
    setup_purchase, Purchase, PurchaseSetup, PURCHASE_COUNT, PURCHASE_RECORD_BYTES,
};
use colonization_rules::random::RandomGenerator;
use colonization_rules::recruit::fill_docks;
use colonization_rules::strategy::strategy_routine;
use original_check::{assert_matches_original, pattern_byte};

const BUILDING_KIND_OFFSET: usize = 5;
const BUILDING_FAMILY_OFFSET: usize = 6;
const COLONY_RECORD_BYTES: usize = 202;
const COLONY_X_OFFSET: usize = 0;
const COLONY_Y_OFFSET: usize = 1;
const COLONY_POPULATION_OFFSET: usize = 31;
const COLONY_JOBS_OFFSET: usize = 32;
const COLONY_WORKPLACES_OFFSET: usize = 112;
const COLONY_BUILDING_BITS_OFFSET: usize = 132;
const NATION_DOCKS_OFFSET: usize = 2;
const NATION_FATHER_BITS_OFFSET: usize = 7;
const NATION_RECRUIT_GENERATOR_OFFSET: usize = 68;
const NATION_RECRUIT_SHIFT_OFFSET: usize = 69;
const NATION_TEXT_CONTROL_OFFSET: usize = 49;
const HEADER_VIEW_NATION_OFFSET: usize = 22;
const HEADER_DIFFICULTY_OFFSET: usize = 38;

/// Match `oracle/groups/docks_and_sites.c`.
const PURCHASE_PATTERN_SALT: usize = 271;
const DOCKS_GAME_PATTERN_SALT: usize = 277;
const SITE_PATTERN_SALT: usize = 281;
const BUILDING_COUNT: usize = 42;
const BUILDING_BITS_BYTE_COUNT: usize = 6;
const DOCKS_PLACE_COUNT: usize = 3;
const FATHER_BYTES: usize = 4;

/// Not part of any table the original fills: tells the test's own pattern apart.
const SORTED_COLONY_PATTERN_SALT: usize = 283;

fn extend_with_i16s(bytes: &mut Vec<u8>, values: &[i16]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

fn patterned_purchases() -> [Purchase; PURCHASE_COUNT] {
    std::array::from_fn(|entry| {
        Purchase(std::array::from_fn(|offset| {
            pattern_byte(
                entry * PURCHASE_RECORD_BYTES + offset,
                PURCHASE_PATTERN_SALT,
            )
        }))
    })
}

/// Every entry, filled with the game's own numbers, with numbers of which only the low byte
/// is kept, and with negative ones.
#[test]
fn setup_purchase_matches_the_original() {
    const SETUPS: [PurchaseSetup; 3] = [
        PurchaseSetup {
            first_byte: 0,
            unit_kind: 17,
            price: 5000,
            tax_cut: 8,
            fourth_byte: -1,
        },
        PurchaseSetup {
            first_byte: 0x1fe,
            unit_kind: 0x10b,
            price: -2,
            tax_cut: 0x203,
            fourth_byte: 0x304,
        },
        PurchaseSetup {
            first_byte: -3,
            unit_kind: -4,
            price: 0x1234,
            tax_cut: -5,
            fourth_byte: 6,
        },
    ];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for setup in SETUPS {
        for entry in 0..PURCHASE_COUNT as i16 {
            extend_with_i16s(
                &mut oracle_input,
                &[
                    setup.first_byte,
                    setup.unit_kind,
                    setup.price,
                    setup.tax_cut,
                    setup.fourth_byte,
                    entry,
                ],
            );
            let mut purchases = patterned_purchases();
            setup_purchase(&mut purchases, setup, entry);
            ported_results.extend(purchases.iter().flat_map(|purchase| purchase.0));
        }
    }
    assert_matches_original("setup_purchase", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "setup_purchase")]
fn there_is_no_seventh_purchase() {
    let setup = PurchaseSetup {
        first_byte: 0,
        unit_kind: 0,
        price: 0,
        tax_cut: 0,
        fourth_byte: 0,
    };
    setup_purchase(&mut patterned_purchases(), setup, PURCHASE_COUNT as i16);
}

/// The original changes nothing whichever nation's view is shown; the port has nothing to
/// change.
#[test]
fn strategy_routine_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for view_nation in [-1i16, 0, 3, 11] {
        extend_with_i16s(&mut oracle_input, &[view_nation]);
        let mut game = Game::blank();
        for (offset, byte) in game.header.0.iter_mut().enumerate() {
            *byte = pattern_byte(offset, DOCKS_GAME_PATTERN_SALT);
        }
        game.header.0[HEADER_VIEW_NATION_OFFSET..][..2].copy_from_slice(&view_nation.to_le_bytes());
        strategy_routine();
        ported_results.extend(game.header.0);
    }
    assert_matches_original("strategy_routine", &oracle_input, &ported_results);
}

struct FixedClock(i32);

impl TickClock for FixedClock {
    fn ticks(&mut self) -> i32 {
        self.0
    }
}

/// The kind of place a family of buildings is drawn at, when the families are numbered in
/// the order of the places.
fn kind_of_place(place: usize) -> i8 {
    match place {
        0..=6 => 0,
        7..=10 => 1,
        11..=12 => 2,
        13 => 3,
        _ => 4,
    }
}

/// Each building's family and kind. Every kind has as many families as it has places.
struct BuildingLines {
    families: [i8; BUILDING_COUNT],
    kinds: [i8; BUILDING_COUNT],
}

fn lines_in_the_order_of_the_places() -> BuildingLines {
    let families: [i8; BUILDING_COUNT] =
        std::array::from_fn(|building| (building * SITE_COUNT / BUILDING_COUNT) as i8);
    BuildingLines {
        families,
        kinds: families.map(|family| kind_of_place(family as usize)),
    }
}

fn lines_out_of_order() -> BuildingLines {
    let families: [i8; BUILDING_COUNT] =
        std::array::from_fn(|building| ((building * 7 + 3) % SITE_COUNT) as i8);
    BuildingLines {
        families,
        kinds: families.map(|family| kind_of_place((family as usize * 4 + 1) % SITE_COUNT)),
    }
}

/// Colonies in different places, reseeded from different numbers, with no buildings, all,
/// and two mixtures; with the families of buildings in the order of the places and out of
/// it; asked for as the first colony and as another.
fn assert_layout_matches(routine: &str, lay_out: fn(&mut Game, &mut dyn TickClock)) {
    const TICKS: i32 = 123_456_789;
    const SEED_BASES: [i32; 3] = [0, 77, 0x1234_5678];
    const PLACES: [(u8, u8); 4] = [(0, 0), (20, 30), (57, 71), (3, 200)];
    const BUILDINGS_STANDING: [[u8; BUILDING_BITS_BYTE_COUNT]; 4] = [
        [0x00; BUILDING_BITS_BYTE_COUNT],
        [0xff; BUILDING_BITS_BYTE_COUNT],
        [0x49, 0x92, 0x24, 0x49, 0x92, 0x24],
        [0x36, 0x6d, 0xdb, 0xb6, 0x6d, 0xdb],
    ];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for lines in [lines_in_the_order_of_the_places(), lines_out_of_order()] {
        for seed_base in SEED_BASES {
            for (x, y) in PLACES {
                for building_bits in BUILDINGS_STANDING {
                    for colony in [0, 2] {
                        oracle_input.extend(TICKS.to_le_bytes());
                        oracle_input.extend(seed_base.to_le_bytes());
                        extend_with_i16s(
                            &mut oracle_input,
                            &[i16::from(x), i16::from(y), colony as i16],
                        );
                        oracle_input.extend(building_bits);
                        oracle_input.extend(lines.families.map(|family| family as u8));
                        oracle_input.extend(lines.kinds.map(|kind| kind as u8));

                        let mut game = Game::blank();
                        game.site_kinds =
                            std::array::from_fn(|place| pattern_byte(place, SITE_PATTERN_SALT));
                        game.site_slots = std::array::from_fn(|line| {
                            pattern_byte(line, SITE_PATTERN_SALT + 1) as i8
                        });
                        game.site_buildings = std::array::from_fn(|place| {
                            pattern_byte(place, SITE_PATTERN_SALT + 2) as i8
                        });
                        for (building, record) in game.buildings.iter_mut().enumerate() {
                            record.0[BUILDING_FAMILY_OFFSET] = lines.families[building] as u8;
                            record.0[BUILDING_KIND_OFFSET] = lines.kinds[building] as u8;
                        }
                        game.seed_base = seed_base;
                        game.current.colony_requested = colony as i16;
                        game.current.colony_record = colony;
                        let record = &mut game.colonies[colony].0;
                        record[COLONY_X_OFFSET] = x;
                        record[COLONY_Y_OFFSET] = y;
                        record[COLONY_BUILDING_BITS_OFFSET..][..BUILDING_BITS_BYTE_COUNT]
                            .copy_from_slice(&building_bits);
                        lay_out(&mut game, &mut FixedClock(TICKS));
                        ported_results.extend(game.site_kinds);
                        ported_results.extend(game.site_slots.map(|place| place as u8));
                        ported_results.extend(game.site_buildings.map(|building| building as u8));
                        ported_results.extend(game.random.state.to_le_bytes());
                    }
                }
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn make_building_table_matches_the_original() {
    assert_layout_matches("make_building_table", make_building_table);
}

#[test]
fn compute_colony_screen_matches_the_original() {
    assert_layout_matches("compute_colony_screen", compute_colony_screen);
}

struct DocksCase {
    generator: u32,
    is_from_pool: i16,
    nation: usize,
    control: i8,
    difficulty: u8,
    docks: [u8; DOCKS_PLACE_COUNT],
    recruit_generator: u8,
    recruit_shift: u8,
    father_bits: [u8; FATHER_BYTES],
}

impl DocksCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut input = Vec::new();
        input.extend(self.generator.to_le_bytes());
        extend_with_i16s(
            &mut input,
            &[
                self.is_from_pool,
                self.nation as i16,
                i16::from(self.control),
                i16::from(self.difficulty),
            ],
        );
        input.extend(self.docks);
        input.extend([self.recruit_generator, self.recruit_shift]);
        input.extend(self.father_bits);
        input
    }

    fn ported_result(&self) -> Vec<u8> {
        let mut game = Game::blank();
        game.random = RandomGenerator {
            state: self.generator,
        };
        game.current.nation = self.nation as i16;
        game.nation_texts[self.nation].0[NATION_TEXT_CONTROL_OFFSET] = self.control as u8;
        game.header.0[HEADER_DIFFICULTY_OFFSET] = self.difficulty;
        let record = &mut game.nations[self.nation].0;
        record[NATION_DOCKS_OFFSET..][..DOCKS_PLACE_COUNT].copy_from_slice(&self.docks);
        record[NATION_RECRUIT_GENERATOR_OFFSET] = self.recruit_generator;
        record[NATION_RECRUIT_SHIFT_OFFSET] = self.recruit_shift;
        record[NATION_FATHER_BITS_OFFSET..][..FATHER_BYTES].copy_from_slice(&self.father_bits);

        let recruit = fill_docks(&mut game, self.is_from_pool != 0);
        let mut result = vec![
            recruit,
            game.nations[self.nation].0[NATION_RECRUIT_GENERATOR_OFFSET],
        ];
        result.extend(game.random.state.to_le_bytes());
        result
    }
}

/// From the pool and by the rolls, which twelve states of the generator send every way;
/// for two powers, played by a person and by the computer, at every level of difficulty;
/// with trained people only on the docks, untrained only, and mixtures; with the power's
/// own generator at its first state, its last, states past five bits and a state it never
/// leaves, and draws shifted by nothing, a little and a lot; with William Brewster, without
/// him, and with every other father.
///
/// Left out: a power's generator stopped at a draw that is not below an indentured servant,
/// for which the original draws for ever.
#[test]
fn fill_docks_matches_the_original() {
    const GENERATORS: [u32; 12] = [
        0,
        1,
        0x1234_5678,
        0xdead_beef,
        0x0bad_cafe,
        77,
        0xffff_ffff,
        0x8000_0000,
        0x0001_0000,
        0x7fff_0000,
        0x2468_ace0,
        0x1357_9bdf,
    ];
    const WAYS_ASKED: [i16; 3] = [0, 1, 0x100];
    const NATIONS: [usize; 2] = [0, 3];
    const HUMAN: i8 = 0;
    const COMPUTER: i8 = 1;
    const DOCKS: [[u8; DOCKS_PLACE_COUNT]; 5] = [
        [0, 13, 22],
        [25, 0, 5],
        [19, 8, 6],
        [28, 27, 26],
        [5, 13, 25],
    ];
    const STOPPED: u8 = 0;
    const RECRUIT_GENERATORS: [u8; 6] = [1, 0x20, 7, 0x1f, 0xff, STOPPED];
    const RECRUIT_SHIFTS: [u8; 4] = [0, 5, 0x1f, 0xed];
    const FIRST_SPECIALTY_NOT_IN_THE_POOL: u8 = 25;
    const DRAW_MASK: u8 = 0x1f;
    const BREWSTER: [u8; FATHER_BYTES] = [0, 0, 0x10, 0];
    const EVERY_FATHER_BUT_BREWSTER: [u8; FATHER_BYTES] = [0xff, 0xff, 0xef, 0xff];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for generator in GENERATORS {
        for is_from_pool in WAYS_ASKED {
            for nation in NATIONS {
                for control in [HUMAN, COMPUTER] {
                    for difficulty in 0..=4 {
                        for docks in DOCKS {
                            for recruit_generator in RECRUIT_GENERATORS {
                                for recruit_shift in RECRUIT_SHIFTS {
                                    let draws_for_ever = recruit_generator == STOPPED
                                        && recruit_shift & DRAW_MASK
                                            >= FIRST_SPECIALTY_NOT_IN_THE_POOL;
                                    if draws_for_ever {
                                        continue;
                                    }
                                    for father_bits in [BREWSTER, EVERY_FATHER_BUT_BREWSTER] {
                                        let case = DocksCase {
                                            generator,
                                            is_from_pool,
                                            nation,
                                            control,
                                            difficulty,
                                            docks,
                                            recruit_generator,
                                            recruit_shift,
                                            father_bits,
                                        };
                                        oracle_input.extend(case.oracle_input());
                                        ported_results.extend(case.ported_result());
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert_matches_original("fill_docks", &oracle_input, &ported_results);
}

/// Four hundred states of the generator, so that each of the three rolls succeeds and
/// fails at each chance the levels of difficulty give it, for a person and for the
/// computer, with William Brewster and without.
#[test]
fn fill_docks_rolls_as_the_original() {
    const GENERATOR_STATE_COUNT: u32 = 400;
    const GENERATOR_STATE_STEP: u32 = 0x9e37_79b1;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for state_number in 0..GENERATOR_STATE_COUNT {
        for control in [0, 1] {
            for difficulty in 0..=4 {
                for father_bits in [[0, 0, 0x10, 0], [0; FATHER_BYTES]] {
                    let case = DocksCase {
                        generator: state_number.wrapping_mul(GENERATOR_STATE_STEP),
                        is_from_pool: 0,
                        nation: 1,
                        control,
                        difficulty,
                        docks: [25, 0, 5],
                        recruit_generator: 7,
                        recruit_shift: 0,
                        father_bits,
                    };
                    oracle_input.extend(case.oracle_input());
                    ported_results.extend(case.ported_result());
                }
            }
        }
    }
    assert_matches_original("fill_docks", &oracle_input, &ported_results);
}

/// Every state a power's generator can be left in and every shift of its draws, so that
/// every speciality of the pool is drawn, with nobody on the docks whom a draw could repeat
/// and with three people it can.
#[test]
fn fill_docks_draws_from_the_pool_as_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for recruit_generator in 1..=0x1f {
        for recruit_shift in 0..=0x1f {
            for docks in [[25, 26, 28], [5, 8, 28]] {
                let case = DocksCase {
                    generator: 0,
                    is_from_pool: 1,
                    nation: 2,
                    control: 0,
                    difficulty: 2,
                    docks,
                    recruit_generator,
                    recruit_shift,
                    father_bits: [0; FATHER_BYTES],
                };
                oracle_input.extend(case.oracle_input());
                ported_results.extend(case.ported_result());
            }
        }
    }
    assert_matches_original("fill_docks", &oracle_input, &ported_results);
}

const WORKPLACE_COUNT: usize = 20;
const NOBODY: u8 = 0xff;

fn colony_to_sort(population: i8, jobs: &dyn Fn(usize) -> u8) -> [u8; COLONY_RECORD_BYTES] {
    let mut colony: [u8; COLONY_RECORD_BYTES] =
        std::array::from_fn(|offset| pattern_byte(offset, SORTED_COLONY_PATTERN_SALT));
    colony[COLONY_POPULATION_OFFSET] = population as u8;
    for colonist in 0..population.max(0) as usize {
        colony[COLONY_JOBS_OFFSET + colonist] = jobs(colonist);
    }
    for workplace in 0..WORKPLACE_COUNT {
        let is_worked = workplace % 2 == 0 && population > 0;
        colony[COLONY_WORKPLACES_OFFSET + workplace] = if is_worked {
            ((workplace * 3) % population as usize) as u8
        } else {
            NOBODY
        };
    }
    colony
}

/// Colonies of a negative number of people, none, one, two, some and thirty-two, whose jobs
/// are mixed, some read as negative, or all the same, or fall, or already rise; with the
/// first colonist picked and the last; in the first colony's record and another.
///
/// Left out: a picked colonist or a worker past the colony's people, for whom the original
/// reads a byte it never set, and more than thirty-two people, who overrun its lists.
#[test]
fn sort_colonists_by_profession_matches_the_original() {
    const POPULATIONS: [i8; 7] = [-1, 0, 1, 2, 3, 7, 32];
    let job_sets: [&dyn Fn(usize) -> u8; 5] = [
        &|colonist| pattern_byte(colonist, SORTED_COLONY_PATTERN_SALT + 1),
        &|colonist| pattern_byte(colonist, SORTED_COLONY_PATTERN_SALT + 2) % 5,
        &|_| 9,
        &|colonist| 40 - colonist as u8,
        &|colonist| colonist as u8,
    ];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for population in POPULATIONS {
        for jobs in job_sets {
            for picked_colonist in [0, i16::from(population.max(1)) - 1] {
                for colony_record in [0, 2] {
                    let colony = colony_to_sort(population, jobs);
                    oracle_input.extend(colony);
                    extend_with_i16s(&mut oracle_input, &[picked_colonist, colony_record as i16]);

                    let mut game = Game::blank();
                    game.colonies[colony_record].0 = colony;
                    game.current.colony_record = colony_record;
                    game.selected_colonist = picked_colonist;
                    sort_colonists_by_profession(&mut game);
                    ported_results.extend(game.colonies[colony_record].0);
                    extend_with_i16s(&mut ported_results, &[game.selected_colonist]);
                }
            }
        }
    }
    assert_matches_original(
        "sort_colonists_by_profession",
        &oracle_input,
        &ported_results,
    );
}

#[test]
#[should_panic(expected = "sort_colonists_by_profession")]
fn a_picked_colonist_past_the_colony_is_refused() {
    let mut game = Game::blank();
    game.colonies[0].0[COLONY_POPULATION_OFFSET] = 3;
    game.selected_colonist = 3;
    sort_colonists_by_profession(&mut game);
}

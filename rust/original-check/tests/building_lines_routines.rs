//! The ported routines for where a building stands in its line and on the colony screen,
//! and some small ones (the order a colony builds in, the crosses an immigrant takes, a
//! sort), give the same results as the original ones.

use colonization_rules::arithmetic::sort_pairs_by_key;
use colonization_rules::colony_facts::{
    building_class_if_own, building_class_value, setup_building,
};
use colonization_rules::construction::reset_building_sequence;
use colonization_rules::fixed_tables::init_data;
use colonization_rules::game::{Game, SITE_COUNT, SITE_KIND_COUNT};
use colonization_rules::host::TickClock;
use colonization_rules::immigration::europe_religious_threshold;
use colonization_rules::purchase::PURCHASE_RECORD_BYTES;
use colonization_rules::random::RandomGenerator;
use original_check::{assert_matches_original, pattern_byte};

const BUILDING_RECORD_BYTES: usize = 12;
const BUILDING_LESSER_OFFSET: usize = 3;
const BUILDING_FAMILY_OFFSET: usize = 6;
const COLONY_X_OFFSET: usize = 0;
const COLONY_Y_OFFSET: usize = 1;
const COLONY_NATION_OFFSET: usize = 26;
const COLONY_POPULATION_OFFSET: usize = 31;
const COLONY_BUILDING_BITS_OFFSET: usize = 132;
const UNIT_X_OFFSET: usize = 0;
const UNIT_KIND_OFFSET: usize = 2;
const UNIT_OWNER_AND_FLAGS_OFFSET: usize = 3;
const NATION_FLAGS_OFFSET: usize = 0;
const NATION_TEXT_CONTROL_OFFSET: usize = 49;
const HEADER_UNIT_COUNT_OFFSET: usize = 28;
const HEADER_COLONY_COUNT_OFFSET: usize = 30;
const HEADER_DIFFICULTY_OFFSET: usize = 38;

/// Match `oracle/groups/building_lines.c`.
const BUILDING_COUNT: usize = 42;
const BUILDING_BITS_BYTE_COUNT: usize = 6;
const LINED_BUILDING_PATTERN_SALT: usize = 263;
const SITE_KIND_PATTERN_SALT: usize = 269;
const PEOPLED_UNIT_COUNT: usize = 8;
const PEOPLED_COLONY_COUNT: usize = 3;
const UNIT_TYPE_COUNT: usize = 24;
const SORTED_PAIR_COUNT: usize = 8;

const EUROPEAN_NATION_COUNT: usize = 4;
const NO_BUILDING: i8 = -1;

fn extend_with_i16s(bytes: &mut Vec<u8>, values: &[i16]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

fn set_header_i16(game: &mut Game, offset: usize, value: i16) {
    game.header.0[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

/// The first building, one in the middle and the last, put under and over buildings and
/// into lines of which only the low byte is kept, in the first line, one in the middle and
/// the last.
///
/// Left out: lines past the sixteen that have a kind, which the port refuses.
#[test]
fn setup_building_matches_the_original() {
    const BUILDINGS: [i16; 3] = [0, 5, 41];
    const PLACES_IN_LINE: [(i16, i16, i16); 5] = [
        (-1, -1, 6),
        (4, 30, -1),
        (0x1fe, 0x102, 0x203),
        (-2, -3, -4),
        (0, 0, 0),
    ];
    const FAMILIES: [i16; 3] = [0, 7, 15];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for building in BUILDINGS {
        for (lesser_building, prerequisite, greater_building) in PLACES_IN_LINE {
            for family in FAMILIES {
                extend_with_i16s(
                    &mut oracle_input,
                    &[
                        building,
                        lesser_building,
                        prerequisite,
                        greater_building,
                        family,
                    ],
                );
                let mut game = Game::blank();
                for (index, record) in game.buildings.iter_mut().enumerate() {
                    for (offset, byte) in record.0.iter_mut().enumerate() {
                        *byte = pattern_byte(
                            index * BUILDING_RECORD_BYTES + offset,
                            LINED_BUILDING_PATTERN_SALT,
                        );
                    }
                }
                game.site_kinds =
                    std::array::from_fn(|line| pattern_byte(line, SITE_KIND_PATTERN_SALT));
                setup_building(
                    &mut game,
                    building,
                    lesser_building,
                    prerequisite,
                    greater_building,
                    family,
                );
                ported_results.extend(game.buildings.iter().flat_map(|record| record.0));
                ported_results.extend(game.site_kinds);
            }
        }
    }
    assert_matches_original("setup_building", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "setup_building")]
fn there_is_no_seventeenth_line() {
    setup_building(&mut Game::blank(), 0, 0, 0, 0, SITE_KIND_COUNT as i16);
}

/// Buildings in lines of three, each line with a place of its own on the colony screen;
/// at every second place the first building of its line is drawn, and at the others the
/// second.
struct Sites {
    lesser_buildings: [i8; BUILDING_COUNT],
    families: [i8; BUILDING_COUNT],
    site_slots: [i8; SITE_COUNT],
    site_buildings: [i8; SITE_COUNT],
}

const BUILDINGS_IN_A_LINE: usize = 3;

fn sites() -> Sites {
    let site_of_family = |family: usize| (family * 4 + 3) % SITE_COUNT;
    let mut site_buildings = [NO_BUILDING; SITE_COUNT];
    for family in 0..BUILDING_COUNT / BUILDINGS_IN_A_LINE {
        let site = site_of_family(family);
        let building_drawn = family * BUILDINGS_IN_A_LINE + site % 2;
        site_buildings[site] = building_drawn as i8;
    }
    Sites {
        lesser_buildings: std::array::from_fn(|building| {
            if building % BUILDINGS_IN_A_LINE == 0 {
                NO_BUILDING
            } else {
                building as i8 - 1
            }
        }),
        families: std::array::from_fn(|building| (building / BUILDINGS_IN_A_LINE) as i8),
        site_slots: std::array::from_fn(|family| site_of_family(family) as i8),
        site_buildings,
    }
}

/// Every building, in a colony that has none, all, only the first of each line, and only
/// the second; asked for as the first colony and as another.
fn assert_site_routine_matches(routine: &str, ported_routine: fn(&Game, i16) -> i16) {
    const BUILDINGS_STANDING: [[u8; BUILDING_BITS_BYTE_COUNT]; 4] = [
        [0x00; BUILDING_BITS_BYTE_COUNT],
        [0xff; BUILDING_BITS_BYTE_COUNT],
        [0x49, 0x92, 0x24, 0x49, 0x92, 0x24],
        [0x92, 0x24, 0x49, 0x92, 0x24, 0x49],
    ];

    let sites = sites();
    let signed_bytes = |bytes: &[i8]| bytes.iter().map(|byte| *byte as u8).collect::<Vec<u8>>();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for building_bits in BUILDINGS_STANDING {
        for colony in [0, 2] {
            for building in 0..BUILDING_COUNT as i16 {
                oracle_input.extend(building_bits);
                oracle_input.extend(signed_bytes(&sites.lesser_buildings));
                oracle_input.extend(signed_bytes(&sites.families));
                oracle_input.extend(signed_bytes(&sites.site_slots));
                oracle_input.extend(signed_bytes(&sites.site_buildings));
                extend_with_i16s(&mut oracle_input, &[building, colony as i16]);

                let mut game = Game::blank();
                for (index, record) in game.buildings.iter_mut().enumerate() {
                    record.0[BUILDING_LESSER_OFFSET] = sites.lesser_buildings[index] as u8;
                    record.0[BUILDING_FAMILY_OFFSET] = sites.families[index] as u8;
                }
                game.site_slots = sites.site_slots;
                game.site_buildings = sites.site_buildings;
                game.current.colony_requested = colony as i16;
                game.colonies[colony].0[COLONY_BUILDING_BITS_OFFSET..][..BUILDING_BITS_BYTE_COUNT]
                    .copy_from_slice(&building_bits);
                extend_with_i16s(&mut ported_results, &[ported_routine(&game, building)]);
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn building_class_if_own_matches_the_original() {
    assert_site_routine_matches("building_class_if_own", building_class_if_own);
}

#[test]
fn building_class_value_matches_the_original() {
    assert_site_routine_matches("building_class_value", building_class_value);
}

struct CountingClock {
    ticks: i32,
    times_asked: u32,
}

impl TickClock for CountingClock {
    fn ticks(&mut self) -> i32 {
        self.times_asked += 1;
        self.ticks
    }
}

/// Colonies in the map's first column and row, in its middle, and in rows whose number
/// fills the high byte of sixteen bits; with nothing, something, a negative number and a
/// large one to reseed from; whatever the clock says. The clock is asked once, as the
/// original asks it.
#[test]
fn reset_building_sequence_matches_the_original() {
    const TICKS: [i32; 2] = [0, 123_456_789];
    const SEED_BASES: [i32; 4] = [0, 77, -5, 0x1234_5678];
    const PLACES: [(u8, u8); 5] = [(0, 0), (20, 30), (57, 71), (255, 127), (3, 200)];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for ticks in TICKS {
        for seed_base in SEED_BASES {
            for (x, y) in PLACES {
                for colony_record in [0, 2] {
                    oracle_input.extend(ticks.to_le_bytes());
                    oracle_input.extend(seed_base.to_le_bytes());
                    extend_with_i16s(
                        &mut oracle_input,
                        &[i16::from(x), i16::from(y), colony_record as i16],
                    );
                    let mut game = Game::blank();
                    game.random = RandomGenerator { state: 0xdead_beef };
                    game.seed_base = seed_base;
                    game.current.colony_record = colony_record;
                    game.colonies[colony_record].0[COLONY_X_OFFSET] = x;
                    game.colonies[colony_record].0[COLONY_Y_OFFSET] = y;
                    let mut clock = CountingClock {
                        ticks,
                        times_asked: 0,
                    };
                    reset_building_sequence(&mut game, &mut clock);
                    assert_eq!(clock.times_asked, 1);
                    ported_results.extend(game.random.state.to_le_bytes());
                }
            }
        }
    }
    assert_matches_original("reset_building_sequence", &oracle_input, &ported_results);
}

/// A unit as europe_religious_threshold sees it: the byte that holds its owner, its column
/// and its kind.
type PeopledUnit = (u8, u8, u8);
/// A colony as it sees one: its nation and its population.
type PeopledColony = (u8, i8);

const DOCKS_OF_ENGLAND: u8 = 236;
/// Kinds 3 and 6 are not colonists.
const JOBS_OF_KINDS: [i8; 8] = [0, 3, 0, -1, 127, 2, -128, 5];
/// Colonists of the first three powers wait on their docks, two of them the second
/// power's; a unit that is no colonist waits there too, and one power's unit stands in the
/// column of another's docks.
const UNITS_WITH_SOME_WAITING: [PeopledUnit; PEOPLED_UNIT_COUNT] = [
    (0x00, DOCKS_OF_ENGLAND, 0),
    (0x11, DOCKS_OF_ENGLAND + 1, 1),
    (0x21, DOCKS_OF_ENGLAND + 1, 2),
    (0x02, DOCKS_OF_ENGLAND + 2, 4),
    (0x01, DOCKS_OF_ENGLAND + 1, 3),
    (0x03, DOCKS_OF_ENGLAND, 5),
    (0xf3, 20, 0),
    (0x00, 31, 7),
];
const UNITS_WITH_NONE_WAITING: [PeopledUnit; PEOPLED_UNIT_COUNT] = [
    (0x00, 5, 0),
    (0x11, 6, 1),
    (0x21, DOCKS_OF_ENGLAND + 1, 6),
    (0x02, 8, 4),
    (0x01, DOCKS_OF_ENGLAND, 3),
    (0x03, 9, 5),
    (0xf3, 20, 0),
    (0x00, 31, 7),
];
const COLONIES: [PeopledColony; PEOPLED_COLONY_COUNT] = [(1, 9), (0, 4), (1, -2)];

struct ThresholdCase {
    units: [PeopledUnit; PEOPLED_UNIT_COUNT],
    nation: i16,
    colony_count: i16,
    unit_count: i16,
    current_nation: i16,
    difficulty: u8,
    nation_flags: [u8; EUROPEAN_NATION_COUNT],
    controls: [i8; EUROPEAN_NATION_COUNT],
}

impl ThresholdCase {
    fn game(&self) -> Game {
        let mut game = Game::blank();
        for (record, (owner_and_flags, x, kind)) in game.units.records.iter_mut().zip(self.units) {
            record.0[UNIT_OWNER_AND_FLAGS_OFFSET] = owner_and_flags;
            record.0[UNIT_X_OFFSET] = x;
            record.0[UNIT_KIND_OFFSET] = kind;
        }
        for (kind_jobs, job) in game.unit_type_jobs.iter_mut().zip(JOBS_OF_KINDS) {
            kind_jobs.0[0] = job as u8;
        }
        for (record, (nation, population)) in game.colonies.iter_mut().zip(COLONIES) {
            record.0[COLONY_NATION_OFFSET] = nation;
            record.0[COLONY_POPULATION_OFFSET] = population as u8;
        }
        set_header_i16(&mut game, HEADER_COLONY_COUNT_OFFSET, self.colony_count);
        set_header_i16(&mut game, HEADER_UNIT_COUNT_OFFSET, self.unit_count);
        game.current.nation = self.current_nation;
        game.header.0[HEADER_DIFFICULTY_OFFSET] = self.difficulty;
        for nation in 0..EUROPEAN_NATION_COUNT {
            game.nations[nation].0[NATION_FLAGS_OFFSET] = self.nation_flags[nation];
            game.nation_texts[nation].0[NATION_TEXT_CONTROL_OFFSET] = self.controls[nation] as u8;
        }
        game
    }

    fn oracle_input(&self, game: &Game) -> Vec<u8> {
        let mut input = Vec::new();
        input.extend(
            game.units.records[..PEOPLED_UNIT_COUNT]
                .iter()
                .flat_map(|unit| unit.0),
        );
        input.extend(
            game.unit_type_jobs[..UNIT_TYPE_COUNT]
                .iter()
                .map(|kind_jobs| kind_jobs.0[0]),
        );
        input.extend(
            game.colonies[..PEOPLED_COLONY_COUNT]
                .iter()
                .flat_map(|colony| colony.0),
        );
        extend_with_i16s(
            &mut input,
            &[
                self.nation,
                self.colony_count,
                self.unit_count,
                self.current_nation,
                i16::from(self.difficulty),
            ],
        );
        extend_with_i16s(&mut input, &self.nation_flags.map(i16::from));
        extend_with_i16s(&mut input, &self.controls.map(i16::from));
        input
    }
}

/// Each European power, and a number whose low byte is the second's, with no colonies and
/// units, some and all; with colonists waiting on the docks and none; with the flag that
/// makes them cost crosses, every other flag, and none; with each power and a tribe
/// current, played by a person and by the computer; at every level of difficulty.
///
/// Left out: more people than fit sixteen bits when doubled, and a nation past the powers
/// whose colonists wait on the docks, whose flags the port refuses to read.
#[test]
fn europe_religious_threshold_matches_the_original() {
    const WAITING_COLONISTS_COST_CROSSES_FLAG: u8 = 0x40;
    const NATION_WITH_THE_LOW_BYTE_OF_THE_SECOND: i16 = 0x101;
    const COUNTS: [(i16, i16); 3] = [(0, 0), (2, 5), (3, 8)];
    const CURRENT_NATIONS: [i16; 4] = [0, 1, 3, 4];
    const HUMAN: i8 = 0;
    const COMPUTER: i8 = 1;
    const CONTROLS: [[i8; EUROPEAN_NATION_COUNT]; 2] =
        [[HUMAN, HUMAN, HUMAN, HUMAN], [COMPUTER, 2, HUMAN, COMPUTER]];

    let flag_sets = [
        [WAITING_COLONISTS_COST_CROSSES_FLAG; EUROPEAN_NATION_COUNT],
        [!WAITING_COLONISTS_COST_CROSSES_FLAG; EUROPEAN_NATION_COUNT],
        [0; EUROPEAN_NATION_COUNT],
    ];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for units in [UNITS_WITH_SOME_WAITING, UNITS_WITH_NONE_WAITING] {
        let are_none_waiting = units == UNITS_WITH_NONE_WAITING;
        let nation_past_the_powers =
            are_none_waiting.then_some(NATION_WITH_THE_LOW_BYTE_OF_THE_SECOND);
        for nation in (0..EUROPEAN_NATION_COUNT as i16).chain(nation_past_the_powers) {
            for (colony_count, unit_count) in COUNTS {
                for current_nation in CURRENT_NATIONS {
                    for difficulty in 0..=4 {
                        for nation_flags in flag_sets {
                            for controls in CONTROLS {
                                let case = ThresholdCase {
                                    units,
                                    nation,
                                    colony_count,
                                    unit_count,
                                    current_nation,
                                    difficulty,
                                    nation_flags,
                                    controls,
                                };
                                let game = case.game();
                                oracle_input.extend(case.oracle_input(&game));
                                let immigration = europe_religious_threshold(&game, nation);
                                extend_with_i16s(
                                    &mut ported_results,
                                    &[
                                        immigration.crosses_needed,
                                        immigration.crosses_beside_colonies,
                                    ],
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    assert_matches_original("europe_religious_threshold", &oracle_input, &ported_results);
}

/// Keys in rising and falling order, all the same, with repeats and with both signs,
/// sorted over no pairs, a negative number of them, one, some and all.
#[test]
fn sort_pairs_by_key_matches_the_original() {
    const ITEMS: [i8; SORTED_PAIR_COUNT] = [10, 11, 12, 13, 14, 15, 16, 17];
    const KEY_SETS: [[i8; SORTED_PAIR_COUNT]; 5] = [
        [1, 2, 3, 4, 5, 6, 7, 8],
        [8, 7, 6, 5, 4, 3, 2, 1],
        [5; SORTED_PAIR_COUNT],
        [3, 1, 3, 2, 1, 3, 2, 2],
        [0, -1, 127, -128, 5, -1, 0, 100],
    ];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for key_set in KEY_SETS {
        for count in -1..=SORTED_PAIR_COUNT as i16 {
            extend_with_i16s(&mut oracle_input, &[count]);
            oracle_input.extend(ITEMS.map(|item| item as u8));
            oracle_input.extend(key_set.map(|key| key as u8));
            let mut items = ITEMS;
            let mut keys = key_set;
            sort_pairs_by_key(count, &mut items, &mut keys);
            ported_results.extend(items.map(|item| item as u8));
            ported_results.extend(keys.map(|key| key as u8));
        }
    }
    assert_matches_original("sort_pairs_by_key", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "sort_pairs_by_key")]
fn more_pairs_than_the_lists_hold_are_not_sorted() {
    sort_pairs_by_key(3, &mut [0; 2], &mut [0; 3]);
}

/// Matches `oracle/groups/building_lines.c`.
const DOCKS_PURCHASE_PATTERN_SALT: usize = 281;

/// The routine takes nothing: it is run over tables that hold a pattern, so every byte it
/// writes and every byte it leaves shows, and with the shared block there, which it must
/// note as not there.
#[test]
fn init_data_matches_the_original() {
    const UNREAD_CASE: [u8; 1] = [0];

    let mut game = Game::blank();
    for (index, record) in game.buildings.iter_mut().enumerate() {
        for (offset, byte) in record.0.iter_mut().enumerate() {
            *byte = pattern_byte(
                index * BUILDING_RECORD_BYTES + offset,
                LINED_BUILDING_PATTERN_SALT,
            );
        }
    }
    game.site_kinds = std::array::from_fn(|line| pattern_byte(line, SITE_KIND_PATTERN_SALT));
    for (index, purchase) in game.purchases.iter_mut().enumerate() {
        for (offset, byte) in purchase.0.iter_mut().enumerate() {
            *byte = pattern_byte(
                index * PURCHASE_RECORD_BYTES + offset,
                DOCKS_PURCHASE_PATTERN_SALT,
            );
        }
    }
    game.seam_block = Some(vec![1]);

    init_data(&mut game);

    let mut ported_results = Vec::new();
    for building in game.buildings {
        ported_results.extend(building.0);
    }
    ported_results.extend(game.site_kinds);
    for purchase in game.purchases {
        ported_results.extend(purchase.0);
    }
    ported_results.push(u8::from(game.seam_block.is_some()));
    assert_matches_original("init_data", &UNREAD_CASE, &ported_results);
}

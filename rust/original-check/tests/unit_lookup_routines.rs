//! The routines that find a unit in the unit table, or answer a question about one, give the
//! same results as the original ones.
//!
//! Both sides start from tables filled with the same position-dependent pattern and then set
//! the bytes a case names, so a read from the wrong byte shows.
//!
//! Left out everywhere: unit kinds of 24 and above, and units outside the unit table. The
//! original reads or writes whatever lies beside its tables for those; the port refuses.
//! What is left out for the sake of 16-bit arithmetic, or because the original never
//! returns, is said beside the cases of the routine concerned.

use colonization_rules::game::Game;
use colonization_rules::map::MapSize;
use colonization_rules::record::Record;
use colonization_rules::unit_lookup::{
    find_cargo, guy_number_of_unit, nth_unit_with_job, set_unit_dest, spot_unit, unit_icon,
    unit_is_active,
};
use original_check::{
    assert_matches_original, pattern_byte, NATION_PATTERN_SALT, TRIBE_PATTERN_SALT,
    UNIT_PATTERN_SALT,
};

const UNIT_TYPE_PATTERN_SALT: usize = 149;

const UNIT_X_OFFSET: usize = 0;
const UNIT_Y_OFFSET: usize = 1;
const UNIT_KIND_OFFSET: usize = 2;
const UNIT_OWNER_AND_FLAGS_OFFSET: usize = 3;
const UNIT_CONDITION_FLAGS_OFFSET: usize = 4;
const UNIT_MOVES_USED_OFFSET: usize = 5;
const UNIT_ORDERS_OFFSET: usize = 8;
const UNIT_CARGO_COUNT_OFFSET: usize = 12;
const UNIT_CARGO_OFFSET: usize = 13;
const UNIT_CARGO_AMOUNTS_OFFSET: usize = 16;
const UNIT_SPECIALTY_OFFSET: usize = 23;
const UNIT_BELOW_OFFSET: usize = 26;
const UNIT_TYPE_ICON_OFFSET: usize = 2;
const UNIT_TYPE_MOVES_OFFSET: usize = 4;
const NATION_FATHER_BITS_OFFSET: usize = 7;
const COLONY_POPULATION_OFFSET: usize = 31;
const HEADER_TURN_NATION_OFFSET: usize = 20;
const HEADER_UNIT_COUNT_OFFSET: usize = 28;

const UNIT_KIND_COUNT: usize = 24;
const ARTILLERY_KIND: u8 = 11;
const FIRST_SHIP_KIND: u8 = 13;
const LAST_UNIT_KIND: u8 = 23;
const UNIT_TABLE_CAPACITY: usize = 301;

fn fill_with_pattern<R: Record + AsMut<[u8]>>(table: &mut [R], salt: usize) {
    for (record_index, record) in table.iter_mut().enumerate() {
        for (offset, byte) in record.as_mut().iter_mut().enumerate() {
            *byte = pattern_byte(record_index * R::BYTE_COUNT + offset, salt);
        }
    }
}

fn game_with_patterned_tables() -> Game {
    let mut game = Game::blank();
    fill_with_pattern(&mut game.units.records, UNIT_PATTERN_SALT);
    fill_with_pattern(&mut game.nations, NATION_PATTERN_SALT);
    fill_with_pattern(&mut game.tribes, TRIBE_PATTERN_SALT);
    fill_with_pattern(&mut game.unit_types, UNIT_TYPE_PATTERN_SALT);
    game
}

fn extend_with_i16s(bytes: &mut Vec<u8>, values: &[i16]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

/// Spreads cases over the unit table, leaving `records_kept_clear` records at its end unused.
fn unit_index_for_case(case_number: usize, records_kept_clear: usize) -> i16 {
    (case_number % (UNIT_TABLE_CAPACITY - records_kept_clear)) as i16
}

/// Compares the original `routine` with the port over `cases`, each of which gives its bytes
/// for the oracle and, from the patterned game, the port's result bytes.
fn assert_cases_match<Case>(
    routine: &str,
    cases: &[Case],
    oracle_input_of: impl Fn(&Case) -> Vec<u8>,
    ported_result_of: impl Fn(&Case, &Game) -> Vec<u8>,
) {
    let patterned_game = game_with_patterned_tables();
    let oracle_input: Vec<u8> = cases.iter().flat_map(oracle_input_of).collect();
    let ported_results: Vec<u8> = cases
        .iter()
        .flat_map(|case| ported_result_of(case, &patterned_game))
        .collect();
    assert_matches_original(routine, &oracle_input, &ported_results);
}

struct UnitIconCase {
    unit_index: i16,
    kind: u8,
    specialty: u8,
    condition_flags: u8,
    icon_of_kind: u8,
}

impl UnitIconCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut input = self.unit_index.to_le_bytes().to_vec();
        input.extend([
            self.kind,
            self.specialty,
            self.condition_flags,
            self.icon_of_kind,
        ]);
        input
    }

    fn ported_result(&self, patterned_game: &Game) -> Vec<u8> {
        let mut game = patterned_game.clone();
        let unit = &mut game.units.records[self.unit_index as usize].0;
        unit[UNIT_KIND_OFFSET] = self.kind;
        unit[UNIT_SPECIALTY_OFFSET] = self.specialty;
        unit[UNIT_CONDITION_FLAGS_OFFSET] = self.condition_flags;
        game.unit_types[self.kind as usize].0[UNIT_TYPE_ICON_OFFSET] = self.icon_of_kind;

        unit_icon(&game, self.unit_index).to_le_bytes().to_vec()
    }
}

/// Every kind with every speciality byte, with the weakened bit alone, every other bit, all
/// and none, and two icons for the kind, one of them above 127.
fn unit_icon_cases() -> Vec<UnitIconCase> {
    const CONDITION_FLAGS: [u8; 4] = [0, 0x80, 0x7f, 0xff];
    const ICONS_OF_KIND: [u8; 2] = [0x21, 0xe7];

    let mut cases = Vec::new();
    for kind in 0..UNIT_KIND_COUNT as u8 {
        for specialty in 0..=u8::MAX {
            for condition_flags in CONDITION_FLAGS {
                for icon_of_kind in ICONS_OF_KIND {
                    cases.push(UnitIconCase {
                        unit_index: unit_index_for_case(cases.len(), 0),
                        kind,
                        specialty,
                        condition_flags,
                        icon_of_kind,
                    });
                }
            }
        }
    }
    cases
}

#[test]
fn unit_icon_matches_the_original() {
    assert_cases_match(
        "UnitIcon",
        &unit_icon_cases(),
        UnitIconCase::oracle_input,
        UnitIconCase::ported_result,
    );
}

const CHAINED_UNIT_COUNT: usize = 8;

/// The units on the colony routines' square: which unit is below each of the first eight,
/// and which is on top.
#[derive(Clone, Copy)]
struct Chain {
    units_below: [i16; CHAINED_UNIT_COUNT],
    first_unit: i16,
    /// The units of the chain when it loops back on itself; empty when it ends.
    units_in_loop: &'static [i16],
}

const CHAINS: [Chain; 9] = [
    Chain {
        units_below: [-1; CHAINED_UNIT_COUNT],
        first_unit: -1,
        units_in_loop: &[],
    },
    Chain {
        units_below: [1, 2, 3, 4, 5, 6, 7, -1],
        first_unit: i16::MIN,
        units_in_loop: &[],
    },
    Chain {
        units_below: [1, 2, 3, 4, 5, 6, 7, -1],
        first_unit: 0,
        units_in_loop: &[],
    },
    Chain {
        units_below: [1, 2, 3, 4, 5, 6, 7, -1],
        first_unit: 5,
        units_in_loop: &[],
    },
    Chain {
        units_below: [5, 0, 4, 6, -1, -7, 0, 3],
        first_unit: 7,
        units_in_loop: &[],
    },
    Chain {
        units_below: [-1, -1, -1, -1, -1, -1, i16::MIN, -1],
        first_unit: 6,
        units_in_loop: &[],
    },
    Chain {
        units_below: [1, 0, -1, -1, -1, -1, -1, -1],
        first_unit: 0,
        units_in_loop: &[0, 1],
    },
    Chain {
        units_below: [-1, -1, 4, 3, 2, -1, -1, 3],
        first_unit: 7,
        units_in_loop: &[3],
    },
    Chain {
        units_below: [3, -1, -1, 6, -1, -1, 2, -1],
        first_unit: 0,
        units_in_loop: &[],
    },
];

const KINDS_OF_CHAINED_UNITS: [[u8; CHAINED_UNIT_COUNT]; 3] = [
    [0, 1, 2, 3, 4, 5, 6, 7],
    [13, 0, 0, 14, LAST_UNIT_KIND, 0, 12, 1],
    [9, 9, 10, 10, 9, 10, 9, 10],
];

/// Job bytes for every kind: all colonists; none; odd kinds; and a mix with the largest and
/// smallest bytes on both sides of zero.
fn job_tables() -> [[u8; UNIT_KIND_COUNT]; 4] {
    let mut odd_kinds_are_colonists = [0xff; UNIT_KIND_COUNT];
    let mut mixed = [0x80; UNIT_KIND_COUNT];
    for kind in 0..UNIT_KIND_COUNT {
        if kind % 2 == 1 {
            odd_kinds_are_colonists[kind] = kind as u8;
        }
        mixed[kind] = [0x00, 0x7f, 0x80, 0xff, 0x01][kind % 5];
    }
    [
        [0; UNIT_KIND_COUNT],
        [0xff; UNIT_KIND_COUNT],
        odd_kinds_are_colonists,
        mixed,
    ]
}

#[derive(Clone, Copy)]
struct ChainCase {
    chain: Chain,
    kinds: [u8; CHAINED_UNIT_COUNT],
    jobs_of_kinds: [u8; UNIT_KIND_COUNT],
}

impl ChainCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut input = Vec::new();
        extend_with_i16s(&mut input, &self.chain.units_below);
        input.extend(self.kinds);
        input.extend(self.jobs_of_kinds);
        extend_with_i16s(&mut input, &[self.chain.first_unit]);
        input
    }

    fn game(&self, patterned_game: &Game) -> Game {
        let mut game = patterned_game.clone();
        for unit_index in 0..CHAINED_UNIT_COUNT {
            let unit = &mut game.units.records[unit_index].0;
            unit[UNIT_BELOW_OFFSET..][..2]
                .copy_from_slice(&self.chain.units_below[unit_index].to_le_bytes());
            unit[UNIT_KIND_OFFSET] = self.kinds[unit_index];
        }
        for (job_record, job) in game.unit_type_jobs.iter_mut().zip(self.jobs_of_kinds) {
            job_record.0[0] = job;
        }
        game.colony_square_first_unit = self.chain.first_unit;
        game
    }

    fn is_colonist(&self, unit_index: i16) -> bool {
        let kind = self.kinds[unit_index as usize];
        (self.jobs_of_kinds[kind as usize] as i8) >= 0
    }

    fn has_colonist_in_loop(&self) -> bool {
        self.chain
            .units_in_loop
            .iter()
            .any(|&unit_index| self.is_colonist(unit_index))
    }
}

fn chain_cases() -> Vec<ChainCase> {
    let mut cases = Vec::new();
    for chain in CHAINS {
        for kinds in KINDS_OF_CHAINED_UNITS {
            for jobs_of_kinds in job_tables() {
                cases.push(ChainCase {
                    chain,
                    kinds,
                    jobs_of_kinds,
                });
            }
        }
    }
    cases
}

struct NthUnitWithJobCase {
    chain_case: ChainCase,
    place: i16,
}

impl NthUnitWithJobCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut input = self.chain_case.oracle_input();
        extend_with_i16s(&mut input, &[self.place]);
        input
    }

    fn ported_result(&self, patterned_game: &Game) -> Vec<u8> {
        let game = self.chain_case.game(patterned_game);
        nth_unit_with_job(&game, self.place).to_le_bytes().to_vec()
    }
}

/// Every chain, with places before the first colonist, at each colonist and past the last.
///
/// Left out: a chain that loops with no colonist in the loop, which the original never
/// leaves; and a negative place in a chain that loops with a colonist in it, which the 1995
/// program reaches when its 16-bit count wraps and the oracle, counting in 32 bits, does not
/// reach in any reasonable time. A looping chain with a colonist in it is asked for places
/// well past its length, which both sides reach by going round.
fn nth_unit_with_job_cases() -> Vec<NthUnitWithJobCase> {
    const PLACES: [i16; 17] = [
        i16::MIN,
        -3,
        -1,
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        21,
        22,
        1000,
        i16::MAX,
    ];

    let mut cases = Vec::new();
    for chain_case in chain_cases() {
        let chain_loops = !chain_case.chain.units_in_loop.is_empty();
        if chain_loops && !chain_case.has_colonist_in_loop() {
            continue;
        }
        for place in PLACES {
            if chain_loops && place < 0 {
                continue;
            }
            cases.push(NthUnitWithJobCase { chain_case, place });
        }
    }
    cases
}

#[test]
fn nth_unit_with_job_matches_the_original() {
    assert_cases_match(
        "nth_unit_with_job",
        &nth_unit_with_job_cases(),
        NthUnitWithJobCase::oracle_input,
        NthUnitWithJobCase::ported_result,
    );
}

struct GuyNumberOfUnitCase {
    chain_case: ChainCase,
    unit_index: i16,
    colony_record: i16,
    population: i8,
}

impl GuyNumberOfUnitCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut input = self.chain_case.oracle_input();
        extend_with_i16s(&mut input, &[self.unit_index, self.colony_record]);
        input.push(self.population as u8);
        input
    }

    fn ported_result(&self, patterned_game: &Game) -> Vec<u8> {
        let mut game = self.chain_case.game(patterned_game);
        game.current.colony_record = self.colony_record as usize;
        game.colonies[self.colony_record as usize].0[COLONY_POPULATION_OFFSET] =
            self.population as u8;

        guy_number_of_unit(&game, self.unit_index)
            .to_le_bytes()
            .to_vec()
    }
}

/// Every chain, asked about each of its units, units that are not in it and numbers that are
/// no unit's, with populations that give numbers on both sides of zero.
///
/// Left out: in a chain that loops, any unit but a colonist in the loop. The original stops
/// only at a number of zero or more, so it never leaves such a search. For a colonist in the
/// loop with a negative population it goes round until the number reaches zero, and those
/// cases are here.
fn guy_number_of_unit_cases() -> Vec<GuyNumberOfUnitCase> {
    const UNITS_ASKED_ABOUT: [i16; 13] = [i16::MIN, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 300];
    const POPULATIONS: [i8; 8] = [0, 1, 5, 127, -1, -3, -9, -128];
    const COLONY_RECORDS: [i16; 3] = [0, 3, 47];

    let mut cases = Vec::new();
    for chain_case in chain_cases() {
        let chain_loops = !chain_case.chain.units_in_loop.is_empty();
        for unit_index in UNITS_ASKED_ABOUT {
            let is_colonist_in_loop = chain_case.chain.units_in_loop.contains(&unit_index)
                && chain_case.is_colonist(unit_index);
            if chain_loops && !is_colonist_in_loop {
                continue;
            }
            for population in POPULATIONS {
                cases.push(GuyNumberOfUnitCase {
                    chain_case,
                    unit_index,
                    colony_record: COLONY_RECORDS[cases.len() % COLONY_RECORDS.len()],
                    population,
                });
            }
        }
    }
    cases
}

#[test]
fn guy_number_of_unit_matches_the_original() {
    assert_cases_match(
        "guy_number_of_unit",
        &guy_number_of_unit_cases(),
        GuyNumberOfUnitCase::oracle_input,
        GuyNumberOfUnitCase::ported_result,
    );
}

const NO_FATHERS: [u8; 4] = [0; 4];
const ONLY_MAGELLAN: [u8; 4] = [0x20, 0, 0, 0];

#[derive(Clone, Copy)]
struct UnitIsActiveCase {
    unit_count: i16,
    turn_nation: i16,
    map_size: MapSize,
    unit_index: i16,
    x: u8,
    y: u8,
    kind: u8,
    owner_and_flags: u8,
    condition_flags: u8,
    moves_used: u8,
    orders: u8,
    moves_of_kind: u8,
    fathers: [u8; 4],
}

impl UnitIsActiveCase {
    /// A unit that is active, which the tests then vary.
    const ACTIVE: UnitIsActiveCase = UnitIsActiveCase {
        unit_count: 120,
        turn_nation: 2,
        map_size: MapSize {
            width: 58,
            height: 72,
        },
        unit_index: 0,
        x: 30,
        y: 30,
        kind: 0,
        owner_and_flags: 0x02,
        condition_flags: 0,
        moves_used: 0,
        orders: 0,
        moves_of_kind: 3,
        fathers: NO_FATHERS,
    };

    fn is_unit_in_table(&self) -> bool {
        (0..UNIT_TABLE_CAPACITY as i16).contains(&self.unit_index)
    }

    fn oracle_input(&self) -> Vec<u8> {
        let mut input = Vec::new();
        extend_with_i16s(
            &mut input,
            &[
                self.unit_count,
                self.turn_nation,
                self.map_size.width,
                self.map_size.height,
                self.unit_index,
            ],
        );
        input.extend([
            self.x,
            self.y,
            self.kind,
            self.owner_and_flags,
            self.condition_flags,
            self.moves_used,
            self.orders,
            self.moves_of_kind,
        ]);
        input.extend(self.fathers);
        input
    }

    fn ported_result(&self, patterned_game: &Game) -> Vec<u8> {
        let mut game = patterned_game.clone();
        game.header.0[HEADER_UNIT_COUNT_OFFSET..][..2]
            .copy_from_slice(&self.unit_count.to_le_bytes());
        game.header.0[HEADER_TURN_NATION_OFFSET..][..2]
            .copy_from_slice(&self.turn_nation.to_le_bytes());
        game.map_size = self.map_size;
        if self.is_unit_in_table() {
            let unit = &mut game.units.records[self.unit_index as usize].0;
            unit[UNIT_X_OFFSET] = self.x;
            unit[UNIT_Y_OFFSET] = self.y;
            unit[UNIT_KIND_OFFSET] = self.kind;
            unit[UNIT_OWNER_AND_FLAGS_OFFSET] = self.owner_and_flags;
            unit[UNIT_CONDITION_FLAGS_OFFSET] = self.condition_flags;
            unit[UNIT_MOVES_USED_OFFSET] = self.moves_used;
            unit[UNIT_ORDERS_OFFSET] = self.orders;
            game.unit_types[self.kind as usize].0[UNIT_TYPE_MOVES_OFFSET] = self.moves_of_kind;
        }
        for nation in &mut game.nations {
            nation.0[NATION_FATHER_BITS_OFFSET..][..4].copy_from_slice(&self.fathers);
        }

        vec![u8::from(unit_is_active(&game, self.unit_index))]
    }
}

/// A unit that exists and is on the map, with every combination of what decides the rest:
/// whose turn it is against the owner byte, the orders, the weakened bit against the kind,
/// and the moves used against the allowance, with and without Magellan's extra move.
fn unit_is_active_decision_cases() -> Vec<UnitIsActiveCase> {
    /// Nations whose low byte is and is not an owner, and ones no owner's four bits can equal.
    const TURN_NATIONS: [i16; 6] = [0, 3, 0x103, 15, 0x10f, -1];
    const OWNER_AND_FLAGS_BYTES: [u8; 5] = [0x00, 0x03, 0xf3, 0x0f, 0x13];
    /// Sentry and fortified, their neighbours, and the largest byte.
    const ORDERS: [u8; 7] = [0, 1, 2, 5, 6, 7, 255];
    const CONDITION_FLAGS: [u8; 4] = [0, 0x80, 0x7f, 0xff];
    const KINDS: [u8; 4] = [0, ARTILLERY_KIND, FIRST_SHIP_KIND, LAST_UNIT_KIND];
    /// The allowance of the kind, then the moves used. The pairs with 253 are where a ship's
    /// extra move no longer fits the byte.
    const ALLOWANCES_AND_MOVES_USED: [(u8, u8); 9] = [
        (0, 0),
        (1, 0),
        (3, 3),
        (3, 2),
        (3, 5),
        (254, 255),
        (255, 254),
        (253, 0),
        (253, 255),
    ];
    const FATHERS: [[u8; 4]; 2] = [NO_FATHERS, ONLY_MAGELLAN];

    let mut cases = Vec::new();
    for turn_nation in TURN_NATIONS {
        for owner_and_flags in OWNER_AND_FLAGS_BYTES {
            for orders in ORDERS {
                for condition_flags in CONDITION_FLAGS {
                    for kind in KINDS {
                        for (moves_of_kind, moves_used) in ALLOWANCES_AND_MOVES_USED {
                            for fathers in FATHERS {
                                cases.push(UnitIsActiveCase {
                                    turn_nation,
                                    unit_index: unit_index_for_case(cases.len(), 0),
                                    kind,
                                    owner_and_flags,
                                    condition_flags,
                                    moves_used,
                                    orders,
                                    moves_of_kind,
                                    fathers,
                                    ..UnitIsActiveCase::ACTIVE
                                });
                            }
                        }
                    }
                }
            }
        }
    }
    cases
}

/// A unit that is otherwise active, and one that has used its moves, with unit numbers on
/// both sides of each end of the live units and squares on both sides of each map edge.
fn unit_is_active_existence_cases() -> Vec<UnitIsActiveCase> {
    /// The unit count, then the unit.
    const COUNTS_AND_UNITS: [(i16, i16); 14] = [
        (10, i16::MIN),
        (10, -1),
        (10, 0),
        (10, 9),
        (10, 10),
        (10, 11),
        (0, 0),
        (1, 0),
        (-5, 0),
        (300, 299),
        (300, 300),
        (301, 300),
        (i16::MAX, 300),
        (i16::MAX, i16::MAX),
    ];
    const MAP_SIZES: [MapSize; 3] = [
        MapSize {
            width: 58,
            height: 72,
        },
        MapSize {
            width: 3,
            height: 3,
        },
        MapSize {
            width: 0,
            height: 0,
        },
    ];
    const COLUMNS: [u8; 8] = [0, 1, 2, 3, 56, 57, 58, 255];
    const ROWS: [u8; 8] = [0, 1, 2, 3, 70, 71, 72, 255];
    const MOVES_USED: [u8; 2] = [0, 3];

    let mut cases = Vec::new();
    for (unit_count, unit_index) in COUNTS_AND_UNITS {
        for map_size in MAP_SIZES {
            for x in COLUMNS {
                for y in ROWS {
                    for moves_used in MOVES_USED {
                        cases.push(UnitIsActiveCase {
                            unit_count,
                            map_size,
                            unit_index,
                            x,
                            y,
                            moves_used,
                            ..UnitIsActiveCase::ACTIVE
                        });
                    }
                }
            }
        }
    }
    cases
}

#[test]
fn unit_is_active_matches_the_original() {
    let mut cases = unit_is_active_decision_cases();
    cases.extend(unit_is_active_existence_cases());
    assert_cases_match(
        "unit_is_active",
        &cases,
        UnitIsActiveCase::oracle_input,
        UnitIsActiveCase::ported_result,
    );
}

struct SetUnitDestCase {
    unit_index: i16,
    destination: i16,
    specialty_before: u8,
}

impl SetUnitDestCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut input = Vec::new();
        extend_with_i16s(&mut input, &[self.unit_index, self.destination]);
        input.push(self.specialty_before);
        input
    }

    fn ported_result(&self, patterned_game: &Game) -> Vec<u8> {
        let mut units = patterned_game.units.clone();
        units.records[self.unit_index as usize].0[UNIT_SPECIALTY_OFFSET] = self.specialty_before;

        set_unit_dest(&mut units, self.unit_index, self.destination);

        units.records[self.unit_index as usize].0.to_vec()
    }
}

/// Every byte the unit can hold beforehand, with every number that fits the four bits and
/// numbers that do not, negative ones among them. Nothing is left out for 16-bit arithmetic:
/// only the low four bits of the number reach the byte at either width.
fn set_unit_dest_cases() -> Vec<SetUnitDestCase> {
    let mut destinations: Vec<i16> = (-20..=40).collect();
    destinations.extend([i16::MIN, i16::MAX, 0x100, 0x7ff, 0xff5, -0x1000]);

    let mut cases = Vec::new();
    for specialty_before in 0..=u8::MAX {
        for &destination in &destinations {
            cases.push(SetUnitDestCase {
                unit_index: unit_index_for_case(cases.len(), 0),
                destination,
                specialty_before,
            });
        }
    }
    cases
}

#[test]
fn set_unit_dest_matches_the_original() {
    assert_cases_match(
        "set_unit_dest",
        &set_unit_dest_cases(),
        SetUnitDestCase::oracle_input,
        SetUnitDestCase::ported_result,
    );
}

struct SpotUnitCase {
    unit_index: i16,
    nation: i16,
    owner_and_flags_before: u8,
}

impl SpotUnitCase {
    /// The unit whose record both sides report: unit 0 stands in for a negative number, which
    /// must leave it as it was.
    fn unit_reported(&self) -> usize {
        self.unit_index.max(0) as usize
    }

    fn oracle_input(&self) -> Vec<u8> {
        let mut input = Vec::new();
        extend_with_i16s(&mut input, &[self.unit_index, self.nation]);
        input.push(self.owner_and_flags_before);
        input
    }

    fn ported_result(&self, patterned_game: &Game) -> Vec<u8> {
        let mut units = patterned_game.units.clone();
        units.records[self.unit_reported()].0[UNIT_OWNER_AND_FLAGS_OFFSET] =
            self.owner_and_flags_before;

        spot_unit(&mut units, self.unit_index, self.nation);

        units.records[self.unit_reported()].0.to_vec()
    }
}

/// Units at both ends of the table and negative numbers, with flag bytes that have each
/// nation's bit set and clear, and every nation number from well below zero to past 64.
///
/// No nation number is left out. The original shifts 0x10 left by the number and keeps the
/// low byte. The 1995 program does that in a 16-bit register and the oracle in a 32-bit one,
/// but the processor uses the low five bits of the count for both, and the low byte of the
/// two results is then the same. That the 1995 code shifts by the count register, and so
/// treats counts of 32 and more this way, is assumed here as it is for `boycott`; the oracle
/// shows only what its own compiler does with such a count.
fn spot_unit_cases() -> Vec<SpotUnitCase> {
    const UNITS: [i16; 7] = [i16::MIN, -300, -1, 0, 1, 150, 300];
    const OWNER_AND_FLAGS_BYTES: [u8; 10] =
        [0x00, 0x0f, 0x10, 0x20, 0x40, 0x80, 0xf0, 0xff, 0x53, 0xa7];

    let mut nations: Vec<i16> = (-40..=70).collect();
    nations.extend([i16::MIN, i16::MAX, 0x100, 0x101, 0x7e3]);

    let mut cases = Vec::new();
    for unit_index in UNITS {
        for owner_and_flags_before in OWNER_AND_FLAGS_BYTES {
            for &nation in &nations {
                cases.push(SpotUnitCase {
                    unit_index,
                    nation,
                    owner_and_flags_before,
                });
            }
        }
    }
    cases
}

#[test]
fn spot_unit_matches_the_original() {
    assert_cases_match(
        "spot_unit",
        &spot_unit_cases(),
        SpotUnitCase::oracle_input,
        SpotUnitCase::ported_result,
    );
}

struct FindCargoCase {
    unit_index: i16,
    goods: i16,
    amount_left_before: i16,
    cargo_count: u8,
    cargo: [u8; 3],
    amounts: [u8; 6],
}

impl FindCargoCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut input = Vec::new();
        extend_with_i16s(
            &mut input,
            &[self.unit_index, self.goods, self.amount_left_before],
        );
        input.push(self.cargo_count);
        input.extend(self.cargo);
        input.extend(self.amounts);
        input
    }

    fn ported_result(&self, patterned_game: &Game) -> Vec<u8> {
        let mut game = patterned_game.clone();
        let unit = &mut game.units.records[self.unit_index as usize].0;
        unit[UNIT_CARGO_COUNT_OFFSET] = self.cargo_count;
        unit[UNIT_CARGO_OFFSET..][..3].copy_from_slice(&self.cargo);
        unit[UNIT_CARGO_AMOUNTS_OFFSET..][..6].copy_from_slice(&self.amounts);
        game.found_cargo_amount = self.amount_left_before;

        let slot = find_cargo(&mut game, self.unit_index, self.goods);

        let mut result = Vec::new();
        extend_with_i16s(&mut result, &[slot, game.found_cargo_amount]);
        result
    }
}

/// With a cargo count of 255 the original looks through 255 slots and reads up to this many
/// records past the unit's own; units that close to the end of the table are left out.
const RECORDS_A_FULL_SEARCH_CROSSES: usize = 10;

/// Units with no cargo, some, a full hold, and counts above the six slots a record has,
/// which make the original search the records that follow; every goods, no goods and one
/// past the last; goods held once, twice and not at all.
fn find_cargo_cases() -> Vec<FindCargoCase> {
    const CARGO_COUNTS: [u8; 9] = [0, 1, 2, 3, 5, 6, 7, 12, 255];
    const CARGO_BYTES: [[u8; 3]; 4] = [
        [0x33, 0x33, 0x33],
        [0x30, 0x03, 0xf3],
        [0x21, 0x43, 0x65],
        [0xba, 0xdc, 0xfe],
    ];
    const AMOUNTS: [[u8; 6]; 2] = [[11, 22, 33, 44, 55, 66], [100, 0, 255, 1, 99, 128]];
    const GOODS: std::ops::RangeInclusive<i16> = -1..=16;
    const AMOUNTS_LEFT_BEFORE: [i16; 2] = [0, -1234];

    let mut cases = Vec::new();
    for cargo_count in CARGO_COUNTS {
        for cargo in CARGO_BYTES {
            for amounts in AMOUNTS {
                for goods in GOODS {
                    for amount_left_before in AMOUNTS_LEFT_BEFORE {
                        cases.push(FindCargoCase {
                            unit_index: unit_index_for_case(
                                cases.len(),
                                RECORDS_A_FULL_SEARCH_CROSSES,
                            ),
                            goods,
                            amount_left_before,
                            cargo_count,
                            cargo,
                            amounts,
                        });
                    }
                }
            }
        }
    }
    cases
}

#[test]
fn find_cargo_matches_the_original() {
    assert_cases_match(
        "find_cargo",
        &find_cargo_cases(),
        FindCargoCase::oracle_input,
        FindCargoCase::ported_result,
    );
}

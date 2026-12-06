//! The routines about the current colony's buildings and people, what a unit carries and
//! where it is bound, the units on a square, and the kind of unit a nation fields give the
//! same results as the original ones.

use colonization_rules::arithmetic::swap;
use colonization_rules::army::type_of_army;
use colonization_rules::cargo::{set_cargo, set_cargo_amount};
use colonization_rules::colony::COLONY_RECORD_BYTES;
use colonization_rules::colony_facts::{
    base_building, building_of_job, has_building, BUILDING_COUNT, BUILDING_JOB_COUNT,
};
use colonization_rules::colony_people::{get_job, get_specialty, set_specialty};
use colonization_rules::game::Game;
use colonization_rules::nation::NationControl;
use colonization_rules::route::set_unit_route;
use colonization_rules::sighting::spot_stack;
use colonization_rules::unit::{Unit, UnitKind, UNIT_RECORD_BYTES};
use colonization_rules::unit_chain::{any_ship_in_stack, nth_unit_with_job};
use colonization_rules::unit_table::UnitTable;
use original_check::{assert_matches_original, pattern_byte};

/// These match `oracle/groups/colony_people.c`.
const PATTERNED_COLONY_COUNT: usize = 4;
const COLONY_PEOPLE_PATTERN_SALT: usize = 89;
const UNIT_TYPE_JOB_PATTERN_SALT: usize = 211;
const CHAINED_UNIT_COUNT: usize = 8;
const UNIT_PEOPLE_PATTERN_SALT: usize = 97;

const COLONY_POPULATION_OFFSET: usize = 31;
const COLONY_BUILDING_BITS_OFFSET: usize = 132;
const BUILDING_LESSER_BUILDING_OFFSET: usize = 3;
const UNIT_FLAGS_OFFSET: usize = 3;
const GAME_FLAGS_OFFSET: usize = 2;
const BITS_PER_BYTE: usize = 8;

const NO_UNIT: i16 = -1;
const EVERY_BYTE: std::ops::RangeInclusive<i16> = 0..=255;
const NUMBERS_AT_THE_EDGES: [i16; 7] = [i16::MIN, -256, 255, 256, 4095, 4096, i16::MAX];

fn extend_with_i16s(bytes: &mut Vec<u8>, values: &[i16]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

fn game_with_patterned_colonies() -> Game {
    let mut game = Game::blank();
    for (colony, record) in game.colonies[..PATTERNED_COLONY_COUNT]
        .iter_mut()
        .enumerate()
    {
        for (offset, byte) in record.0.iter_mut().enumerate() {
            let position = colony * COLONY_RECORD_BYTES + offset;
            *byte = pattern_byte(position, COLONY_PEOPLE_PATTERN_SALT);
        }
    }
    game
}

/// Each colony number the game may have been asked for with every building number whose bit
/// lies inside the patterned records, and negative ones.
///
/// Left out: building numbers whose bit lies past the patterned records.
#[test]
fn has_building_matches_the_original() {
    let mut game = game_with_patterned_colonies();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for colony in 0..PATTERNED_COLONY_COUNT {
        let bytes_from_building_bits =
            (PATTERNED_COLONY_COUNT - colony) * COLONY_RECORD_BYTES - COLONY_BUILDING_BITS_OFFSET;
        let buildings_inside = (bytes_from_building_bits * BITS_PER_BYTE) as i16;
        game.current.colony_requested = colony as i16;
        for building in (-3..buildings_inside).chain([i16::MIN]) {
            extend_with_i16s(&mut oracle_input, &[colony as i16, building]);
            extend_with_i16s(&mut ported_results, &[has_building(&game, building)]);
        }
    }
    assert_matches_original("has_building", &oracle_input, &ported_results);
}

/// For each building, the building it is built up from.
type LesserBuildings = [i8; BUILDING_COUNT as usize];

/// Lines of three buildings, no lines at all, one line through every building, and lines of
/// two whose first buildings are marked by the most negative byte.
fn lesser_building_arrangements() -> [LesserBuildings; 4] {
    let in_lines_of = |line_length: usize, first_building_mark: i8| {
        std::array::from_fn(|building| {
            if building % line_length == 0 {
                first_building_mark
            } else {
                building as i8 - 1
            }
        })
    };
    [
        in_lines_of(3, -1),
        [-1; BUILDING_COUNT as usize],
        in_lines_of(BUILDING_COUNT as usize, -1),
        in_lines_of(2, i8::MIN),
    ]
}

/// Every building of each arrangement, and negative numbers, which come back unchanged.
///
/// Left out: numbers past the buildings, which read past their table, and arrangements in
/// which a building leads back to itself, which neither program leaves.
#[test]
fn base_building_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for lesser_buildings in lesser_building_arrangements() {
        let mut game = Game::blank();
        for (building, lesser_building) in game.buildings.iter_mut().zip(lesser_buildings) {
            building.0[BUILDING_LESSER_BUILDING_OFFSET] = lesser_building as u8;
        }
        for building in (-5..BUILDING_COUNT).chain([i16::MIN]) {
            oracle_input.extend(lesser_buildings.map(|lesser_building| lesser_building as u8));
            extend_with_i16s(&mut oracle_input, &[building]);
            extend_with_i16s(&mut ported_results, &[base_building(&game, building)]);
        }
    }
    assert_matches_original("base_building", &oracle_input, &ported_results);
}

/// Every job worked in a building with every byte its table entry can hold, and jobs past
/// them.
///
/// Left out: negative jobs, which read before the table and which the port refuses.
#[test]
fn building_of_job_matches_the_original() {
    const JOBS_PAST_THE_TABLE: [i16; 4] = [19, 20, 255, i16::MAX];
    const UNUSED_TABLE_BYTE: i16 = 0;

    let mut game = Game::blank();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for job in 0..BUILDING_JOB_COUNT {
        for table_byte in EVERY_BYTE {
            extend_with_i16s(&mut oracle_input, &[job, table_byte]);
            game.building_of_job[job as usize] = table_byte as u8;
            let building = building_of_job(&game.building_of_job, job);
            extend_with_i16s(&mut ported_results, &[building]);
        }
    }
    for job in JOBS_PAST_THE_TABLE {
        extend_with_i16s(&mut oracle_input, &[job, UNUSED_TABLE_BYTE]);
        let building = building_of_job(&game.building_of_job, job);
        extend_with_i16s(&mut ported_results, &[building]);
    }
    assert_matches_original("building_of_job", &oracle_input, &ported_results);
}

/// For each chained unit, the unit below it and its kind. Under the pattern the oracle
/// gives the kinds' jobs, kinds 2 to 5 and 10 are colonists and kinds 0, 1 and 6 to 9 are
/// not.
type SquareUnits = [(i16, u8); CHAINED_UNIT_COUNT];

const SQUARES: [SquareUnits; 3] = [
    [
        (1, 2),
        (2, 3),
        (3, 4),
        (4, 5),
        (5, 10),
        (6, 2),
        (7, 3),
        (NO_UNIT, 4),
    ],
    [
        (4, 2),
        (NO_UNIT, 0),
        (6, 3),
        (0, 1),
        (2, 6),
        (3, 4),
        (7, 7),
        (1, 5),
    ],
    [
        (1, 0),
        (2, 1),
        (3, 6),
        (4, 7),
        (5, 8),
        (6, 9),
        (7, 0),
        (NO_UNIT, 1),
    ],
];

/// The colony and its square as a case about one of the colony's people sets them up.
#[derive(Clone, Copy)]
struct PeopleCase {
    population: i8,
    first_unit: i16,
    square_units: SquareUnits,
}

impl PeopleCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut input = Vec::new();
        extend_with_i16s(&mut input, &[i16::from(self.population), self.first_unit]);
        for (unit_below, kind) in self.square_units {
            extend_with_i16s(&mut input, &[unit_below, i16::from(kind)]);
        }
        input
    }

    fn game(&self) -> Game {
        let mut game = game_with_patterned_colonies();
        game.colonies[0].0[COLONY_POPULATION_OFFSET] = self.population as u8;
        game.current.colony_record = 0;
        game.colony_square_first_unit = self.first_unit;
        let chained_units = game.units.records[..CHAINED_UNIT_COUNT].iter_mut();
        for (index, (unit, (unit_below, kind))) in chained_units.zip(self.square_units).enumerate()
        {
            for (offset, byte) in unit.0.iter_mut().enumerate() {
                *byte = pattern_byte(index * UNIT_RECORD_BYTES + offset, UNIT_PEOPLE_PATTERN_SALT);
            }
            unit.set_unit_below(unit_below);
            unit.set_kind(UnitKind(kind));
        }
        for (kind, job) in game.unit_type_jobs.iter_mut().enumerate() {
            job.0[0] = pattern_byte(kind, UNIT_TYPE_JOB_PATTERN_SALT);
        }
        game
    }

    /// Whether the colony has a person of this number: one working inside, negative
    /// numbers included as the original includes them, or a colonist on the square.
    fn has_person(&self, game: &Game, person_number: i16) -> bool {
        let population = i16::from(self.population);
        population > person_number || nth_unit_with_job(game, person_number - population) >= 0
    }
}

/// Colonies of no, few and many people inside and one with a negative population, over
/// squares of all colonists, a mix and none, walked from the top, from the middle and from
/// "no unit".
fn people_cases() -> Vec<PeopleCase> {
    const POPULATIONS: [i8; 5] = [0, 1, 3, 32, -2];
    const FIRST_UNITS: [i16; 3] = [0, 5, NO_UNIT];

    let mut cases = Vec::new();
    for population in POPULATIONS {
        for first_unit in FIRST_UNITS {
            for square_units in SQUARES {
                cases.push(PeopleCase {
                    population,
                    first_unit,
                    square_units,
                });
            }
        }
    }
    cases
}

/// Person numbers from below zero to past everyone a case can have.
const PERSON_NUMBERS: std::ops::RangeInclusive<i16> = -5..=44;

/// Every person each colony has, inside and on its square.
///
/// Left out: person numbers past the colony's people, where the original uses whatever
/// lies before the unit table and the port refuses.
fn assert_person_fact_matches(routine: &str, fact_of: fn(&Game, i16) -> i16) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in people_cases() {
        let game = case.game();
        for person_number in PERSON_NUMBERS {
            if !case.has_person(&game, person_number) {
                continue;
            }
            oracle_input.extend(case.oracle_input());
            extend_with_i16s(&mut oracle_input, &[person_number]);
            extend_with_i16s(&mut ported_results, &[fact_of(&game, person_number)]);
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn get_job_matches_the_original() {
    assert_person_fact_matches("get_job", get_job);
}

#[test]
fn get_specialty_matches_the_original() {
    assert_person_fact_matches("get_specialty", get_specialty);
}

/// Every person each colony has, given specialities on each side of the dragoon's, numbers
/// wider than a byte (one of which has the dragoon's low byte) and a negative one.
///
/// Left out: person numbers past the colony's people, as for the two routines above.
#[test]
fn set_specialty_matches_the_original() {
    const SPECIALTIES: [i16; 9] = [0, 21, 22, 23, 24, 255, 256, 256 + 23, -1];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in people_cases() {
        let patterned_game = case.game();
        for person_number in PERSON_NUMBERS {
            if !case.has_person(&patterned_game, person_number) {
                continue;
            }
            for specialty in SPECIALTIES {
                oracle_input.extend(case.oracle_input());
                extend_with_i16s(&mut oracle_input, &[person_number, specialty]);

                let mut game = patterned_game.clone();
                set_specialty(&mut game, person_number, specialty);
                ported_results.extend(game.colonies[0].0);
                for unit in &game.units.records[..CHAINED_UNIT_COUNT] {
                    ported_results.extend(unit.0);
                }
            }
        }
    }
    assert_matches_original("set_specialty", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "get_job finds no colonist 0 on the colony's square")]
fn a_person_the_colony_does_not_have_is_refused() {
    let mut game = Game::blank();
    game.colony_square_first_unit = NO_UNIT;
    get_job(&game, 0);
}

/// The first unit, one in the middle and the last the table holds.
const UNITS: [i16; 3] = [0, 7, 300];

fn patterned_unit() -> Unit {
    Unit(std::array::from_fn(|offset| {
        pattern_byte(offset, UNIT_PEOPLE_PATTERN_SALT)
    }))
}

fn table_with_patterned_unit(unit_index: i16) -> UnitTable {
    let mut units = UnitTable::empty();
    units.records[unit_index as usize] = patterned_unit();
    units
}

/// Slots of both halves of each cargo byte and on each side of them, with goods inside the
/// half byte, past it, negative and at the 16-bit extremes.
///
/// Nothing is left out for width: the result is the low 16 bits of an OR, the same at 16
/// and at 32 bits.
#[test]
fn set_cargo_matches_the_original() {
    const SLOTS: std::ops::RangeInclusive<i16> = -2..=7;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for unit_index in UNITS {
        for slot in SLOTS {
            for goods in (-1..=16).chain(NUMBERS_AT_THE_EDGES) {
                extend_with_i16s(&mut oracle_input, &[unit_index, slot, goods]);
                let mut units = table_with_patterned_unit(unit_index);
                let combined = set_cargo(&mut units, unit_index, slot, goods);
                extend_with_i16s(&mut ported_results, &[combined]);
                ported_results.extend(units.records[unit_index as usize].0);
            }
        }
    }
    assert_matches_original("set_cargo", &oracle_input, &ported_results);
}

/// Every slot and those on each side of them, with amounts inside a byte, past it and
/// negative.
#[test]
fn set_cargo_amount_matches_the_original() {
    const SLOTS: std::ops::RangeInclusive<i16> = -3..=8;
    const AMOUNTS: [i16; 8] = [0, 1, 100, 255, 256, -1, i16::MIN, i16::MAX];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for unit_index in UNITS {
        for slot in SLOTS {
            for amount in AMOUNTS {
                extend_with_i16s(&mut oracle_input, &[unit_index, slot, amount]);
                let mut units = table_with_patterned_unit(unit_index);
                set_cargo_amount(&mut units, unit_index, slot, amount);
                ported_results.extend(units.records[unit_index as usize].0);
            }
        }
    }
    assert_matches_original("set_cargo_amount", &oracle_input, &ported_results);
}

/// Routes inside the half byte, past it, negative and at the 16-bit extremes.
#[test]
fn set_unit_route_matches_the_original() {
    const UNUSED_ARGUMENT: i16 = 0;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for unit_index in UNITS {
        for route in (-17..=17).chain(NUMBERS_AT_THE_EDGES) {
            extend_with_i16s(&mut oracle_input, &[unit_index, route, UNUSED_ARGUMENT]);
            let mut units = table_with_patterned_unit(unit_index);
            set_unit_route(&mut units, unit_index, route);
            ported_results.extend(units.records[unit_index as usize].0);
        }
    }
    assert_matches_original("set_unit_route", &oracle_input, &ported_results);
}

/// One chained unit as a case about a stack gives it: the unit above, the unit below, its
/// kind and its flags byte.
type StackUnit = (i16, i16, u8, u8);
type Stack = [StackUnit; CHAINED_UNIT_COUNT];

/// One stack of all eight units, two stacks of four, and eight units alone; their kinds
/// are ships at both ends of the ships' range, kinds on each side of it, and land units.
const STACKS: [Stack; 4] = [
    [
        (NO_UNIT, 1, 0, 0x00),
        (0, 2, 12, 0x13),
        (1, 3, 1, 0x20),
        (2, 4, 19, 0x41),
        (3, 5, 4, 0x82),
        (4, 6, 11, 0xf3),
        (5, 7, 13, 0x04),
        (6, NO_UNIT, 0, 0x0b),
    ],
    [
        (NO_UNIT, 1, 0, 0x00),
        (0, 2, 1, 0x13),
        (1, 3, 12, 0x20),
        (2, NO_UNIT, 19, 0x41),
        (NO_UNIT, 5, 4, 0x82),
        (4, 6, 18, 0xf3),
        (5, 7, 0, 0x04),
        (6, NO_UNIT, 2, 0x0b),
    ],
    [
        (NO_UNIT, NO_UNIT, 13, 0x00),
        (NO_UNIT, NO_UNIT, 14, 0x13),
        (NO_UNIT, NO_UNIT, 16, 0x20),
        (NO_UNIT, NO_UNIT, 18, 0x41),
        (NO_UNIT, NO_UNIT, 12, 0x82),
        (NO_UNIT, NO_UNIT, 19, 0xf3),
        (NO_UNIT, NO_UNIT, 0, 0x04),
        (NO_UNIT, NO_UNIT, 23, 0x0b),
    ],
    [
        (1, NO_UNIT, 0, 0x00),
        (2, 0, 3, 0x13),
        (3, 1, 2, 0x20),
        (NO_UNIT, 2, 1, 0x41),
        (5, NO_UNIT, 17, 0x82),
        (6, 4, 0, 0xf3),
        (7, 5, 0, 0x04),
        (NO_UNIT, 6, 0, 0x0b),
    ],
];

fn stack_oracle_input(stack: &Stack) -> Vec<u8> {
    let mut input = Vec::new();
    for (unit_above, unit_below, kind, flags) in stack {
        extend_with_i16s(
            &mut input,
            &[
                *unit_above,
                *unit_below,
                i16::from(*kind),
                i16::from(*flags),
            ],
        );
    }
    input
}

fn table_with_stack(stack: &Stack) -> UnitTable {
    let mut units = UnitTable::empty();
    let chained_units = units.records[..CHAINED_UNIT_COUNT].iter_mut();
    for (index, (unit, (unit_above, unit_below, kind, flags))) in
        chained_units.zip(stack).enumerate()
    {
        for (offset, byte) in unit.0.iter_mut().enumerate() {
            *byte = pattern_byte(index * UNIT_RECORD_BYTES + offset, UNIT_PEOPLE_PATTERN_SALT);
        }
        unit.set_unit_above(*unit_above);
        unit.set_unit_below(*unit_below);
        unit.set_kind(UnitKind(*kind));
        unit.0[UNIT_FLAGS_OFFSET] = *flags;
    }
    units
}

/// The units a stack case may start from: each chained unit and "no unit".
const STACK_STARTS: [i16; 10] = [0, 1, 2, 3, 4, 5, 6, 7, -1, -2];

/// Each stack entered at every unit, for each European power and nations that set no flag.
#[test]
fn spot_stack_matches_the_original() {
    const NATIONS: [i16; 7] = [0, 1, 2, 3, 4, -1, 32];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for stack in STACKS {
        for start in STACK_STARTS {
            for nation in NATIONS {
                oracle_input.extend(stack_oracle_input(&stack));
                extend_with_i16s(&mut oracle_input, &[start, nation]);

                let mut units = table_with_stack(&stack);
                spot_stack(&mut units, start, nation);
                for unit in &units.records[..CHAINED_UNIT_COUNT] {
                    ported_results.extend(unit.0);
                }
            }
        }
    }
    assert_matches_original("spot_stack", &oracle_input, &ported_results);
}

#[test]
fn any_ship_in_stack_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for stack in STACKS {
        let units = table_with_stack(&stack);
        for start in STACK_STARTS {
            oracle_input.extend(stack_oracle_input(&stack));
            extend_with_i16s(&mut oracle_input, &[start]);
            ported_results.push(u8::from(any_ship_in_stack(&units, start)));
        }
    }
    assert_matches_original("any_ship_in_stack", &oracle_input, &ported_results);
}

/// Pairs of numbers of each sign and at the 16-bit extremes, equal pairs among them.
#[test]
fn swap_matches_the_original() {
    const NUMBERS: [i16; 7] = [i16::MIN, -1, 0, 1, 255, 256, i16::MAX];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for first_before in NUMBERS {
        for second_before in NUMBERS {
            extend_with_i16s(&mut oracle_input, &[first_before, second_before]);
            let (mut first, mut second) = (first_before, second_before);
            swap(&mut first, &mut second);
            extend_with_i16s(&mut ported_results, &[first, second]);
        }
    }
    assert_matches_original("swap", &oracle_input, &ported_results);
}

/// Every arm and numbers on each side of them, for each European power under every kind of
/// control, for tribes and beyond, before and after independence.
///
/// Left out: negative nations, which read before the powers' records and which the port
/// refuses.
#[test]
fn type_of_army_matches_the_original() {
    const FLAGS: [i16; 4] = [0, 1, 2, -1];
    const CONTROLS: [[i8; 4]; 4] = [[0, 1, 2, 0], [1, 1, 1, 1], [0, 0, 0, 0], [2, 0, 1, -1]];
    const ARMS: [i16; 10] = [-2, -1, 0, 1, 2, 3, 4, 5, i16::MIN, i16::MAX];
    const NATIONS: [i16; 9] = [0, 1, 2, 3, 4, 5, 11, 12, i16::MAX];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for flags in FLAGS {
        for controls in CONTROLS {
            let mut game = Game::blank();
            game.header.0[GAME_FLAGS_OFFSET..][..2].copy_from_slice(&flags.to_le_bytes());
            for (nation_text, control) in game.nation_texts.iter_mut().zip(controls) {
                nation_text.set_control(NationControl(control));
            }
            for arm in ARMS {
                for nation in NATIONS {
                    extend_with_i16s(&mut oracle_input, &[flags]);
                    extend_with_i16s(&mut oracle_input, &controls.map(i16::from));
                    extend_with_i16s(&mut oracle_input, &[arm, nation]);
                    let kind = type_of_army(&game, arm, nation);
                    extend_with_i16s(&mut ported_results, &[i16::from(kind.0)]);
                }
            }
        }
    }
    assert_matches_original("type_of_army", &oracle_input, &ported_results);
}

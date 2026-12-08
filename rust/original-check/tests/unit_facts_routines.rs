//! The routines that answer a question about one unit, a speciality or a tribe give the same
//! results as the original ones.
//!
//! Both sides start from tables filled with the same position-dependent pattern and then set
//! the bytes a case names, so a read from the wrong byte shows.
//!
//! Left out everywhere: unit kinds of 24 and above. The original reads past its unit-type
//! tables for those and finds whatever lies beside them; the port refuses such a read.
//! Nothing is left out for the sake of 16-bit arithmetic: the largest values these routines
//! work with (a strength of 255 * 8 * 3 / 2, room for 255 * 100) fit 16 bits.

use colonization_rules::colonist::{any_spec, colonist_icon};
use colonization_rules::combat_strength::get_combat;
use colonization_rules::game::Game;
use colonization_rules::game_brains::GameBrains;
use colonization_rules::record::Record;
use colonization_rules::tribe_reach::tribe_radius;
use colonization_rules::unit_facts::{cargo_holds_free, is_colonist, job_of_unit, move_rate};
use colonization_rules::unit_turn::{end_unit_turn, orders_hold, perform_orders_fortify};
use original_check::{
    assert_matches_original, pattern_byte, NATION_PATTERN_SALT, TRIBE_PATTERN_SALT,
    UNIT_PATTERN_SALT,
};

const UNIT_TYPE_PATTERN_SALT: usize = 149;
const UNIT_TYPE_JOB_PATTERN_SALT: usize = 211;

const UNIT_KIND_OFFSET: usize = 2;
const UNIT_OWNER_AND_FLAGS_OFFSET: usize = 3;
const UNIT_CONDITION_FLAGS_OFFSET: usize = 4;
const UNIT_CARGO_COUNT_OFFSET: usize = 12;
const UNIT_CARGO_OFFSET: usize = 13;
const UNIT_CARGO_AMOUNTS_OFFSET: usize = 16;
const UNIT_SPECIALTY_OFFSET: usize = 23;
const NATION_FATHER_BITS_OFFSET: usize = 7;
const UNIT_TYPE_STATISTICS_OFFSET: usize = 4;
const TRIBE_LEVEL_OFFSET: usize = 2;

const UNIT_KIND_COUNT: u8 = 24;
const FIRST_SHIP_KIND: u8 = 13;
const SOLDIERS_KIND: u8 = 1;
const DRAGOONS_KIND: u8 = 4;
const ARTILLERY_KIND: u8 = 11;
const UNIT_TABLE_CAPACITY: usize = 301;

const NO_FATHERS: [u8; 4] = [0; 4];
const EVERY_FATHER: [u8; 4] = [0xff; 4];
const ONLY_MAGELLAN: [u8; 4] = [0x20, 0, 0, 0];
const ALL_BUT_MAGELLAN: [u8; 4] = [0xdf, 0xff, 0xff, 0xff];
const ONLY_DRAKE: [u8; 4] = [0, 0x20, 0, 0];
const ALL_BUT_DRAKE: [u8; 4] = [0xff, 0xdf, 0xff, 0xff];

/// European owners, native owners, and owners with the upper flag bits set.
const OWNER_AND_FLAGS_BYTES: [u8; 6] = [0, 3, 4, 11, 0xf2, 0x15];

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
    fill_with_pattern(&mut game.unit_type_jobs, UNIT_TYPE_JOB_PATTERN_SALT);
    game
}

fn extend_with_i16s(bytes: &mut Vec<u8>, values: &[i16]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

/// One unit, its owner's founding fathers and its kind's table entry: what the oracle's
/// `struct unit_case` holds.
#[derive(Clone, Copy)]
struct UnitCase {
    unit_index: i16,
    kind: u8,
    owner_and_flags: u8,
    condition_flags: u8,
    cargo_count: u8,
    specialty: u8,
    fathers: [u8; 4],
    /// Moves, defence, attack and holds of the unit's kind.
    kind_statistics: [u8; 4],
    kind_job: u8,
}

impl UnitCase {
    /// A plain unit that the tests then vary.
    const PLAIN: UnitCase = UnitCase {
        unit_index: 0,
        kind: 0,
        owner_and_flags: 0,
        condition_flags: 0,
        cargo_count: 0,
        specialty: 0,
        fathers: NO_FATHERS,
        kind_statistics: [3, 1, 1, 0],
        kind_job: 0,
    };

    fn oracle_input(&self) -> Vec<u8> {
        let mut input = self.unit_index.to_le_bytes().to_vec();
        input.extend([
            self.kind,
            self.owner_and_flags,
            self.condition_flags,
            self.cargo_count,
            self.specialty,
        ]);
        input.extend(self.fathers);
        input.extend(self.kind_statistics);
        input.push(self.kind_job);
        input
    }

    fn game(&self, patterned_game: &Game) -> Game {
        let mut game = patterned_game.clone();
        let unit = &mut game.units.records[self.unit_index as usize].0;
        unit[UNIT_KIND_OFFSET] = self.kind;
        unit[UNIT_OWNER_AND_FLAGS_OFFSET] = self.owner_and_flags;
        unit[UNIT_CONDITION_FLAGS_OFFSET] = self.condition_flags;
        unit[UNIT_CARGO_COUNT_OFFSET] = self.cargo_count;
        unit[UNIT_SPECIALTY_OFFSET] = self.specialty;
        for nation in &mut game.nations {
            nation.0[NATION_FATHER_BITS_OFFSET..][..4].copy_from_slice(&self.fathers);
        }
        game.unit_types[self.kind as usize].0[UNIT_TYPE_STATISTICS_OFFSET..][..4]
            .copy_from_slice(&self.kind_statistics);
        game.unit_type_jobs[self.kind as usize].0[0] = self.kind_job;
        game
    }
}

/// Spreads cases over the unit table, leaving `records_kept_clear` records at its end unused.
fn unit_index_for_case(case_number: usize, records_kept_clear: usize) -> i16 {
    (case_number % (UNIT_TABLE_CAPACITY - records_kept_clear)) as i16
}

fn assert_unit_routine_matches(
    routine: &str,
    cases: &[UnitCase],
    ported_routine: impl Fn(&Game, i16) -> Vec<u8>,
) {
    let patterned_game = game_with_patterned_tables();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for unit_case in cases {
        oracle_input.extend(unit_case.oracle_input());
        ported_results.extend(ported_routine(
            &unit_case.game(&patterned_game),
            unit_case.unit_index,
        ));
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// Every kind, with owners who have and lack Magellan, and allowances on both sides of the
/// point where adding a move no longer fits the byte.
fn move_rate_cases() -> Vec<UnitCase> {
    const MOVES: [u8; 7] = [0, 3, 12, 252, 253, 254, 255];
    const FATHERS: [[u8; 4]; 4] = [NO_FATHERS, ONLY_MAGELLAN, ALL_BUT_MAGELLAN, EVERY_FATHER];

    let mut cases = Vec::new();
    for kind in 0..UNIT_KIND_COUNT {
        for owner_and_flags in OWNER_AND_FLAGS_BYTES {
            for fathers in FATHERS {
                for moves in MOVES {
                    cases.push(UnitCase {
                        unit_index: unit_index_for_case(cases.len(), 0),
                        kind,
                        owner_and_flags,
                        fathers,
                        kind_statistics: [moves, 0x51, 0x52, 0x53],
                        ..UnitCase::PLAIN
                    });
                }
            }
        }
    }
    cases
}

#[test]
fn move_rate_matches_the_original() {
    assert_unit_routine_matches("move_rate", &move_rate_cases(), |game, unit_index| {
        vec![move_rate(game, unit_index)]
    });
}

/// Which unit is selected in a case: the unit itself, the one after it or none.
#[derive(Clone, Copy)]
enum Selected {
    Itself,
    TheNext,
    Nothing,
}

/// Move-rate cases thinned to every seventh, each with one of the selections given and
/// with the turn's phase at nought and not.
fn assert_turn_ender_matches(
    routine: &str,
    selections: &[Selected],
    end_turn: impl Fn(&mut Game, i16),
) {
    const NO_UNIT_SELECTED: i16 = -1;
    const PHASES: [i16; 3] = [0, 100, -1];

    let patterned_game = game_with_patterned_tables();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (case_number, unit_case) in move_rate_cases().into_iter().step_by(7).enumerate() {
        let unit_index = unit_case.unit_index;
        let selected_unit = match selections[case_number % selections.len()] {
            Selected::Itself => unit_index,
            Selected::TheNext => unit_index.wrapping_add(1),
            Selected::Nothing => NO_UNIT_SELECTED,
        };
        let brains = GameBrains {
            first_number: 11,
            step: 12,
            phase: PHASES[case_number / 3 % PHASES.len()],
            awaiting_human: 14,
            nation: 15,
            unit_held: 16,
        };
        oracle_input.extend(unit_case.oracle_input());
        oracle_input.extend(selected_unit.to_le_bytes());
        extend_with_brains(&mut oracle_input, &brains);

        let mut game = unit_case.game(&patterned_game);
        game.header.set_selected_unit(selected_unit);
        game.brains = brains;
        end_turn(&mut game, unit_index);
        let unit = &game.units.records[unit_index as usize];
        ported_results.extend([unit.moves_used(), unit.orders().0]);
        extend_with_brains(&mut ported_results, &game.brains);
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

const ANY_SELECTION: [Selected; 3] = [Selected::Itself, Selected::TheNext, Selected::Nothing];

#[test]
fn end_unit_turn_matches_the_original() {
    assert_turn_ender_matches("end_unit_turn", &ANY_SELECTION, end_unit_turn);
}

#[test]
fn perform_orders_fortify_matches_the_original() {
    assert_turn_ender_matches(
        "perform_orders_fortify",
        &ANY_SELECTION,
        perform_orders_fortify,
    );
}

/// The routine works on the selected unit, so the unit of each case is the selected one.
#[test]
fn orders_hold_matches_the_original() {
    assert_turn_ender_matches("orders_hold", &[Selected::Itself], |game, _| {
        orders_hold(game)
    });
}

fn extend_with_brains(bytes: &mut Vec<u8>, brains: &GameBrains) {
    extend_with_i16s(
        bytes,
        &[
            brains.first_number,
            brains.step,
            brains.phase,
            brains.awaiting_human,
            brains.nation,
            brains.unit_held,
        ],
    );
}

/// Every kind with every job byte.
fn kind_job_cases() -> Vec<UnitCase> {
    let mut cases = Vec::new();
    for kind in 0..UNIT_KIND_COUNT {
        for kind_job in 0..=u8::MAX {
            cases.push(UnitCase {
                unit_index: unit_index_for_case(cases.len(), 0),
                kind,
                kind_job,
                ..UnitCase::PLAIN
            });
        }
    }
    cases
}

#[test]
fn job_of_unit_matches_the_original() {
    assert_unit_routine_matches("job_of_unit", &kind_job_cases(), |game, unit_index| {
        job_of_unit(game, unit_index).to_le_bytes().to_vec()
    });
}

#[test]
fn is_colonist_matches_the_original() {
    assert_unit_routine_matches("is_colonist", &kind_job_cases(), |game, unit_index| {
        vec![u8::from(is_colonist(game, unit_index))]
    });
}

struct GetCombatCase {
    unit: UnitCase,
    attacking_argument: i16,
    flags_before: [i16; 2],
    base_strengths_before: [i16; 2],
}

impl GetCombatCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut input = self.unit.oracle_input();
        extend_with_i16s(&mut input, &[self.attacking_argument]);
        extend_with_i16s(&mut input, &self.flags_before);
        extend_with_i16s(&mut input, &self.base_strengths_before);
        input
    }

    fn ported_result(&self, patterned_game: &Game) -> Vec<u8> {
        let mut game = self.unit.game(patterned_game);
        game.combat.flags = self.flags_before;
        game.combat.base_strengths = self.base_strengths_before;

        let strength = get_combat(
            &mut game,
            self.unit.unit_index,
            self.attacking_argument != 0,
        );

        let mut result = Vec::new();
        extend_with_i16s(&mut result, &[strength]);
        extend_with_i16s(&mut result, &game.combat.flags);
        extend_with_i16s(&mut result, &game.combat.base_strengths);
        result
    }
}

/// Every kind on both sides of a fight, with each thing `get_combat` tells apart: weakened
/// artillery, a soldier's speciality, an owner with Drake, cargo aboard, and flags already
/// noted.
fn get_combat_cases() -> Vec<GetCombatCase> {
    /// Zero, one, and two other values the original also takes as "attacking".
    const ATTACKING_ARGUMENTS: [i16; 4] = [0, 1, -1, 0x100];
    /// The weakened bit alone, every other bit, all and none.
    const CONDITION_FLAGS: [u8; 4] = [0, 0x80, 0x7f, 0xff];
    /// Soldier, its neighbours, and soldier with the sign bit set.
    const SPECIALTIES: [u8; 4] = [21, 20, 22, 0x95];
    const OWNERS: [u8; 3] = [0, 0xf3, 4];
    const FATHERS: [[u8; 4]; 3] = [NO_FATHERS, ONLY_DRAKE, ALL_BUT_DRAKE];
    const CARGO_COUNTS: [u8; 3] = [0, 1, 255];
    /// Defence and attack, which differ so that taking the wrong one shows.
    const STRENGTHS: [(u8, u8); 4] = [(0, 1), (2, 1), (5, 7), (254, 255)];
    const NOTED_BEFORE: [([i16; 2], [i16; 2]); 2] =
        [([0, 0], [0, 0]), ([0x1a50, -0x8000], [77, -3])];

    let mut cases = Vec::new();
    for kind in 0..UNIT_KIND_COUNT {
        for attacking_argument in ATTACKING_ARGUMENTS {
            for condition_flags in CONDITION_FLAGS {
                for &specialty in specialties_worth_trying(kind, &SPECIALTIES) {
                    for owner_and_flags in OWNERS {
                        for fathers in FATHERS {
                            for cargo_count in CARGO_COUNTS {
                                for (defence, attack) in STRENGTHS {
                                    for (flags_before, base_strengths_before) in NOTED_BEFORE {
                                        cases.push(GetCombatCase {
                                            unit: UnitCase {
                                                unit_index: unit_index_for_case(cases.len(), 0),
                                                kind,
                                                owner_and_flags,
                                                condition_flags,
                                                cargo_count,
                                                specialty,
                                                fathers,
                                                kind_statistics: [0x61, defence, attack, 0x62],
                                                kind_job: 0,
                                            },
                                            attacking_argument,
                                            flags_before,
                                            base_strengths_before,
                                        });
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    cases
}

/// Every speciality for the two kinds whose strength depends on it, and for one kind that
/// must ignore it; two for the rest, to keep the number of cases down.
fn specialties_worth_trying(kind: u8, specialties: &[u8; 4]) -> &[u8] {
    if [
        SOLDIERS_KIND,
        DRAGOONS_KIND,
        ARTILLERY_KIND,
        FIRST_SHIP_KIND,
    ]
    .contains(&kind)
    {
        specialties
    } else {
        &specialties[..2]
    }
}

#[test]
fn get_combat_matches_the_original() {
    let patterned_game = game_with_patterned_tables();
    let cases = get_combat_cases();
    let oracle_input: Vec<u8> = cases.iter().flat_map(GetCombatCase::oracle_input).collect();
    let ported_results: Vec<u8> = cases
        .iter()
        .flat_map(|case| case.ported_result(&patterned_game))
        .collect();

    assert_matches_original("get_combat", &oracle_input, &ported_results);
}

struct CargoHoldsFreeCase {
    unit: UnitCase,
    goods: i16,
    cargo: [u8; 3],
    amounts: [u8; 6],
}

impl CargoHoldsFreeCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut input = self.unit.oracle_input();
        extend_with_i16s(&mut input, &[self.goods]);
        input.extend(self.cargo);
        input.extend(self.amounts);
        input
    }

    fn ported_result(&self, patterned_game: &Game) -> Vec<u8> {
        let mut game = self.unit.game(patterned_game);
        let unit = &mut game.units.records[self.unit.unit_index as usize].0;
        unit[UNIT_CARGO_OFFSET..][..3].copy_from_slice(&self.cargo);
        unit[UNIT_CARGO_AMOUNTS_OFFSET..][..6].copy_from_slice(&self.amounts);

        let room = cargo_holds_free(&game, self.unit.unit_index, self.goods);

        let mut result = Vec::new();
        extend_with_i16s(&mut result, &[room.usable_slots, room.amount]);
        result
    }
}

/// With a cargo count of 255 the original walks 255 slots, reading up to this many records
/// past the unit's own; units that close to the end of the table are left out.
const RECORDS_A_FULL_WALK_CROSSES: usize = 10;

/// Units with slots to spare, exactly full, and carrying more than their kind holds; full
/// units with slots of the goods asked for that are full, part-filled and over-full. Counts
/// above six make the original read cargo from the records that follow, which hold the
/// pattern on both sides.
fn cargo_holds_free_cases() -> Vec<CargoHoldsFreeCase> {
    const KINDS: [u8; 3] = [0, FIRST_SHIP_KIND, 23];
    const HOLDS_AND_CARGO_COUNTS: [(u8, u8); 14] = [
        (0, 0),
        (2, 0),
        (2, 1),
        (2, 2),
        (6, 6),
        (5, 5),
        (4, 6),
        (0, 3),
        (6, 5),
        (255, 0),
        (0, 255),
        (7, 7),
        (12, 12),
        (255, 255),
    ];
    /// No goods, the first, two in the middle, the last, and one past the last.
    const GOODS: [i16; 6] = [-1, 0, 3, 5, 15, 16];
    const CARGO_BYTES: [[u8; 3]; 4] = [
        [0x33, 0x33, 0x33],
        [0x30, 0x03, 0xf3],
        [0x21, 0x43, 0x65],
        [0x00, 0x50, 0x55],
    ];
    const AMOUNTS: [[u8; 6]; 4] = [
        [100; 6],
        [99, 100, 0, 50, 101, 255],
        [0; 6],
        [100, 99, 100, 1, 100, 99],
    ];

    let mut cases = Vec::new();
    for kind in KINDS {
        for (holds, cargo_count) in HOLDS_AND_CARGO_COUNTS {
            for goods in GOODS {
                for cargo in CARGO_BYTES {
                    for amounts in AMOUNTS {
                        cases.push(CargoHoldsFreeCase {
                            unit: UnitCase {
                                unit_index: unit_index_for_case(
                                    cases.len(),
                                    RECORDS_A_FULL_WALK_CROSSES,
                                ),
                                kind,
                                cargo_count,
                                kind_statistics: [0x71, 0x72, 0x73, holds],
                                ..UnitCase::PLAIN
                            },
                            goods,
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
fn cargo_holds_free_matches_the_original() {
    let patterned_game = game_with_patterned_tables();
    let cases = cargo_holds_free_cases();
    let oracle_input: Vec<u8> = cases
        .iter()
        .flat_map(CargoHoldsFreeCase::oracle_input)
        .collect();
    let ported_results: Vec<u8> = cases
        .iter()
        .flat_map(|case| case.ported_result(&patterned_game))
        .collect();

    assert_matches_original("cargo_holds_free", &oracle_input, &ported_results);
}

#[test]
fn tribe_radius_matches_the_original() {
    const TRIBE_COUNT: i16 = 8;

    let patterned_game = game_with_patterned_tables();
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for tribe in 0..TRIBE_COUNT {
        for level in 0..=u8::MAX {
            oracle_input.extend(tribe.to_le_bytes());
            oracle_input.push(level);

            let mut tribes = patterned_game.tribes;
            tribes[tribe as usize].0[TRIBE_LEVEL_OFFSET] = level;
            ported_results.extend(tribe_radius(&tribes, tribe).to_le_bytes());
        }
    }
    assert_matches_original("tribe_radius", &oracle_input, &ported_results);
}

fn assert_matches_for_every_specialty(routine: &str, ported_routine: impl Fn(i16) -> Vec<u8>) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for specialty in i16::MIN..=i16::MAX {
        oracle_input.extend(specialty.to_le_bytes());
        ported_results.extend(ported_routine(specialty));
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn any_spec_matches_the_original() {
    assert_matches_for_every_specialty("any_spec", |specialty| vec![u8::from(any_spec(specialty))]);
}

/// Specialities above 32685 make the original's sum pass 16 bits. The oracle's 32-bit sum
/// is cut to 16 bits when it is written, which gives what a 16-bit register holds, so they
/// are compared too.
#[test]
fn colonist_icon_matches_the_original() {
    assert_matches_for_every_specialty("ColonistIcon", |specialty| {
        colonist_icon(specialty).to_le_bytes().to_vec()
    });
}

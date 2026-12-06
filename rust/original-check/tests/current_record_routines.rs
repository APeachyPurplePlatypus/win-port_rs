//! The routines that choose the current colony, tribe, settlement and European power give the
//! same results as the original ones.

use colonization_rules::current::{boycott, set_colony, set_europe, set_tribe, set_village};
use colonization_rules::game::Game;
use colonization_rules::nation::NationControl;
use colonization_rules::record::write_i16;
use original_check::assert_matches_original;

/// How many colonies or settlements a case describes; the oracle reads this many owners.
const LISTED_RECORD_COUNT: usize = 4;
const VIEW_NATION_OFFSET: usize = 22;
const SETTLEMENT_COUNT_OFFSET: usize = 26;
const COLONY_COUNT_OFFSET: usize = 30;
const COLONY_NATION_OFFSET: usize = 26;
const SETTLEMENT_OWNER_OFFSET: usize = 2;
const NATION_BOYCOTTED_GOODS_OFFSET: usize = 32;

/// Numbers to ask for: each listed record, and ones below and past what exists.
const REQUESTED_NUMBERS: [i16; 9] = [0, 1, 2, 3, -1, -7, 4, 47, i16::MAX];
const CONTROLS: [NationControl; 3] = [
    NationControl::HUMAN,
    NationControl::COMPUTER,
    NationControl::DEFEATED,
];

fn extend_with_i16s(bytes: &mut Vec<u8>, values: &[i16]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

struct SetColonyCase {
    colony_count: i16,
    view_nation: i16,
    control: NationControl,
    owners: [u8; LISTED_RECORD_COUNT],
    requested: i16,
}

impl SetColonyCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut input = Vec::new();
        extend_with_i16s(&mut input, &[self.colony_count, self.view_nation]);
        input.extend([self.control.0 as u8; 4]);
        input.extend(self.owners);
        extend_with_i16s(&mut input, &[self.requested]);
        input
    }

    fn ported_result(&self) -> Vec<u8> {
        let mut game = Game::blank();
        write_i16(&mut game.header.0, COLONY_COUNT_OFFSET, self.colony_count);
        write_i16(&mut game.header.0, VIEW_NATION_OFFSET, self.view_nation);
        for nation_text in &mut game.nation_texts {
            nation_text.set_control(self.control);
        }
        for (colony, owner) in game.colonies.iter_mut().zip(self.owners) {
            colony.0[COLONY_NATION_OFFSET] = owner;
        }
        game.current.are_grid_marks_done = true;

        set_colony(&mut game, self.requested);

        let mut result = Vec::new();
        extend_with_i16s(
            &mut result,
            &[
                game.current.colony_requested,
                game.current.colony_record as i16,
            ],
        );
        result.push(u8::from(game.current.is_colony_of_viewing_player));
        result.push(u8::from(game.current.are_grid_marks_done));
        result
    }
}

fn set_colony_cases() -> Vec<SetColonyCase> {
    /// European owners, a native owner, and a byte no nation has.
    const OWNER_SETS: [[u8; LISTED_RECORD_COUNT]; 3] =
        [[0, 1, 2, 3], [3, 3, 0, 5], [1, 0xff, 4, 2]];
    const COLONY_COUNTS: [i16; 4] = [0, 1, 3, 4];
    /// Each European power, a native nation, and a value whose low byte alone matches one.
    const VIEW_NATIONS: [i16; 6] = [0, 1, 2, 3, 5, 0x0101];

    let mut cases = Vec::new();
    for owners in OWNER_SETS {
        for colony_count in COLONY_COUNTS {
            for view_nation in VIEW_NATIONS {
                for control in CONTROLS {
                    cases.extend(REQUESTED_NUMBERS.map(|requested| SetColonyCase {
                        colony_count,
                        view_nation,
                        control,
                        owners,
                        requested,
                    }));
                }
            }
        }
    }
    cases
}

#[test]
fn set_colony_matches_the_original() {
    let cases = set_colony_cases();
    let oracle_input: Vec<u8> = cases.iter().flat_map(SetColonyCase::oracle_input).collect();
    let ported_results: Vec<u8> = cases
        .iter()
        .flat_map(SetColonyCase::ported_result)
        .collect();
    assert_matches_original("set_colony", &oracle_input, &ported_results);
}

fn current_tribe(game: &Game) -> [i16; 3] {
    [
        game.current.tribe_requested,
        game.current.tribe_nation,
        game.current.tribe_record as i16,
    ]
}

#[test]
fn set_tribe_matches_the_original() {
    const TRIBES: [i16; 13] = [0, 1, 2, 3, 4, 5, 6, 7, 8, -1, -4, 200, i16::MIN];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for tribe in TRIBES {
        extend_with_i16s(&mut oracle_input, &[tribe]);
        let mut game = Game::blank();
        set_tribe(&mut game, tribe);
        extend_with_i16s(&mut ported_results, &current_tribe(&game));
    }
    assert_matches_original("set_tribe", &oracle_input, &ported_results);
}

/// What the oracle makes current before each `set_village` case.
const SETTLEMENT_CURRENT_BEFORE: usize = 3;
const TRIBE_CURRENT_BEFORE: i16 = 5;

#[test]
fn set_village_matches_the_original() {
    /// Tribe nations 4 to 11, a European number, and a byte past the tribes.
    const OWNER_SETS: [[u8; LISTED_RECORD_COUNT]; 3] =
        [[4, 5, 6, 7], [11, 8, 2, 0xff], [9, 4, 12, 10]];
    const SETTLEMENT_COUNTS: [i16; 4] = [0, 1, 3, 4];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for owners in OWNER_SETS {
        for settlement_count in SETTLEMENT_COUNTS {
            for requested in REQUESTED_NUMBERS {
                extend_with_i16s(&mut oracle_input, &[settlement_count]);
                oracle_input.extend(owners);
                extend_with_i16s(&mut oracle_input, &[requested]);

                let mut game = Game::blank();
                write_i16(
                    &mut game.header.0,
                    SETTLEMENT_COUNT_OFFSET,
                    settlement_count,
                );
                for (settlement, owner) in game.settlements.iter_mut().zip(owners) {
                    settlement.0[SETTLEMENT_OWNER_OFFSET] = owner;
                }
                game.current.settlement_record = SETTLEMENT_CURRENT_BEFORE;
                set_tribe(&mut game, TRIBE_CURRENT_BEFORE);

                set_village(&mut game, requested);

                let chosen = [
                    game.current.settlement_requested,
                    game.current.settlement_record as i16,
                ];
                extend_with_i16s(&mut ported_results, &chosen);
                extend_with_i16s(&mut ported_results, &current_tribe(&game));
            }
        }
    }
    assert_matches_original("set_village", &oracle_input, &ported_results);
}

#[test]
fn set_europe_and_boycott_match_the_original() {
    /// No goods, single goods at each end, mixtures, and every goods.
    const BOYCOTTED_GOODS_WORDS: [i16; 7] = [0, 1, 0x4000, i16::MIN, 0x1234, 0x7fff, -1];
    /// The sixteen goods. Higher numbers are left out: the 32-bit oracle shifts them into bits
    /// the 16-bit original does not have.
    const GOODS: std::ops::Range<i16> = 0..16;
    const EUROPEAN_NATIONS: std::ops::Range<i16> = 0..4;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for nation in EUROPEAN_NATIONS {
        for boycotted_goods in BOYCOTTED_GOODS_WORDS {
            for goods in GOODS {
                extend_with_i16s(&mut oracle_input, &[nation, boycotted_goods, goods]);

                let mut game = Game::blank();
                let nation_record = &mut game.nations[nation as usize].0;
                write_i16(
                    nation_record,
                    NATION_BOYCOTTED_GOODS_OFFSET,
                    boycotted_goods,
                );
                set_europe(&mut game, nation);
                extend_with_i16s(&mut ported_results, &[game.current.nation]);
                ported_results.push(u8::from(boycott(&game, goods)));
            }
        }
    }
    assert_matches_original("boycott", &oracle_input, &ported_results);
}

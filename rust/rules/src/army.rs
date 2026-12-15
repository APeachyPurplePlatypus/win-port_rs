//! Which kind of unit a nation fields for each arm of its army.

use crate::game::{Game, GAME_HEADER_BYTES};
use crate::nation::{
    is_played_by_a_person, NationControl, CONTROL_OFFSET, NATION_TEXT_RECORD_BYTES,
};
use crate::unit::UnitKind;

const REGULARS: UnitKind = UnitKind(6);
const CONTINENTAL_CAVALRY: UnitKind = UnitKind(7);
const REGULAR_CAVALRY: UnitKind = UnitKind(8);
const CONTINENTAL_ARMY: UnitKind = UnitKind(9);
const MAN_O_WAR: UnitKind = UnitKind::LAST_SHIP;

const ROUTINE: &str = "type_of_army";

pub const MOUNTED_ARM: i16 = 1;
pub const NAVAL_ARM: i16 = 2;
pub const ARTILLERY_ARM: i16 = 3;

/// The original's `type_of_army`: the kind of unit a nation fields for an arm: ships,
/// artillery, mounted troops, or foot for any other number. A power a person plays fields
/// dragoons for both mounted troops and foot until independence is declared and its
/// continental troops afterwards; every other nation fields the crown's cavalry and
/// regulars.
///
/// A negative nation's control byte is read from the game header, which lies just before
/// the powers' texts; a nation before the header panics.
pub fn type_of_army(game: &Game, arm: i16, nation: i16) -> UnitKind {
    match arm {
        NAVAL_ARM => MAN_O_WAR,
        ARTILLERY_ARM => UnitKind::ARTILLERY,
        MOUNTED_ARM => troops_of(game, nation, CONTINENTAL_CAVALRY, REGULAR_CAVALRY),
        _ => troops_of(game, nation, CONTINENTAL_ARMY, REGULARS),
    }
}

fn troops_of(
    game: &Game,
    nation: i16,
    continental: UnitKind,
    of_another_nation: UnitKind,
) -> UnitKind {
    if !is_played_by_a_person_as_laid_out(game, nation) {
        return of_another_nation;
    }
    if game.header.is_independence_declared() {
        continental
    } else {
        UnitKind::DRAGOONS
    }
}

fn is_played_by_a_person_as_laid_out(game: &Game, nation: i16) -> bool {
    if nation >= 0 {
        return is_played_by_a_person(&game.nation_texts, nation, ROUTINE);
    }
    // BUG(1995) B134: the mother country is -1 until a power is put out of the game.
    let position = GAME_HEADER_BYTES as i32
        + i32::from(nation) * NATION_TEXT_RECORD_BYTES as i32
        + CONTROL_OFFSET as i32;
    let Some(&control) = usize::try_from(position)
        .ok()
        .and_then(|position| game.header.0.get(position))
    else {
        panic!("{ROUTINE} reads the control of nation {nation}, before the game header");
    };
    NationControl(control as i8) == NationControl::HUMAN
}

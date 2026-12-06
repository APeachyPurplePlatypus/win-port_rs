//! Which kind of unit a nation fields for each arm of its army.

use crate::game::Game;
use crate::nation::{NationControl, EUROPEAN_NATION_COUNT};
use crate::unit::UnitKind;

const REGULARS: UnitKind = UnitKind(6);
const CONTINENTAL_CAVALRY: UnitKind = UnitKind(7);
const REGULAR_CAVALRY: UnitKind = UnitKind(8);
const CONTINENTAL_ARMY: UnitKind = UnitKind(9);
const MAN_O_WAR: UnitKind = UnitKind::LAST_SHIP;

const MOUNTED_ARM: i16 = 1;
const NAVAL_ARM: i16 = 2;
const ARTILLERY_ARM: i16 = 3;

/// The original's `type_of_army`: the kind of unit a nation fields for an arm: ships,
/// artillery, mounted troops, or foot for any other number. A power a person plays fields
/// dragoons for both mounted troops and foot until independence is declared and its
/// continental troops afterwards; every other nation fields the crown's cavalry and
/// regulars.
///
/// Panics for a negative nation: the original would read whatever lies before the powers'
/// records, and no routine has been shown to ask for one.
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
    if !is_played_by_a_person(game, nation) {
        return of_another_nation;
    }
    if game.header.is_independence_declared() {
        continental
    } else {
        UnitKind::DRAGOONS
    }
}

fn is_played_by_a_person(game: &Game, nation: i16) -> bool {
    if nation >= i16::from(EUROPEAN_NATION_COUNT) {
        return false;
    }
    assert!(
        nation >= 0,
        "type_of_army reads the record of nation {nation}, before the first"
    );
    game.nation_texts[nation as usize].control() == NationControl::HUMAN
}

//! Which picture shows a unit or one of a colony's people.

use crate::colonist::{colonist_icon, COLONIST, COLONIST_FROM_DOCKS, DRAGOON, SOLDIER};
use crate::colony_people::{get_job, get_specialty};
use crate::game::Game;
use crate::unit::{Specialty, UnitKind};
use crate::unit_chain::{next_unit, nth_unit_with_job, top_unit};
use crate::unit_facts::is_ship;
use crate::unit_type::{unit_type_byte, ICON_OFFSET};

const WEAKENED_ARTILLERY_ICON: i16 = 0x42;
const UNTRAINED_PIONEERS_ICON: i16 = 0x4a;
const UNTRAINED_SOLDIERS_ICON: i16 = 0x4b;
const UNTRAINED_SCOUTS_ICON: i16 = 0x4c;
const UNTRAINED_DRAGOONS_ICON: i16 = 0x4d;
const UNTRAINED_MISSIONARIES_ICON: i16 = 0x4e;

/// A unit kind that carries equipment: the speciality trained for it, and the picture of a
/// unit of the kind whose colonist has another speciality.
struct EquippedKind {
    trained_specialty: Specialty,
    untrained_icon: i16,
}

fn equipped_kind(kind: UnitKind) -> Option<EquippedKind> {
    let (trained_specialty, untrained_icon) = match kind {
        UnitKind::PIONEERS => (Specialty::PIONEER, UNTRAINED_PIONEERS_ICON),
        UnitKind::SOLDIERS => (Specialty::SOLDIER, UNTRAINED_SOLDIERS_ICON),
        UnitKind::DRAGOONS => (Specialty::SOLDIER, UNTRAINED_DRAGOONS_ICON),
        UnitKind::SCOUTS => (Specialty::SCOUT, UNTRAINED_SCOUTS_ICON),
        UnitKind::MISSIONARIES => (Specialty::MISSIONARY, UNTRAINED_MISSIONARIES_ICON),
        _ => return None,
    };
    Some(EquippedKind {
        trained_specialty,
        untrained_icon,
    })
}

/// The original's `UnitIcon`: the number of the picture that shows a unit. It is the picture
/// of the unit's kind, except for a colonist, which is shown by its speciality, for an
/// equipped unit whose colonist is not trained for the equipment, and for weakened artillery.
pub fn unit_icon(game: &Game, unit_index: i16) -> i16 {
    let unit = &game.units.records[unit_index as usize];
    let kind = unit.kind();
    let specialty = unit.specialty();
    let icon_of_kind = i16::from(unit_type_byte(
        &game.unit_types,
        kind,
        ICON_OFFSET,
        "UnitIcon",
    ));
    if kind == UnitKind::COLONISTS {
        return colonist_icon(i16::from(specialty.0));
    }
    if kind == UnitKind::ARTILLERY && unit.is_damaged() {
        return WEAKENED_ARTILLERY_ICON;
    }
    match equipped_kind(kind) {
        Some(equipped) if specialty != equipped.trained_specialty => equipped.untrained_icon,
        _ => icon_of_kind,
    }
}

/// Added to an equipped job's number for the picture of a colonist trained for it.
const TRAINED_FOR_JOB_ICON_BASE: i16 = 0x52;
/// Added to an equipped job's number for the picture of a colonist not trained for it.
const UNTRAINED_FOR_JOB_ICON_BASE: i16 = 0x36;

/// The picture of the veteran unit that one of the colony's soldiers or dragoons is, if it
/// is one.
///
/// Panics when the colony's square has no such colonist unit, which happens for a colonist
/// working inside whose job byte says soldier or dragoon: the original would then read
/// whatever lies before the unit table, and no routine has been shown to do so.
fn veteran_icon(game: &Game, person_number: i16) -> Option<i16> {
    let population = i16::from(game.colonies[game.current.colony_record].population());
    let number_on_square = person_number.wrapping_sub(population);
    let unit_index = nth_unit_with_job(game, number_on_square);
    assert!(
        unit_index >= 0,
        "get_icon finds no colonist {number_on_square} on the colony's square"
    );
    let kind = game.units.records[unit_index as usize].kind();
    let is_veteran = matches!(
        kind,
        UnitKind::CONTINENTAL_ARMY | UnitKind::CONTINENTAL_CAVALRY
    );
    is_veteran.then(|| {
        i16::from(unit_type_byte(
            &game.unit_types,
            kind,
            ICON_OFFSET,
            "get_icon",
        ))
    })
}

/// The original's `get_icon`: the number of the picture that shows one of the current
/// colony's people. A person doing a colony job is shown by speciality; one carrying
/// equipment by the job, differently when trained for it, and a veteran by its unit kind.
pub fn get_icon(game: &Game, person_number: i16) -> i16 {
    let job = get_job(game, person_number);
    let specialty = get_specialty(game, person_number);
    if job <= COLONIST {
        let shown_specialty = if specialty == COLONIST_FROM_DOCKS {
            COLONIST
        } else {
            specialty
        };
        return colonist_icon(shown_specialty);
    }
    let is_armed = job == SOLDIER || job == DRAGOON;
    if is_armed {
        if let Some(icon) = veteran_icon(game, person_number) {
            return icon;
        }
    }
    let is_trained_for_job = specialty == job || (specialty == SOLDIER && job == DRAGOON);
    let icon_base = if is_trained_for_job {
        TRAINED_FOR_JOB_ICON_BASE
    } else {
        UNTRAINED_FOR_JOB_ICON_BASE
    };
    job.wrapping_add(icon_base)
}

/// What [`pick_ship_in_chain`] finds: the unit that stands for a square and its picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShownUnit {
    pub unit_index: i16,
    pub icon: i16,
}

fn first_ship_on_square(game: &Game, unit_index: i16) -> Option<i16> {
    let mut current_unit = top_unit(&game.units, unit_index);
    while current_unit >= 0 {
        if is_ship(game.units.records[current_unit as usize].kind()) {
            return Some(current_unit);
        }
        current_unit = next_unit(&game.units, current_unit);
    }
    None
}

/// The original's `pick_ship_in_chain`: the unit to show for a unit's square and its
/// picture: the unit itself, or, when a ship is wanted, the first ship on the square from
/// the top if there is one. The original hands the unit back through a pointer.
pub fn pick_ship_in_chain(game: &Game, unit_index: i16, is_ship_wanted: bool) -> ShownUnit {
    let ship = if is_ship_wanted {
        first_ship_on_square(game, unit_index)
    } else {
        None
    };
    let shown_unit = ship.unwrap_or(unit_index);
    ShownUnit {
        unit_index: shown_unit,
        icon: unit_icon(game, shown_unit),
    }
}

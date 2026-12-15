//! The chance of a soldier or dragoon being promoted after a fight.

use crate::colonist::{any_spec, job_desc, next_improve, CRIMINAL, INDENTURED_SERVANT, SOLDIER};
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::message_arguments::popup_say;
use crate::nation::{self, has_father, is_played_by_a_person, Nation};
use crate::popup_text::PopupFonts;
use crate::random::rand_range;
use crate::record::{field_position, table_byte, table_i16};
use crate::text_dialogs::popm;
use crate::unit::{Specialty, Unit, UnitKind};
use crate::unit_table::UNIT_TABLE_CAPACITY;
use crate::unit_type::{self, UnitType};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "try_to_improve";
/// The flag of a power whose rebels have taken up arms.
const REVOLUTION_MOBILIZED_FLAG: u8 = 0x08;
const GEORGE_WASHINGTON: i16 = 11;
const CRIMINAL_PENALTY: i16 = 10;
const SERVANT_PENALTY: i16 = 5;
/// Given by `next_improve` when there is no higher specialty: the unit becomes continental.
const NOTHING_HIGHER: i16 = -1;
const UNIT_SLOT: i16 = 0;
const OLD_SPECIALTY_SLOT: i16 = 1;
const NEW_SPECIALTY_SLOT: i16 = 2;
const FIGURE: i16 = 1;
const CONTINENTAL: &[u8] = b"CONTINENTAL";
const VETERAN: &[u8] = b"VETERAN";
const VALOR: &[u8] = b"VALOR";

fn unit_record(game: &Game, unit: i16) -> &Unit {
    game.units.records.get(unit as usize).unwrap_or_else(|| {
        panic!("{ROUTINE} reads unit {unit}, past the {UNIT_TABLE_CAPACITY} the table holds")
    })
}

fn unit_record_mut(game: &mut Game, unit: i16) -> &mut Unit {
    &mut game.units.records[unit as usize]
}

/// A veteran soldier is promoted only once the rebels have taken up arms; any other unit
/// only while it has no trade of its own.
fn may_be_promoted(game: &Game, specialty: i16) -> bool {
    if specialty != SOLDIER {
        return !any_spec(specialty);
    }
    if !game.header.is_independence_declared() {
        return false;
    }
    let player = game.header.player_nation();
    let flags = table_byte(
        &game.nations,
        field_position::<Nation>(player, nation::FLAGS_OFFSET),
        ROUTINE,
    );
    flags & REVOLUTION_MOBILIZED_FLAG != 0
}

fn chance_of_promotion(game: &Game, owner: i16, specialty: i16, base: i16, bonus: i16) -> i16 {
    let difficulty = i16::from(game.header.difficulty());
    let mut chance = base.wrapping_add(bonus);
    chance = if is_played_by_a_person(&game.nation_texts, owner, ROUTINE) {
        chance.wrapping_add(difficulty)
    } else {
        chance.wrapping_sub(difficulty)
    };
    match specialty {
        CRIMINAL => chance.wrapping_sub(CRIMINAL_PENALTY),
        INDENTURED_SERVANT => chance.wrapping_sub(SERVANT_PENALTY),
        _ => chance,
    }
}

fn continental_kind(kind: UnitKind) -> UnitKind {
    if kind == UnitKind::SOLDIERS {
        UnitKind::CONTINENTAL_ARMY
    } else {
        UnitKind::CONTINENTAL_CAVALRY
    }
}

fn unit_type_name(game: &Game, kind: UnitKind) -> i16 {
    let position = field_position::<UnitType>(i16::from(kind.0), unit_type::NAME_OFFSET);
    table_i16(&game.unit_types, position, ROUTINE)
}

/// The original's `try_to_improve`: may promote a soldier or dragoon after a fight. Its
/// chance is `base` and `bonus` together, with the difficulty added for a person's unit and
/// taken away otherwise, and less for a criminal or a servant; unless its owner has George
/// Washington, a roll up to the chance must not pass `bonus`. A unit with nothing higher to
/// become turns continental, if a person owns it. A person is told of each promotion.
#[allow(clippy::too_many_arguments)]
pub fn try_to_improve(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit: i16,
    base: i16,
    bonus: i16,
    fonts: PopupFonts,
) {
    let record = *unit_record(game, unit);
    if record.kind() != UnitKind::SOLDIERS && record.kind() != UnitKind::DRAGOONS {
        return;
    }
    let specialty = i16::from(record.specialty().0);
    if !may_be_promoted(game, specialty) {
        return;
    }
    let owner = i16::from(record.owner_nation());
    let chance = chance_of_promotion(game, owner, specialty, base, bonus);
    let is_sure = has_father(&game.nations, owner, GEORGE_WASHINGTON);
    if !is_sure && rand_range(&mut game.random, 1, chance) > bonus {
        return;
    }
    let promotion = next_improve(game, specialty);
    if promotion == specialty {
        return;
    }
    let is_owned_by_a_person = is_played_by_a_person(&game.nation_texts, owner, ROUTINE);
    if promotion == NOTHING_HIGHER {
        if !is_owned_by_a_person {
            return;
        }
        unit_record_mut(game, unit).set_kind(continental_kind(record.kind()));
    } else {
        unit_record_mut(game, unit).set_specialty(Specialty(promotion as i8));
    }
    if !is_owned_by_a_person {
        return;
    }
    let kind = unit_record(game, unit).kind();
    popup_say(game, UNIT_SLOT, unit_type_name(game, kind));
    let text = if promotion == NOTHING_HIGHER {
        CONTINENTAL
    } else if promotion == SOLDIER {
        VETERAN
    } else {
        popup_say(game, OLD_SPECIALTY_SLOT, job_desc(game, specialty));
        popup_say(game, NEW_SPECIALTY_SLOT, job_desc(game, promotion));
        VALOR
    };
    popm(game, host, controls, report, text, FIGURE, fonts);
}

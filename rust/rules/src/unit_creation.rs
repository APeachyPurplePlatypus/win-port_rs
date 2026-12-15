//! Making a new unit: the limits on how many units there may be, the new record's first
//! values, and the unit's first look around its square.

use crate::control_chain::Controls;
use crate::exploration::explore_square;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::map_searches::find_colony;
use crate::nation::{is_played_by_a_person, EUROPEAN_NATION_COUNT};
use crate::popup_text::PopupFonts;
use crate::stack_placing::{put_down_unit, Square};
use crate::text_dialogs::show_text_dialog_1038_865b;
use crate::unit::{Orders, Specialty, Unit, UnitKind, HOLD_OFFSET};
use crate::unit_type::{unit_type_byte, HOLDS_OFFSET};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "create_unit";
const NO_UNIT: i16 = -1;
/// The most units there may be before a unit is made for anyone but a person's power: the
/// last places are kept for the person.
const UNITS_LEFT_FOR_A_PERSON: i16 = 0x124;
const MOST_UNITS: i16 = 0x12c;
/// The most units a European power may have, past which no more are made for it.
const MOST_UNITS_OF_A_POWER: u8 = 0xc8;
const TOO_MANY_UNITS_TEXT: &[u8] = b"TOOMANYUNITS";
const NEW_UNIT_MISSION: i8 = 0x58;
const NO_HOME: i8 = -1;
/// A unit kind with no holds is a colonist untrained in any work, or, for the Continental
/// Army and Cavalry, a soldier.
const UNTRAINED_COLONIST: Specialty = Specialty(0x1c);
/// A unit kind with holds starts with nought in the byte it reads as its trade route.
const CARRIER_SPECIALTY: Specialty = Specialty(0);
const PIONEERS_TOOLS: u8 = 100;
const NOWHERE: u8 = 0xff;

/// Bytes of the hold that every new unit starts with: the first two empty, and the third
/// full, until a tribe's unit has its turn stamp written over it and the fourth.
const FIRST_HOLD_BYTES: [(usize, u8); 3] = [(0, 0), (1, 0), (2, 0xff)];
const TURN_STAMP_HOLD_BYTE: usize = 2;
const WAGON_TRAIN_EMPTIED_HOLD_BYTE: usize = 4;
/// The byte past the hold, the unit's counter, which the original clears as the hold's
/// seventh.
const COUNTER_AS_HOLD_BYTE: usize = 6;

/// The original's `create_unit`: makes a unit of `kind` for `nation` on a square, after the
/// last unit in the table, and has it look around. Gives the new unit's number, or -1 when
/// there are too many units, which a person's power is told.
#[allow(clippy::too_many_arguments)]
pub fn create_unit(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    kind: i16,
    nation: i16,
    x: i16,
    y: i16,
    fonts: PopupFonts,
) -> i16 {
    assert!(
        nation >= 0,
        "{ROUTINE} is asked for a unit of nation {nation}, before the first"
    );
    let is_for_a_person = is_played_by_a_person(&game.nation_texts, nation, ROUTINE);
    let unit_count = game.header.unit_count();
    if !is_for_a_person && unit_count >= UNITS_LEFT_FOR_A_PERSON {
        return NO_UNIT;
    }
    if unit_count >= MOST_UNITS || has_too_many_units(game, nation) {
        if is_for_a_person {
            show_text_dialog_1038_865b(game, host, controls, report, TOO_MANY_UNITS_TEXT, fonts);
        }
        return NO_UNIT;
    }
    let unit = unit_count;
    let record = record_in_table(game, unit);
    game.header.set_unit_count(unit_count.wrapping_add(1));
    count_new_unit(game, nation);
    write_first_values(game, record, kind as u8, nation as u8);
    let colony = find_colony(game, host, controls, report, x, y, fonts);
    if colony >= 0 {
        game.units.records[record].set_home(colony as i8);
    }
    write_specialty_and_hold(game, record);
    put_down_unit(game, host, controls, report, unit, Square { x, y }, fonts);
    explore_square(game, host, clock, controls, report, unit, fonts);
    unit
}

fn has_too_many_units(game: &Game, nation: i16) -> bool {
    nation < i16::from(EUROPEAN_NATION_COUNT)
        && game.standings.unit_counts[nation as usize] > MOST_UNITS_OF_A_POWER
}

fn count_new_unit(game: &mut Game, nation: i16) {
    let count = unit_count_of(game, nation);
    *count = count.wrapping_add(1);
}

// BUG(1995) B113: the count of a tribe's units falls past the four powers' counts, into
// their counts of colonies and of free colonists.
fn unit_count_of(game: &mut Game, nation: i16) -> &mut u8 {
    let powers = usize::from(EUROPEAN_NATION_COUNT);
    let nation = nation as usize;
    let standings = &mut game.standings;
    match nation / powers {
        0 => &mut standings.unit_counts[nation],
        1 => &mut standings.colony_counts[nation - powers],
        2 => &mut standings.free_colonists[nation - 2 * powers],
        _ => panic!("{ROUTINE} counts a unit of nation {nation} past the free colonists' counts"),
    }
}

fn record_in_table(game: &Game, unit: i16) -> usize {
    usize::try_from(unit)
        .ok()
        .filter(|&record| record < game.units.records.len())
        .unwrap_or_else(|| panic!("{ROUTINE} makes unit {unit}, outside the unit table"))
}

fn write_first_values(game: &mut Game, record: usize, kind: u8, nation: u8) {
    let turn = game.header.turn_counter();
    let record = &mut game.units.records[record];
    record.set_kind(UnitKind(kind));
    record.set_owner_and_flags(nation);
    record.set_moves_used(0);
    record.set_mission(NEW_UNIT_MISSION);
    record.set_condition_flags(0);
    record.set_orders(Orders::NONE);
    record.set_cargo_count(0);
    set_hold_byte(record, COUNTER_AS_HOLD_BYTE, 0);
    for (hold_byte, value) in FIRST_HOLD_BYTES {
        set_hold_byte(record, hold_byte, value);
    }
    if nation >= EUROPEAN_NATION_COUNT {
        let stamp = turn.to_le_bytes();
        set_hold_byte(record, TURN_STAMP_HOLD_BYTE, stamp[0]);
        set_hold_byte(record, TURN_STAMP_HOLD_BYTE + 1, stamp[1]);
    }
    record.set_home(NO_HOME);
}

fn write_specialty_and_hold(game: &mut Game, record: usize) {
    let kind = game.units.records[record].kind();
    let holds = unit_type_byte(&game.unit_types, kind, HOLDS_OFFSET, ROUTINE);
    let record = &mut game.units.records[record];
    if holds > 0 {
        record.set_specialty(CARRIER_SPECIALTY);
        if kind == UnitKind::WAGON_TRAIN {
            set_hold_byte(record, WAGON_TRAIN_EMPTIED_HOLD_BYTE, 0);
        }
    } else if kind == UnitKind::CONTINENTAL_CAVALRY || kind == UnitKind::CONTINENTAL_ARMY {
        record.set_specialty(Specialty::SOLDIER);
    } else {
        record.set_specialty(UNTRAINED_COLONIST);
    }
    if kind == UnitKind::PIONEERS {
        record.set_tools(PIONEERS_TOOLS);
    }
    record.set_unit_above(NO_UNIT);
    record.set_unit_below(NO_UNIT);
    record.set_position(NOWHERE, NOWHERE);
}

fn set_hold_byte(record: &mut Unit, hold_byte: usize, value: u8) {
    record.0[HOLD_OFFSET + hold_byte] = value;
}

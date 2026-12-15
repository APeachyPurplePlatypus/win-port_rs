//! Units the crown seizes: a power's units left off the map, and everything on a square.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map::on_map;
use crate::map_planes::terrain_is_ocean;
use crate::message_arguments::popup_say;
use crate::nation::is_played_by_a_person;
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_i16};
use crate::text_dialogs::popm;
use crate::unit::{Unit, UnitKind};
use crate::unit_removal::delete_unit;
use crate::unit_table::UNIT_TABLE_CAPACITY;
use crate::unit_type::{self, UnitType};
use crate::window_classes::ReportWindowParts;

const SEIZURE: &[u8] = b"SEIZURE";
const SEIZURE_AT_SEA: &[u8] = b"SEIZURESEA";
const SEIZURE_ON_LAND: &[u8] = b"SEIZURELAND";
const UNIT_NAME_SLOT: i16 = 0;
const FIRST_FIGURE: i16 = 0;
const SECOND_FIGURE: i16 = 1;

fn unit_record(game: &Game, unit: i16, routine: &str) -> Unit {
    *game.units.records.get(unit as usize).unwrap_or_else(|| {
        panic!("{routine} reads unit {unit}, past the {UNIT_TABLE_CAPACITY} the table holds")
    })
}

fn is_ship(kind: UnitKind) -> bool {
    (UnitKind::FIRST_SHIP.0..=UnitKind::LAST_SHIP.0).contains(&kind.0)
}

fn name_the_unit(game: &mut Game, kind: UnitKind, routine: &str) {
    let position = field_position::<UnitType>(i16::from(kind.0), unit_type::NAME_OFFSET);
    let name = table_i16(&game.unit_types, position, routine);
    popup_say(game, UNIT_NAME_SLOT, name);
}

/// The original's `kill_offboard`: removes every unit of `nation` that is off the map,
/// last in the table first, telling of each ship that the crown seizes.
pub fn kill_offboard(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    nation: i16,
    fonts: PopupFonts,
) {
    const ROUTINE: &str = "kill_offboard";
    for unit in (0..game.header.unit_count()).rev() {
        let record = unit_record(game, unit, ROUTINE);
        // The owner is compared as a byte, so only the nation's low byte counts.
        if record.owner_nation() as i8 != nation as i8 {
            continue;
        }
        if on_map(game.map_size, i16::from(record.x()), i16::from(record.y())) {
            continue;
        }
        if is_ship(record.kind()) {
            name_the_unit(game, record.kind(), ROUTINE);
            popm(game, host, controls, report, SEIZURE, FIRST_FIGURE, fonts);
        }
        delete_unit(game, unit);
    }
}

/// The original's `purge_square`: removes every unit on the square at (`x`, `y`) that does
/// not belong to the mother country, last in the table first. A person is told of each of
/// theirs: a ship seized at sea, or a unit seized on land. A land unit on water is taken
/// without a word.
pub fn purge_square(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    x: u8,
    y: u8,
    fonts: PopupFonts,
) {
    const ROUTINE: &str = "purge_square";
    for unit in (0..game.header.unit_count()).rev() {
        let record = unit_record(game, unit, ROUTINE);
        if record.x() != x || record.y() != y {
            continue;
        }
        let owner = record.owner_nation();
        // Compared as bytes, so only the mother country's low byte counts.
        if owner as i8 == game.header.mother_country() as i8 {
            continue;
        }
        if is_played_by_a_person(&game.nation_texts, i16::from(owner), ROUTINE) {
            name_the_unit(game, record.kind(), ROUTINE);
            if !terrain_is_ocean(game, i16::from(x), i16::from(y)) {
                popm(
                    game,
                    host,
                    controls,
                    report,
                    SEIZURE_ON_LAND,
                    SECOND_FIGURE,
                    fonts,
                );
            } else if is_ship(record.kind()) {
                popm(
                    game,
                    host,
                    controls,
                    report,
                    SEIZURE_AT_SEA,
                    FIRST_FIGURE,
                    fonts,
                );
            }
        }
        delete_unit(game, unit);
    }
}

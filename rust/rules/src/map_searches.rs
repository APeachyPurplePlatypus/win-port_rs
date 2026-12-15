//! Finds the colony or the unit on a square from the game's records, telling the player
//! where the map shows one that the records do not hold.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map::on_map;
use crate::map_planes::{is_colony, is_unit};
use crate::message_arguments::{popup_say, set_text_arg_i_1038_86cc};
use crate::nation_words::get_adjective;
use crate::popup_text::PopupFonts;
use crate::text_dialogs::{show_text_dialog_1018_b3d1, show_text_dialog_1038_865b};
use crate::unit_chain::top_unit;
use crate::window_classes::ReportWindowParts;

/// What the searches give when they find nothing.
const NOT_FOUND: i16 = -1;
const COLONY_MISSING_TEXT: &[u8] = b"COLONYFLAG";
const UNIT_MISSING_TEXT: &[u8] = b"UNITFLAG";
/// The name slot and the message numbers the report of a missing unit fills in.
const NATION_SLOT: i16 = 0;
const COLUMN_NUMBER: i16 = 0;
const ROW_NUMBER: i16 = 1;

/// The original's `find_colony`: the first colony recorded on the square where the map shows
/// a European colony on it, or -1. Where the map shows one and none is recorded there, the
/// player is told so.
pub fn find_colony(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    x: i16,
    y: i16,
    fonts: PopupFonts,
) -> i16 {
    if is_colony(game, x, y) < 0 {
        return NOT_FOUND;
    }
    let found = first_colony_on(game, x, y);
    if found == NOT_FOUND {
        show_text_dialog_1018_b3d1(game, host, controls, report, COLONY_MISSING_TEXT, fonts);
    }
    found
}

/// The original's `top_unit_in_square`: the unit at the top of the stack of the first unit
/// recorded on the square, or -1. On the map, a square the map shows no unit on is not
/// searched; where the map shows units and none is recorded there, the player is told whose
/// they are and where.
pub fn top_unit_in_square(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    x: i16,
    y: i16,
    fonts: PopupFonts,
) -> i16 {
    let is_on_the_map = on_map(game.map_size, x, y);
    if is_on_the_map && is_unit(game, x, y) < 0 {
        return NOT_FOUND;
    }
    let top = top_unit(&game.units, first_unit_on(game, x, y));
    if top < 0 && is_on_the_map {
        report_missing_unit(game, host, controls, report, x, y, fonts);
    }
    top
}

fn report_missing_unit(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    x: i16,
    y: i16,
    fonts: PopupFonts,
) {
    set_text_arg_i_1038_86cc(&mut game.message_arguments, COLUMN_NUMBER, x);
    set_text_arg_i_1038_86cc(&mut game.message_arguments, ROW_NUMBER, y);
    let adjective = get_adjective(game, is_unit(game, x, y));
    popup_say(game, NATION_SLOT, adjective);
    show_text_dialog_1038_865b(game, host, controls, report, UNIT_MISSING_TEXT, fonts);
}

/// The first of the game's colonies recorded on the square, the square's coordinates taken
/// as bytes, or -1.
fn first_colony_on(game: &Game, x: i16, y: i16) -> i16 {
    let colony_count = game.header.colony_count();
    (0..colony_count)
        .find(|&index| {
            let colony = record_at(&game.colonies, index, "find_colony");
            colony.x() == x as u8 && colony.y() == y as u8
        })
        .unwrap_or(NOT_FOUND)
}

/// The first of the game's units recorded on the square, the square's coordinates taken as
/// bytes, or -1.
fn first_unit_on(game: &Game, x: i16, y: i16) -> i16 {
    let unit_count = game.header.unit_count();
    (0..unit_count)
        .find(|&index| {
            let unit = record_at(&game.units.records, index, "top_unit_in_square");
            unit.x() == x as u8 && unit.y() == y as u8
        })
        .unwrap_or(NOT_FOUND)
}

/// Panics, naming `routine`, when the count of records runs past the table: the original
/// would read whatever lies after it.
fn record_at<'table, Record>(table: &'table [Record], index: i16, routine: &str) -> &'table Record {
    table.get(index as usize).unwrap_or_else(|| {
        panic!(
            "{routine} reads record {index}, past the {} the table holds",
            table.len()
        )
    })
}

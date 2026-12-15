//! Draws units on the map window at their squares, solid or blinking with the selected unit.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_planes::site_get;
use crate::map_searches::find_colony;
use crate::map_view::conform_to_view;
use crate::nation::{NationControl, EUROPEAN_NATION_COUNT};
use crate::popup_text::PopupFonts;
use crate::unit::Unit;
use crate::unit_facts::{unit_is_active, unit_record};
use crate::unit_piece::piece_draw_noport;
use crate::unit_table::unit_before_the_table;
use crate::window_classes::ReportWindowParts;

/// Marks the unit's picture as one of a stack of several.
const STACK_SHOWN: i16 = 0x80;
/// Asks for the first ship on the unit's square to be shown in its place.
const SHIP_WANTED: i16 = 0x40;
/// Marks the unit as another nation's than the one viewing.
const SOMEONE_ELSES: i16 = 0x20;

/// The original's `GenerateUnitStack`: draws a unit on the map, centred across its square
/// and hanging from its top. The arrived unit's normal frame (`active` without `blink`)
/// draws nothing, and outside its blink a unit standing in a colony is left to the colony's
/// picture.
#[allow(clippy::too_many_arguments)]
pub fn generate_unit_stack(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit_index: i16,
    active: i16,
    blink: i16,
    fonts: PopupFonts,
) {
    let is_active = active != 0;
    let is_blinking = blink != 0;
    if is_active && !is_blinking {
        return;
    }
    let unit = *unit_record(game, unit_index);
    let (column, row) = (i16::from(unit.x()), i16::from(unit.y()));
    if !is_active || !is_blinking {
        let colony = find_colony(game, host, controls, report, column, row, fonts);
        if colony >= 0 {
            return;
        }
    }

    let mut flags = if is_active {
        STACK_SHOWN
    } else {
        STACK_SHOWN | SHIP_WANTED
    };
    if unit.owner_nation() != game.header.view_nation() as u8 {
        flags |= SOMEONE_ELSES;
    }
    let view = &game.view;
    let left = column
        .wrapping_sub(view.first_column)
        .wrapping_mul(view.square_width);
    let top = row
        .wrapping_sub(view.first_row)
        .wrapping_mul(view.square_height);
    let x = (view.square_width >> 1).wrapping_add(left);
    piece_draw_noport(game, host, unit_index, flags, x, top);
}

/// The selected unit's ways of being drawn, as `GenerateUnitStack`'s two flags: solid; the
/// frame its blink hides it in, which draws nothing; and the frame it is shown in.
const SOLID: (i16, i16) = (0, 0);
const BLINK_HIDDEN: (i16, i16) = (1, 0);
const BLINK_SHOWN: (i16, i16) = (1, 1);

/// The original's `GenerateActiveUnit`: draws the selected unit. While it blinks it is drawn
/// only when `blink` is set; otherwise it is drawn solid.
pub fn generate_active_unit(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    blink: i16,
    fonts: PopupFonts,
) {
    let mut draw_selected = |game: &mut Game, (active, blinking): (i16, i16)| {
        let selected = game.header.selected_unit();
        generate_unit_stack(
            game, host, controls, report, selected, active, blinking, fonts,
        );
    };
    if !game.is_unit_blinking {
        draw_selected(game, SOLID);
        return;
    }
    draw_selected(game, BLINK_HIDDEN);
    if blink != 0 {
        draw_selected(game, BLINK_SHOWN);
    }
}

/// Asks `GenerateActiveUnit` to draw the frame a blinking unit is shown in.
const WITH_BLINK_SHOWN: i16 = 1;
const PLAYING_NORMALLY: i16 = 0;
const NO_UNIT_SELECTED: i16 = -1;

/// The original's `GenerateUnit`: draws a unit on the map. Every unit on the square of the
/// selected unit, while a human player is giving that unit its orders, is drawn as the
/// selected unit is; any other unit is drawn solid.
pub fn generate_unit(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit_index: i16,
    fonts: PopupFonts,
) {
    if is_on_square_given_orders(game, unit_index) {
        generate_active_unit(game, host, controls, report, WITH_BLINK_SHOWN, fonts);
    } else {
        let (active, blink) = SOLID;
        generate_unit_stack(
            game, host, controls, report, unit_index, active, blink, fonts,
        );
    }
}

/// Whether the unit stands on the square of the selected unit while a human player is
/// giving that unit its orders.
fn is_on_square_given_orders(game: &Game, unit_index: i16) -> bool {
    let is_playing_normally =
        game.header.view_mode() == PLAYING_NORMALLY && !game.is_autoplay && game.debug_mode == 0;
    if !is_playing_normally {
        return false;
    }
    let selected_index = game.header.selected_unit();
    // BUG(1995) B131: with no unit selected, unit -1 is read, the last bytes of the colony
    // table.
    let selected = if selected_index == NO_UNIT_SELECTED {
        unit_before_the_table(&game.colonies)
    } else {
        selected_unit(game, "GenerateUnit")
    };
    let nation = selected.owner_nation();
    let is_human_power = nation < EUROPEAN_NATION_COUNT
        && game.nation_texts[usize::from(nation)].control() == NationControl::HUMAN;
    if !is_human_power || !unit_is_active(game, selected_index) {
        return false;
    }
    let unit = unit_record(game, unit_index);
    unit.x() == selected.x() && unit.y() == selected.y()
}

/// The selected unit's record; a selected unit past the unit table stops with a message
/// naming the routine.
pub(crate) fn selected_unit(game: &Game, routine: &str) -> Unit {
    let selected_index = game.header.selected_unit();
    *game
        .units
        .records
        .get(selected_index as usize)
        .unwrap_or_else(|| {
            panic!("{routine} reads selected unit {selected_index}, past the unit table")
        })
}

/// How far a nation's bit is moved up, both in a square's site byte, where it says the nation
/// has seen the square, and in a unit's flags, where it says the nation has seen the unit.
const SEEN_BITS_SHIFT: u16 = 4;

/// The original's `GenerateUnits`: draws the units over the whole of the view, as
/// [`generate_units_region`] draws them over a rectangle.
pub fn generate_units(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let view = game.view;
    generate_units_region(
        game,
        host,
        controls,
        report,
        view.first_column,
        view.first_row,
        view.columns,
        view.rows,
        fonts,
    );
}

/// The original's `GenerateUnitsRegion`: draws the unit at the head of each stack inside a
/// rectangle of the map, clipped to the view, that the viewing nation can see: its own units
/// where it has seen the square, others where it has seen the unit, or every unit while the
/// whole map is shown.
#[allow(clippy::too_many_arguments)]
pub fn generate_units_region(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    first_column: i16,
    first_row: i16,
    columns: i16,
    rows: i16,
    fonts: PopupFonts,
) {
    let (mut left, mut top) = (first_column, first_row);
    let mut right = first_column.wrapping_add(columns).wrapping_sub(1);
    let mut bottom = first_row.wrapping_add(rows).wrapping_sub(1);
    conform_to_view(&game.view, &mut left, &mut top, &mut right, &mut bottom);
    let viewer = game.header.view_nation() as u8;
    let seen_bit = seen_bit_of(viewer);

    let mut unit_index = 0;
    while unit_index < game.header.unit_count() {
        let unit = *unit_record(game, unit_index);
        let (column, row) = (i16::from(unit.x()), i16::from(unit.y()));
        let is_inside = (left..=right).contains(&column) && (top..=bottom).contains(&row);
        if unit.unit_above() < 0 && is_inside {
            let is_seen = if unit.owner_nation() == viewer {
                site_get(game, column, row) & seen_bit != 0
            } else {
                unit.owner_and_flags() & seen_bit != 0
            };
            if is_seen || game.header.is_whole_map_shown() {
                generate_unit(game, host, controls, report, unit_index, fonts);
            }
        }
        unit_index += 1;
    }
}

/// A nation's bit among the seen bits; nations past the four powers have none.
fn seen_bit_of(nation: u8) -> u8 {
    let nation_bit = 1u16.checked_shl(u32::from(nation)).unwrap_or(0);
    (nation_bit << SEEN_BITS_SHIFT) as u8
}

//! The colony screen's strip of the units on the colony's square that carry no cargo.

use crate::colony_facts::get_production_name;
use crate::control_chain::Controls;
use crate::current::set_colony;
use crate::drawing::Port;
use crate::drawn_icons::icon;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::icon::unit_icon;
use crate::map_searches::top_unit_in_square;
use crate::popup_text::PopupFonts;
use crate::screen_area::Rect;
use crate::screen_windows::{ColonyWindow, ScreenPicture};
use crate::text::{append_text, strings, terminated_text, TERMINATOR};
use crate::unit_chain::next_unit;
use crate::unit_piece::piece_draw;
use crate::unit_type::{unit_type_byte, HOLDS_OFFSET};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "ColonyWin_DrawColonyUnits";

/// The line over the strip: its colour, where it is written and how.
const LABEL_COLOR: u8 = 0x39;
const LABEL_ACROSS: i16 = 0x1fb;
const LABEL_DOWN: i16 = 0x118;
const LABEL_ALIGNMENT: i16 = 0;
const LINE_BYTES: usize = 0x50;
const COLONY_MISC_SQUARE_LABEL: usize = 1;

const WHOLE_SIZE: (i16, i16) = (1, 1);
const PORTRAIT_SIZE: (i16, i16) = (3, 8);
const PIECE_FLAGS: i16 = 0;
const PIECE_WITH_BOYCOTT: i16 = 0x64;
/// A piece is drawn this far right of its place in the first row.
const PIECE_ACROSS: i16 = 0x12;

/// The strip's rows, from the bottom up: a few pieces, then two rows of many small
/// portraits. Units past the last row are not drawn.
const ROWS: [UnitRow; 3] = [
    UnitRow {
        down: 0x15b,
        units: 5,
        apart: 0x22,
    },
    UnitRow {
        down: 0x13f,
        units: 0x11,
        apart: 0xa,
    },
    UnitRow {
        down: 0x12e,
        units: 0x11,
        apart: 0xa,
    },
];
const ROW_LEFT: i16 = 0x1aa;

/// The box around the picked unit: around its piece in the first row, around its portrait
/// in the others.
const PICKED_COLOR: u8 = 0xfa;
const PIECE_BOX_SIDE: i16 = 0x20;
const PORTRAIT_BOX_HALF_WIDTH: i16 = 5;
const PORTRAIT_BOX_HEIGHT: i16 = 10;

struct UnitRow {
    down: i16,
    units: i16,
    apart: i16,
}

/// The original's `ColonyWin_DrawColonyUnits`: draws the units on the colony's square that
/// carry no cargo, in rows over the colony screen's picture, the picked one boxed unless a
/// scout is visiting, and writes a line over them: what the colony is building while a
/// scout visits, a fixed word otherwise. The screen's colony becomes the current one.
#[allow(clippy::too_many_arguments)]
pub fn colony_win_draw_colony_units(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    colony_screen: &ScreenPicture,
    window: &ColonyWindow,
    fonts: PopupFonts,
) {
    let port = colony_screen.window_port;
    let frame = colony_screen.shown_at;
    host.reset_clip(port);
    set_colony(game, window.colony);
    write_label(game, host, port, frame, window);
    let (x, y) = colony_square(game, window);
    let mut unit = top_unit_in_square(game, host, controls, report, x, y, fonts);
    host.set_sprite_scale(WHOLE_SIZE.0, WHOLE_SIZE.1);
    let mut row = 0;
    let mut in_row = 0;
    let mut across = ROW_LEFT;
    let mut shown = 0;
    while unit >= 0 {
        if !carries_cargo(game, unit) {
            let down = ROWS[row].down;
            draw_unit(game, host, port, frame, unit, row, across, down);
            if shown == game.colony_square_picked && game.scout_visit == 0 {
                box_picked_unit(host, port, frame, row, across, down);
            }
            across = across.wrapping_add(ROWS[row].apart);
            in_row += 1;
            if in_row >= ROWS[row].units {
                in_row = 0;
                row += 1;
                if row >= ROWS.len() {
                    break;
                }
                across = ROW_LEFT;
            }
            shown += 1;
        }
        unit = next_unit(&game.units, unit);
    }
    host.set_sprite_scale(WHOLE_SIZE.0, WHOLE_SIZE.1);
}

/// What the colony is building while a scout visits; a fixed word otherwise.
fn write_label(
    game: &Game,
    drawing: &mut impl Drawing,
    port: &Port,
    frame: &Rect,
    window: &ColonyWindow,
) {
    let mut label = [TERMINATOR; LINE_BYTES];
    let text = if game.scout_visit != 0 {
        let item = i16::from(colony_record(game, window).construction_item() as i8);
        append_text(&mut label, get_production_name(game, item), ROUTINE);
        terminated_text(&label, 0, ROUTINE)
    } else {
        let word = game.data_words.colony_misc[COLONY_MISC_SQUARE_LABEL];
        strings(&game.text_pool, word)
    };
    drawing.set_text_color(LABEL_COLOR);
    drawing.draw_text(
        port,
        &game.fonts.report_small,
        text,
        frame.left.wrapping_add(LABEL_ACROSS),
        frame.top.wrapping_add(LABEL_DOWN),
        LABEL_ALIGNMENT,
    );
}

fn colony_square(game: &Game, window: &ColonyWindow) -> (i16, i16) {
    let colony = colony_record(game, window);
    (i16::from(colony.x()), i16::from(colony.y()))
}

fn colony_record<'game>(game: &'game Game, window: &ColonyWindow) -> &'game crate::colony::Colony {
    usize::try_from(window.colony)
        .ok()
        .and_then(|colony| game.colonies.get(colony))
        .unwrap_or_else(|| panic!("{ROUTINE} reads colony {}", window.colony))
}

fn carries_cargo(game: &Game, unit: i16) -> bool {
    let record = usize::try_from(unit)
        .ok()
        .and_then(|unit| game.units.records.get(unit))
        .unwrap_or_else(|| panic!("{ROUTINE} reads unit {unit}"));
    unit_type_byte(&game.unit_types, record.kind(), HOLDS_OFFSET, ROUTINE) > 0
}

/// A piece in the first row, a small portrait in the others.
#[allow(clippy::too_many_arguments)]
fn draw_unit(
    game: &mut Game,
    drawing: &mut impl Drawing,
    port: &Port,
    frame: &Rect,
    unit: i16,
    row: usize,
    across: i16,
    down: i16,
) {
    let top = frame.top.wrapping_add(down);
    if row == 0 {
        let left = frame.left.wrapping_add(across).wrapping_add(PIECE_ACROSS);
        piece_draw(
            game,
            drawing,
            port,
            unit,
            PIECE_FLAGS,
            left,
            top,
            PIECE_WITH_BOYCOTT,
        );
        return;
    }
    drawing.set_sprite_scale(PORTRAIT_SIZE.0, PORTRAIT_SIZE.1);
    let portrait = icon(game, unit_icon(game, unit), ROUTINE);
    drawing.draw_sprite(portrait, port, frame.left.wrapping_add(across), top);
    drawing.set_sprite_scale(WHOLE_SIZE.0, WHOLE_SIZE.1);
}

fn box_picked_unit(
    drawing: &mut impl Drawing,
    port: &Port,
    frame: &Rect,
    row: usize,
    across: i16,
    down: i16,
) {
    drawing.set_text_color(PICKED_COLOR);
    let outline = if row == 0 {
        Rect {
            left: across.wrapping_sub(1),
            top: down.wrapping_sub(1),
            right: across.wrapping_add(PIECE_BOX_SIDE),
            bottom: down.wrapping_add(PIECE_BOX_SIDE),
        }
    } else {
        Rect {
            left: across.wrapping_sub(PORTRAIT_BOX_HALF_WIDTH),
            top: down,
            right: across.wrapping_add(PORTRAIT_BOX_HALF_WIDTH),
            bottom: down.wrapping_add(PORTRAIT_BOX_HEIGHT),
        }
    };
    let outline = Rect {
        left: outline.left.wrapping_add(frame.left),
        top: outline.top.wrapping_add(frame.top),
        right: outline.right.wrapping_add(frame.left),
        bottom: outline.bottom.wrapping_add(frame.top),
    };
    drawing.draw_rect(port, &outline);
}

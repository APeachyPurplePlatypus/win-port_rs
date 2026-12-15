//! The colony screen's rows of people: those working in a building, and the colonists
//! standing on the colony's square.

use crate::colony_people::{get_job, job_count};
use crate::control_chain::Controls;
use crate::current::set_colony;
use crate::drawing::{sprite_width_1010_e60f, Port};
use crate::drawn_icons::{piece_icon_draw, WITH_DARK_SHADOW, WITH_PICTURE, WITH_SHADOW};
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::icon::get_icon;
use crate::icon_row::{compute_icon_row, IconRowPlace};
use crate::map_searches::top_unit_in_square;
use crate::popup_text::PopupFonts;
use crate::screen_area::Rect;
use crate::screen_windows::ColonyWindow;
use crate::unit_chain::{guy_number_of_unit, next_unit};
use crate::unit_facts::is_colonist;
use crate::window_classes::ReportWindowParts;

/// How many kinds of slot a building's row of people can stand in.
pub const SLOT_KINDS: usize = 5;

const ROUTINE: &str = "ColonyWin_DrawIndividual";
/// Added to a job's number for the picture its row is laid out by.
const JOB_ROW_PICTURE_BASE: i16 = 0x52;
/// The style the row is laid out in.
const ROW_STYLE: i16 = 2;
/// How far below the row's top each picture is drawn.
const PICTURE_DROP: i16 = 1;
/// The box around the chosen colonist's picture in a building, which reaches further to
/// the left and to the right of the picture's middle than half the picture, and how tall
/// any such box is.
const WORKER_MARGINS: SelectionMargins = SelectionMargins { left: 4, right: 1 };
const SELECTION_HEIGHT: i16 = 0x20;

/// How much wider the box around the chosen colonist's picture reaches to the left and to
/// the right of the picture's middle than half the picture.
#[derive(Clone, Copy)]
struct SelectionMargins {
    left: i16,
    right: i16,
}

/// The original's `ColonyWin_DrawIndividual`: draws the colony's people who do `job` in
/// a row at a place in the colony window, laid out across the width of the slot, each
/// with its shadow, and boxes the chosen colonist's picture.
#[allow(clippy::too_many_arguments)]
pub fn colony_win_draw_individual(
    game: &mut Game,
    drawing: &mut impl Drawing,
    window_port: &Port,
    frame: &Rect,
    window: &ColonyWindow,
    job: i16,
    x: i16,
    y: i16,
    slot: i16,
) {
    set_colony(game, window.colony);
    let count = job_count(game, job);
    let span = slot_span(game, slot);
    let place = IconRowPlace {
        span,
        wider_span: span,
        style: ROW_STYLE,
    };
    let mut across = x;
    let picture = job.wrapping_add(JOB_ROW_PICTURE_BASE);
    let row = compute_icon_row(game, picture, count, count, &mut across, place);
    let top = frame.top.wrapping_add(y);
    for person in 0..population_of(game, window.colony) {
        if get_job(game, person) != job {
            continue;
        }
        let picture = get_icon(game, person);
        let left = frame.left.wrapping_add(across);
        let parts = WITH_SHADOW | WITH_PICTURE | WITH_DARK_SHADOW;
        let picture_top = top.wrapping_add(PICTURE_DROP);
        piece_icon_draw(
            game,
            drawing,
            window_port,
            picture,
            left,
            picture_top,
            parts,
        );
        if person == game.selected_colonist {
            draw_selection_box(
                game,
                drawing,
                window_port,
                picture,
                left,
                top,
                WORKER_MARGINS,
            );
        }
        across = across.wrapping_add(row.step);
    }
}

fn slot_span(game: &Game, slot: i16) -> i16 {
    usize::try_from(slot)
        .ok()
        .and_then(|slot| game.slot_spans.get(slot))
        .copied()
        .unwrap_or_else(|| panic!("{ROUTINE} reads the span of slot {slot} of {SLOT_KINDS}"))
}

fn population_of(game: &Game, colony: i16) -> i16 {
    let colony_record = usize::try_from(colony)
        .ok()
        .and_then(|colony| game.colonies.get(colony))
        .unwrap_or_else(|| panic!("{ROUTINE} reads the people of colony {colony}"));
    i16::from(colony_record.population())
}

fn draw_selection_box(
    game: &Game,
    drawing: &mut impl Drawing,
    window_port: &Port,
    picture: i16,
    middle: i16,
    top: i16,
    margins: SelectionMargins,
) {
    let half_width = sprite_width_1010_e60f(&game.icon_sprites[picture as usize]) >> 1;
    drawing.set_text_color(game.text_color);
    let selection = Rect {
        left: middle.wrapping_sub(half_width).wrapping_sub(margins.left),
        top,
        right: half_width.wrapping_add(middle).wrapping_add(margins.right),
        bottom: top.wrapping_add(SELECTION_HEIGHT),
    };
    drawing.draw_rect(window_port, &selection);
}

const FORT_ROUTINE: &str = "ColonyWin_DrawFort";
/// The picture the row of colonists on the colony's square is laid out by.
const SQUARE_ROW_PICTURE: i16 = 0x67;
/// The slot whose span the row of colonists on the colony's square is laid out in.
const SQUARE_ROW_SLOT: i16 = 3;
/// The chosen colonist's box on the colony's square is as wide as its picture.
const NO_MARGINS: SelectionMargins = SelectionMargins { left: 0, right: 0 };

/// The original's `ColonyWin_DrawFort`: draws the colonists standing on the colony's square
/// in a row at a place in the colony window, laid out for `count` of them across the
/// width of a slot, each with its shadow, and boxes the chosen colonist's picture. Only as
/// many as the square is counted to hold are drawn.
#[allow(clippy::too_many_arguments)]
pub fn colony_win_draw_fort(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    window_port: &Port,
    frame: &Rect,
    window: &ColonyWindow,
    x: i16,
    y: i16,
    count: i16,
    fonts: PopupFonts,
) {
    set_colony(game, window.colony);
    let span = slot_span(game, SQUARE_ROW_SLOT);
    let place = IconRowPlace {
        span,
        wider_span: span,
        style: ROW_STYLE,
    };
    let mut across = x;
    let row = compute_icon_row(game, SQUARE_ROW_PICTURE, count, count, &mut across, place);
    let (column, row_on_map) = square_of_colony(game, window.colony);
    let top = frame.top.wrapping_add(y);
    let mut colonists_met: i16 = 0;
    let mut unit = top_unit_in_square(game, host, controls, report, column, row_on_map, fonts);
    while unit >= 0 {
        if is_colonist(game, unit) {
            colonists_met = colonists_met.wrapping_add(1);
            if colonists_met <= game.colony_square_colonists {
                let colonist = guy_number_of_unit(game, unit);
                let picture = get_icon(game, colonist);
                let left = frame.left.wrapping_add(across);
                let parts = WITH_SHADOW | WITH_PICTURE | WITH_DARK_SHADOW;
                piece_icon_draw(game, host, window_port, picture, left, top, parts);
                if colonist == game.selected_colonist {
                    draw_selection_box(game, host, window_port, picture, left, top, NO_MARGINS);
                }
                across = across.wrapping_add(row.step);
            }
        }
        unit = next_unit(&game.units, unit);
    }
}

fn square_of_colony(game: &Game, colony: i16) -> (i16, i16) {
    let colony_record = usize::try_from(colony)
        .ok()
        .and_then(|colony| game.colonies.get(colony))
        .unwrap_or_else(|| panic!("{FORT_ROUTINE} reads the square of colony {colony}"));
    (i16::from(colony_record.x()), i16::from(colony_record.y()))
}

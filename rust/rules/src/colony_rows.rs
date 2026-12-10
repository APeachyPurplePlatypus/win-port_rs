//! The colony screen's rows of the people working in a building.

use crate::colony_people::{get_job, job_count};
use crate::current::set_colony;
use crate::drawing::{sprite_width_1010_e60f, Port};
use crate::drawn_icons::{piece_icon_draw, WITH_DARK_SHADOW, WITH_PICTURE, WITH_SHADOW};
use crate::game::Game;
use crate::host::Drawing;
use crate::icon::get_icon;
use crate::icon_row::{compute_icon_row, IconRowPlace};
use crate::screen_area::Rect;
use crate::screen_windows::ColonyWindow;

/// How many kinds of slot a building's row of people can stand in.
pub const SLOT_KINDS: usize = 5;

const ROUTINE: &str = "ColonyWin_DrawIndividual";
/// Added to a job's number for the picture its row is laid out by.
const JOB_ROW_PICTURE_BASE: i16 = 0x52;
/// The style the row is laid out in.
const ROW_STYLE: i16 = 2;
/// How far below the row's top each picture is drawn.
const PICTURE_DROP: i16 = 1;
/// The box around the chosen colonist's picture: how much wider it reaches to the left
/// and to the right of the picture's middle than half the picture, and how tall it is.
const SELECTION_LEFT_MARGIN: i16 = 4;
const SELECTION_RIGHT_MARGIN: i16 = 1;
const SELECTION_HEIGHT: i16 = 0x20;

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
            draw_selection_box(game, drawing, window_port, picture, left, top);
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
) {
    let half_width = sprite_width_1010_e60f(&game.icon_sprites[picture as usize]) >> 1;
    drawing.set_text_color(game.text_color);
    let selection = Rect {
        left: middle
            .wrapping_sub(half_width)
            .wrapping_sub(SELECTION_LEFT_MARGIN),
        top,
        right: half_width
            .wrapping_add(middle)
            .wrapping_add(SELECTION_RIGHT_MARGIN),
        bottom: top.wrapping_add(SELECTION_HEIGHT),
    };
    drawing.draw_rect(window_port, &selection);
}

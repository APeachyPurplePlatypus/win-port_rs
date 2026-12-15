//! The labour adviser's report: how many colonists of each trade a power has, a row for
//! each trade, which a click opens in detail.

use crate::colonist::{
    colonist_icon, COLONIST, COLONIST_FROM_DOCKS, DRAGOON, EXPERT_NAME_OFFSET,
    SPECIALTY_RECORD_BYTES,
};
use crate::colony_people::get_specialty;
use crate::current::{set_colony, set_europe};
use crate::drawing::{font_height_1058_be4f, port_width_1058_be8e, Font, Port};
use crate::event_table::{set_on_lclick_1058_bdb7, set_on_mousemove_1058_bf13, Handler};
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::labor_detail::MISC_LABOR_ADVISOR_REPORT;
use crate::message_buffer::{message_buf_1058_bec6, message_buf_clear, say_number_1058_bede};
use crate::record::table_i16;
use crate::screen_area::{rect_height_1058_bd4c, rect_width_1058_bd2d, Rect};
use crate::text::{say_string, strings, terminated_text};
use crate::unit_facts::is_colonist;
use crate::window_classes::ReportWindowParts;
use crate::window_object::{LaborRows, LABOR_ROW_COUNT};
use crate::window_system::msget_text_length_1058_be29;

const ROUTINE: &str = "ReportWin_ReportsLabor";

/// The original's `ReportWin_OnLaborClick`, which the report has a left click call.
pub const REPORT_WIN_ON_LABOR_CLICK: Handler = Handler(0x1058_3b14);
/// The original's `ReportWin_OnLaborMouseMove`, which the report has a move of the mouse
/// call.
pub const REPORT_WIN_ON_LABOR_MOUSE_MOVE: Handler = Handler(0x1058_31fd);

/// The speciality that the report, like the Pedia's list of specialities, leaves out.
const UNLISTED_SPECIALTY: i16 = 0x12;

const TITLE_COLOR: u8 = 0xf9;
const TITLE_DOWN: i16 = 18;
const TITLE_ALIGNMENT: i16 = 16;
const ROW_TEXT_COLOR: u8 = 0;
const NAME_ALIGNMENT: i16 = 1;
const COUNT_ALIGNMENT: i16 = 0;
const SHADOW_MODE: u8 = 0;
const FULL_SIZE: (i16, i16) = (1, 1);

const FIRST_ROW_ACROSS: i16 = 25;
const FIRST_ROW_DOWN: i16 = 40;
const COLUMN_WIDTH: i16 = 210;
const ROW_HEIGHT: i16 = 37;
/// How many rows the first column holds; each later one holds one more, the last all the
/// rest.
const ROWS_IN_THE_FIRST_COLUMN: i16 = 8;
const LAST_COLUMN: i16 = 2;
/// How far left of a row's picture its clickable area starts.
const AREA_LEFT_OF_THE_ROW: i16 = 15;
const SHADOW_LEFT_OF_THE_PICTURE: i16 = 3;
const NAME_RIGHT_OF_THE_ROW: i16 = 20;
const NAME_DOWN: i16 = 7;
const GAP_BELOW_THE_NAME: i16 = 1;
const COUNT_RIGHT_OF_THE_ROW: i16 = 47;

/// The original's `ReportWin_ReportsLabor`: makes the power current and shows its labour
/// adviser's report: how many colonists of each trade it has, in its colonies and as units,
/// each trade as a row with its picture, its expert's name and its count, and has a click
/// on a row open it in detail. The plain colonists from the docks are counted, and drawn,
/// with the other plain colonists. The rows' places and counts are kept for the click; a
/// row not drawn has the report's width for its left and its height for its top.
///
/// Panics for a colonist whose speciality is past the report's rows.
pub fn report_win_reports_labor(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    report: &mut ReportWindowParts,
    nation: i16,
) {
    let (numerator, denominator) = FULL_SIZE;
    host.set_sprite_scale(numerator, denominator);
    set_europe(game, nation);
    let port = report.child.window.port;
    let frame = report.child.frame.rect;
    draw_the_title(game, host, &port, &frame);
    let rows = &mut report.report.labor_rows;
    rows.counts = [0; LABOR_ROW_COUNT];
    rows.lefts = [rect_width_1058_bd2d(&frame); LABOR_ROW_COUNT];
    rows.tops = [rect_height_1058_bd4c(&frame); LABOR_ROW_COUNT];
    count_the_colonists(game, rows, nation);
    let from_the_docks = rows.counts[COLONIST_FROM_DOCKS as usize];
    let colonists = &mut rows.counts[COLONIST as usize];
    *colonists = colonists.wrapping_add(from_the_docks);
    draw_the_rows(game, host, &port, &frame, rows);
    let table = &mut report.child.window.table;
    set_on_mousemove_1058_bf13(table, REPORT_WIN_ON_LABOR_MOUSE_MOVE);
    set_on_lclick_1058_bdb7(table, REPORT_WIN_ON_LABOR_CLICK);
}

fn draw_the_title(game: &Game, host: &mut impl Drawing, port: &Port, frame: &Rect) {
    host.set_text_color(TITLE_COLOR);
    host.draw_text(
        port,
        &game.fonts.report,
        strings(&game.text_pool, game.misc_words[MISC_LABOR_ADVISOR_REPORT]),
        port_width_1058_be8e(port) / 2,
        frame.top.wrapping_add(TITLE_DOWN),
        TITLE_ALIGNMENT,
    );
}

/// Counts the power's colonists by speciality: the people of its colonies, making each
/// colony current in turn, and its colonist units.
fn count_the_colonists(game: &mut Game, rows: &mut LaborRows, nation: i16) {
    let nation = nation as u8;
    for colony in 0..game.header.colony_count() {
        set_colony(game, colony);
        let record = &game.colonies[game.current.colony_record];
        if record.nation() != nation {
            continue;
        }
        for person in 0..i16::from(record.population()) {
            count_one(rows, get_specialty(game, person));
        }
    }
    for unit in 0..game.header.unit_count() {
        let record = game
            .units
            .records
            .get(unit as usize)
            .unwrap_or_else(|| panic!("{ROUTINE} counts unit {unit}, past the unit table"));
        if record.owner_nation() != nation {
            continue;
        }
        let specialty = i16::from(record.specialty().0);
        if is_colonist(game, unit) {
            count_one(rows, specialty);
        }
    }
}

fn count_one(rows: &mut LaborRows, specialty: i16) {
    let count = usize::try_from(specialty)
        .ok()
        .and_then(|row| rows.counts.get_mut(row))
        .unwrap_or_else(|| {
            panic!("{ROUTINE} counts a colonist of speciality {specialty}, past its rows")
        });
    *count = count.wrapping_add(1);
}

/// The speciality drawn in a row's turn, if any: the plain colonists are drawn last, in the
/// turn of those from the docks.
fn specialty_drawn_in_turn(turn: i16) -> Option<i16> {
    match turn {
        UNLISTED_SPECIALTY | COLONIST | DRAGOON => None,
        COLONIST_FROM_DOCKS => Some(COLONIST),
        _ => Some(turn),
    }
}

fn draw_the_rows(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    frame: &Rect,
    rows: &mut LaborRows,
) {
    let mut across = FIRST_ROW_ACROSS;
    let mut down = FIRST_ROW_DOWN;
    let mut rows_in_the_column = 0;
    let mut column = 0;
    for turn in 0..LABOR_ROW_COUNT as i16 {
        let Some(specialty) = specialty_drawn_in_turn(turn) else {
            continue;
        };
        let row = specialty as usize;
        let left = frame.left.wrapping_add(across);
        let top = frame.top.wrapping_add(down);
        rows.lefts[row] = left.wrapping_sub(AREA_LEFT_OF_THE_ROW);
        rows.tops[row] = top;
        draw_the_picture(game, host, port, specialty, (left, top));
        let name_down = draw_the_expert_name(game, host, port, specialty, (left, top));
        let count_across = frame
            .left
            .wrapping_add(across.wrapping_add(COUNT_RIGHT_OF_THE_ROW));
        draw_the_count(
            game,
            host,
            port,
            rows.counts[row],
            (count_across, name_down),
        );
        down = down.wrapping_add(ROW_HEIGHT);
        rows_in_the_column += 1;
        let column_holds = ROWS_IN_THE_FIRST_COLUMN + i16::from(column != 0);
        if rows_in_the_column >= column_holds && column < LAST_COLUMN {
            rows_in_the_column = 0;
            column += 1;
            down = FIRST_ROW_DOWN;
            across = across.wrapping_add(COLUMN_WIDTH);
        }
    }
}

fn draw_the_picture(
    game: &Game,
    host: &mut impl Drawing,
    port: &Port,
    specialty: i16,
    (left, top): (i16, i16),
) {
    let picture = &game.icon_sprites[colonist_icon(specialty) as usize];
    host.set_text_color(ROW_TEXT_COLOR);
    host.draw_sprite_shape(
        picture,
        port,
        left.wrapping_sub(SHADOW_LEFT_OF_THE_PICTURE),
        top,
        SHADOW_MODE,
    );
    host.draw_sprite(picture, port, left, top);
}

/// Draws the name of the speciality's expert to the right of the row's picture, and gives
/// how far down the line under it is.
fn draw_the_expert_name(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    specialty: i16,
    (left, top): (i16, i16),
) -> i16 {
    let font = game.fonts.heading;
    let position = i32::from(specialty) * SPECIALTY_RECORD_BYTES as i32 + EXPERT_NAME_OFFSET as i32;
    let expert = table_i16(&game.specialties, position, ROUTINE);
    message_buf_clear(&mut game.message_buffer);
    say_string(
        message_buf_1058_bec6(&mut game.message_buffer),
        &game.text_pool,
        expert,
    );
    let name = terminated_text(&game.message_buffer.text, 0, ROUTINE);
    // The original measures the name for a place after it that nothing is drawn at.
    let _unused_name_width = msget_text_length_1058_be29(host, &font, name);
    host.set_text_color(ROW_TEXT_COLOR);
    let name_down = top.wrapping_add(NAME_DOWN);
    host.draw_text(
        port,
        &font,
        name,
        left.wrapping_add(NAME_RIGHT_OF_THE_ROW),
        name_down,
        NAME_ALIGNMENT,
    );
    name_down
        .wrapping_add(font_height_1058_be4f(&font))
        .wrapping_add(GAP_BELOW_THE_NAME)
}

fn draw_the_count(
    game: &mut Game,
    host: &mut impl Drawing,
    port: &Port,
    count: i16,
    (across, down): (i16, i16),
) {
    let font: Font = game.fonts.heading;
    message_buf_clear(&mut game.message_buffer);
    say_number_1058_bede(&mut game.message_buffer, count);
    host.set_text_color(ROW_TEXT_COLOR);
    let figures = terminated_text(&game.message_buffer.text, 0, ROUTINE);
    host.draw_text(port, &font, figures, across, down, COUNT_ALIGNMENT);
}

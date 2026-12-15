//! The labour report's detail window, which a click on a row of the report opens: where
//! every colonist of the row's trade is.

use crate::colonist::{
    colonist_icon, COLONIST, COLONIST_FROM_DOCKS, EXPERT_NAME_OFFSET, SPECIALTY_COUNT,
    SPECIALTY_RECORD_BYTES,
};
use crate::colony::{COLONY_TABLE_CAPACITY, NAME_OFFSET as COLONY_NAME_OFFSET};
use crate::colony_people::get_specialty;
use crate::control_chain::Controls;
use crate::current::set_colony;
use crate::desktop_backdrop::GAME_PALETTE_AT;
use crate::drawing::{
    font_height_1058_be4f, port_height_1058_c045, port_width_1058_be8e, Font, Port,
};
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map::on_map;
use crate::map_searches::find_colony;
use crate::message_buffer::{
    message_buf_1058_bec6, message_buf_cat_1058_c084, message_buf_clear, message_buf_set_1058_c0a6,
    say_number_1058_bede,
};
use crate::popup_text::PopupFonts;
use crate::port_making::grport_ctor;
use crate::port_setup::grport_init_wh_1058_c064;
use crate::record::table_i16;
use crate::report_closing::report_win_left_mouse_click;
use crate::screen_area::{Rect, ScreenBox};
use crate::text::{say_number, say_string, strings, terminated_text};
use crate::unit_facts::is_colonist;
use crate::window_classes::ReportWindowParts;
use crate::window_making::{game_win_init, GameWindowParts};
use crate::window_making_copies::{game_win_ctor_1058_bf4a, game_win_dtor_1058_bfc1};
use crate::window_object::{LaborRows, WindowMaking, LABOR_ROW_COUNT};
use crate::window_ref::WindowRef;
use crate::window_system::{
    msdo_all_tasks_1058_bc15, screen_lbutton_pressed, show_window_1058_bc28, win_center_1058_c020,
};

const ROUTINE: &str = "ReportWin_DoExtendedLaborReport";

const ROW_WIDTH: i16 = 0xce;
const ROW_REACH_ABOVE_ITS_TOP: i16 = 1;
const ROW_HEIGHT_BELOW_ITS_TOP: i16 = 0x24;

const WINDOW_LOOK: WindowMaking = WindowMaking {
    title: b"",
    style: 0x202,
    place: ScreenBox {
        x: 0,
        y: 0,
        width: 0x1c2,
        height: 0x180,
    },
};
const TILE_WIDTH: i16 = 0x3e;
const TILE_HEIGHT: i16 = 0x2f;
const BACKGROUND_PICTURE: i16 = 0xca;
const BACKGROUND_FIRST_COLOR: i16 = 0x10;
const BACKGROUND_COLOR_COUNT: i16 = 0x18;
const PICTURE_MARGIN: i16 = 0x10;
const FRAME_TOP_LOWERED: i16 = 5;
const FRAME_DEPTH: i16 = -3;
const FRAME_LIGHT: i16 = 0x16;
const FRAME_DARK: i16 = 0x12;
const INSET_INSIDE_THE_FRAME: i16 = 3;
const RAISED_OUTSIDE_THE_INSET: i16 = 6;

pub(crate) const MISC_LABOR_ADVISOR_REPORT: usize = 49;
const MISC_OFF_MAPBOARD_EUROPE: usize = 53;

const TITLE_COLOR: u8 = 0xc;
const TEXT_COLOR: u8 = 0xff;
const COLONY_COLOR: u8 = 7;
const CENTERED: i16 = 0;
const LEFT_ALIGNED: i16 = 1;
const COLON: &[u8] = b":";

const TITLE_DOWN: i16 = 0xa;
const TITLE_TOP: i16 = 5;
const GAP_BELOW_THE_TITLE: i16 = 0xe;
const BOLD_OFFSET: i16 = 1;
const PORTRAIT_SCALE: (i16, i16) = (2, 1);
const FULL_SIZE: (i16, i16) = (1, 1);
const PORTRAIT_ACROSS: i16 = 0x5a;
const PORTRAIT_DOWN: i16 = 0x3c;
const TALLY_ACROSS: i16 = 0xb4;
const TALLY_DOWN: i16 = 0x50;
const TALLY_FIGURE_AFTER_THE_LABEL: i16 = 0xa0;
const GAP_BETWEEN_TALLY_LINES: i16 = 3;
const ROW_COUNT_ACROSS: i16 = 0x23;
const ROW_COUNT_DOWN: i16 = 0xb4;
const COLONIES_ACROSS: i16 = 0x2d;
const COLONIES_DOWN: i16 = 0xc8;
const COLONY_COLUMN_WIDTH: i16 = 0x87;
const COLONY_LINE_HEIGHT: i16 = 0xf;
const COLONIES_IN_A_LINE: i16 = 3;
const COLONY_LINES_SHOWN: i16 = 0xa;

/// Where the colonists of one trade are: at sea, outside the colonies, and in each colony,
/// with the total of those in colonies.
struct Tally {
    at_sea: i16,
    outside: i16,
    in_colonies: i16,
    in_each_colony: [i16; COLONY_TABLE_CAPACITY],
}

/// The original's `ReportWin_DoExtendedLaborReport`: for the labour report's row under the
/// mouse, the last of them where rows overlap, opens a window over the report that says
/// where the report's power has colonists of the row's trade: at sea, outside its
/// colonies and in them, with the row's own count and the first thirty colonies that hold
/// any, and waits for a click. Nothing is shown when no row is under the mouse.
///
/// Panics for a colony count past the colony table and a unit count past the unit table.
#[allow(clippy::too_many_arguments)]
pub fn report_win_do_extended_labor_report(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    mouse_x: i16,
    mouse_y: i16,
    fonts: PopupFonts,
) {
    let mut window = GameWindowParts::default();
    game_win_ctor_1058_bf4a(&mut window);
    let mut picture = Port::default();
    grport_ctor(&mut picture);
    if let Some(row) = row_under_the_mouse(&report.report.labor_rows, mouse_x, mouse_y) {
        show_the_row(
            game,
            host,
            controls,
            report,
            &mut window,
            &mut picture,
            row,
            fonts,
        );
    }
    host.dispose_port(&mut picture);
    game_win_dtor_1058_bfc1(host, &mut window);
}

/// The original's `ReportWin_OnLaborClick`: a click on the labour report, when it is the
/// window whose event is handled, opens the detail of the row under the mouse as
/// [`report_win_do_extended_labor_report`] does, and anywhere else is a click on the report,
/// which may close it.
pub fn report_win_on_labor_click(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    mouse_x: i16,
    mouse_y: i16,
    fonts: PopupFonts,
) {
    if game.event_window == WindowRef::NONE {
        return;
    }
    if row_under_the_mouse(&report.report.labor_rows, mouse_x, mouse_y).is_none() {
        report_win_left_mouse_click(game, host, controls, report);
        return;
    }
    report_win_do_extended_labor_report(game, host, controls, report, mouse_x, mouse_y, fonts);
}

fn row_under_the_mouse(rows: &LaborRows, mouse_x: i16, mouse_y: i16) -> Option<i16> {
    (0..LABOR_ROW_COUNT)
        .rev()
        .find(|row| row_area(rows, *row).is_strictly_inside(mouse_x, mouse_y))
        .map(|row| row as i16)
}

fn row_area(rows: &LaborRows, row: usize) -> Rect {
    let left = rows.lefts[row];
    let top = rows.tops[row];
    Rect {
        left,
        top: top.wrapping_sub(ROW_REACH_ABOVE_ITS_TOP),
        right: left.wrapping_add(ROW_WIDTH),
        bottom: top.wrapping_add(ROW_HEIGHT_BELOW_ITS_TOP),
    }
}

trait StrictlyInside {
    fn is_strictly_inside(&self, x: i16, y: i16) -> bool;
}

impl StrictlyInside for Rect {
    fn is_strictly_inside(&self, x: i16, y: i16) -> bool {
        x > self.left && x < self.right && y > self.top && y < self.bottom
    }
}

#[allow(clippy::too_many_arguments)]
fn show_the_row(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    window: &mut GameWindowParts,
    picture: &mut Port,
    row: i16,
    fonts: PopupFonts,
) {
    let row_count = report.report.labor_rows.counts[row as usize];
    let (numerator, denominator) = FULL_SIZE;
    host.set_sprite_scale(numerator, denominator);
    open_the_window(game, host, report, window);
    draw_the_background(game, host, window, picture);
    let tally = tally_the_trade(game, host, controls, report, trade_counted_for(row), fonts);
    let port = &window.port;
    draw_the_heading(game, host, port, row);
    draw_the_tally(game, host, port, &tally);
    draw_the_row_count(game, host, port, row, row_count);
    draw_the_colonies(game, host, port, &tally);
    show_window_1058_bc28(host, controls, &window.screen, &window.dialog);
    msdo_all_tasks_1058_bc15(host);
    while screen_lbutton_pressed(host, &window.screen, 0, 1, 0) == 0 {}
}

/// The speciality a row counts: the plain colonists' row counts them by the number the
/// docks give them.
fn trade_counted_for(row: i16) -> i16 {
    if row == COLONIST {
        COLONIST_FROM_DOCKS
    } else {
        row
    }
}

fn open_the_window(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    report: &mut ReportWindowParts,
    window: &mut GameWindowParts,
) {
    let colors = game.game_palette;
    game_win_init(
        host,
        window,
        WindowRef::ON_THE_STACK,
        &WINDOW_LOOK,
        GAME_PALETTE_AT,
        &colors,
        &report.child.window.screen,
    );
    win_center_1058_c020(host, &window.screen);
}

fn draw_the_background(
    game: &Game,
    host: &mut impl Drawing,
    window: &GameWindowParts,
    picture: &mut Port,
) {
    let port = &window.port;
    let width = port_width_1058_be8e(port);
    let height = port_height_1058_c045(port);
    for row in 0..=height / TILE_HEIGHT {
        for column in 0..=width / TILE_WIDTH {
            host.draw_sprite(
                &game.background_tile,
                port,
                column.wrapping_mul(TILE_WIDTH),
                row.wrapping_mul(TILE_HEIGHT),
            );
        }
    }
    host.load_picture(
        picture,
        BACKGROUND_PICTURE,
        BACKGROUND_FIRST_COLOR,
        BACKGROUND_COLOR_COUNT,
        GAME_PALETTE_AT,
    );
    let whole = whole_of(port);
    let inside_the_margin = inflated(&whole, -PICTURE_MARGIN);
    host.copy_to_port(picture, port, &whole, &inside_the_margin);
    grport_init_wh_1058_c064(host, picture);
    let mut frame = inflated(&whole_of(port), -PICTURE_MARGIN);
    frame.top = frame.top.wrapping_add(FRAME_TOP_LOWERED);
    host.frame_info_rect(port, &frame, FRAME_DEPTH, FRAME_LIGHT, FRAME_DARK);
    let inset = inflated(&frame, -INSET_INSIDE_THE_FRAME);
    host.draw_inset_rect(port, &inset);
    let raised = inflated(&inset, RAISED_OUTSIDE_THE_INSET);
    host.draw_raised_rect(port, &raised);
}

fn whole_of(port: &Port) -> Rect {
    Rect {
        left: 0,
        top: 0,
        right: port_width_1058_be8e(port),
        bottom: port_height_1058_c045(port),
    }
}

/// The area grown by `by` on every side.
fn inflated(area: &Rect, by: i16) -> Rect {
    Rect {
        left: area.left.wrapping_sub(by),
        top: area.top.wrapping_sub(by),
        right: area.right.wrapping_add(by),
        bottom: area.bottom.wrapping_add(by),
    }
}

fn tally_the_trade(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    trade: i16,
    fonts: PopupFonts,
) -> Tally {
    let nation = report.report.nation as u8;
    let mut tally = Tally {
        at_sea: 0,
        outside: 0,
        in_colonies: 0,
        in_each_colony: [0; COLONY_TABLE_CAPACITY],
    };
    for colony in 0..game.header.colony_count() {
        set_colony(game, colony);
        let record = &game.colonies[game.current.colony_record];
        if record.nation() != nation {
            continue;
        }
        for person in 0..i16::from(record.population()) {
            if get_specialty(game, person) == trade {
                tally.count_in_colony(colony);
            }
        }
    }
    for unit in 0..game.header.unit_count() {
        let record = game
            .units
            .records
            .get(unit as usize)
            .unwrap_or_else(|| panic!("{ROUTINE} counts unit {unit}, past the unit table"));
        let is_of_the_trade = record.owner_nation() == nation
            && is_colonist(game, unit)
            && i16::from(record.specialty().0) == trade;
        if !is_of_the_trade {
            continue;
        }
        let (x, y) = (i16::from(record.x()), i16::from(record.y()));
        if !on_map(game.map_size, x, y) {
            tally.at_sea = tally.at_sea.wrapping_add(1);
            continue;
        }
        let colony = find_colony(game, host, controls, report, x, y, fonts);
        if colony >= 0 {
            tally.count_in_colony(colony);
        } else {
            tally.outside = tally.outside.wrapping_add(1);
        }
    }
    tally
}

impl Tally {
    fn count_in_colony(&mut self, colony: i16) {
        self.in_colonies = self.in_colonies.wrapping_add(1);
        let in_colony = self
            .in_each_colony
            .get_mut(colony as usize)
            .unwrap_or_else(|| panic!("{ROUTINE} counts colony {colony}, past the colony table"));
        *in_colony = in_colony.wrapping_add(1);
    }
}

fn draw_the_heading(game: &mut Game, host: &mut impl Drawing, port: &Port, row: i16) {
    let font = &game.fonts.small;
    let middle = port_width_1058_be8e(port) / 2;
    host.set_text_color(TITLE_COLOR);
    let title = strings(&game.text_pool, game.misc_words[MISC_LABOR_ADVISOR_REPORT]);
    host.draw_text(port, font, title, middle, TITLE_DOWN, CENTERED);
    let title = strings(&game.text_pool, game.misc_words[MISC_LABOR_ADVISOR_REPORT]);
    host.draw_text(
        port,
        font,
        title,
        middle.wrapping_add(BOLD_OFFSET),
        TITLE_DOWN,
        CENTERED,
    );
    let trade_down = TITLE_TOP
        .wrapping_add(font_height_1058_be4f(font))
        .wrapping_add(GAP_BELOW_THE_TITLE);
    message_buf_clear(&mut game.message_buffer);
    let expert = expert_name(game, row);
    say_string(
        message_buf_1058_bec6(&mut game.message_buffer),
        &game.text_pool,
        expert,
    );
    host.set_text_color(TEXT_COLOR);
    draw_the_message(game, host, port, font, middle, trade_down, CENTERED);
    let (numerator, denominator) = PORTRAIT_SCALE;
    host.set_sprite_scale(numerator, denominator);
    let portrait = &game.icon_sprites[colonist_icon(row) as usize];
    host.draw_sprite(portrait, port, PORTRAIT_ACROSS, PORTRAIT_DOWN);
    let (numerator, denominator) = FULL_SIZE;
    host.set_sprite_scale(numerator, denominator);
}

/// The text number of the expert's name of a row's speciality. The row of the docks'
/// colonists lies past the specialities' table.
fn expert_name(game: &Game, row: i16) -> i16 {
    let position = i32::from(row) * SPECIALTY_RECORD_BYTES as i32 + EXPERT_NAME_OFFSET as i32;
    let specialties_bytes = (SPECIALTY_COUNT * SPECIALTY_RECORD_BYTES) as i32;
    if position < specialties_bytes {
        return table_i16(&game.specialties, position, ROUTINE);
    }
    // BUG(1995) B142: the docks' colonists' row is named by the bytes after the
    // specialities' table: the first founding father's category and first weight.
    table_i16(&game.fathers, position - specialties_bytes, ROUTINE)
}

fn draw_the_tally(game: &mut Game, host: &mut impl Drawing, port: &Port, tally: &Tally) {
    let font = game.fonts.number;
    let figures = [tally.at_sea, tally.outside, tally.in_colonies];
    let mut down = TALLY_DOWN;
    for (line, figure) in figures.into_iter().enumerate() {
        message_buf_clear(&mut game.message_buffer);
        let label = game.misc_words[MISC_OFF_MAPBOARD_EUROPE + line];
        say_string(
            message_buf_1058_bec6(&mut game.message_buffer),
            &game.text_pool,
            label,
        );
        message_buf_cat_1058_c084(&mut game.message_buffer, COLON);
        host.set_text_color(TEXT_COLOR);
        draw_the_message(game, host, port, &font, TALLY_ACROSS, down, LEFT_ALIGNED);
        message_buf_clear(&mut game.message_buffer);
        say_number(message_buf_1058_bec6(&mut game.message_buffer), figure);
        host.set_text_color(TEXT_COLOR);
        let figure_across = TALLY_ACROSS.wrapping_add(TALLY_FIGURE_AFTER_THE_LABEL);
        draw_the_message(game, host, port, &font, figure_across, down, LEFT_ALIGNED);
        down = down
            .wrapping_add(font_height_1058_be4f(&font))
            .wrapping_add(GAP_BETWEEN_TALLY_LINES);
    }
}

fn draw_the_row_count(
    game: &mut Game,
    host: &mut impl Drawing,
    port: &Port,
    row: i16,
    row_count: i16,
) {
    let font = game.fonts.number;
    message_buf_clear(&mut game.message_buffer);
    let expert = expert_name(game, row);
    say_string(
        message_buf_1058_bec6(&mut game.message_buffer),
        &game.text_pool,
        expert,
    );
    message_buf_cat_1058_c084(&mut game.message_buffer, COLON);
    say_number_1058_bede(&mut game.message_buffer, row_count);
    host.set_text_color(TEXT_COLOR);
    draw_the_message(
        game,
        host,
        port,
        &font,
        ROW_COUNT_ACROSS,
        ROW_COUNT_DOWN,
        LEFT_ALIGNED,
    );
}

/// Lists the colonies that hold colonists of the trade with how many each holds, three to
/// a line.
fn draw_the_colonies(game: &mut Game, host: &mut impl Drawing, port: &Port, tally: &Tally) {
    let font = game.fonts.number;
    let mut across = COLONIES_ACROSS;
    let mut down = COLONIES_DOWN;
    let mut in_the_line = 0;
    let mut lines = 0;
    for colony in 0..game.header.colony_count() {
        set_colony(game, colony);
        let in_colony = tally.in_each_colony[colony as usize];
        if in_colony == 0 {
            continue;
        }
        let record = &game.colonies[game.current.colony_record];
        let name = terminated_text(&record.0, COLONY_NAME_OFFSET, ROUTINE).to_vec();
        message_buf_set_1058_c0a6(&mut game.message_buffer, &name);
        message_buf_cat_1058_c084(&mut game.message_buffer, COLON);
        say_number_1058_bede(&mut game.message_buffer, in_colony);
        host.set_text_color(COLONY_COLOR);
        draw_the_message(game, host, port, &font, across, down, LEFT_ALIGNED);
        across = across.wrapping_add(COLONY_COLUMN_WIDTH);
        in_the_line += 1;
        if in_the_line < COLONIES_IN_A_LINE {
            continue;
        }
        in_the_line = 0;
        down = down.wrapping_add(COLONY_LINE_HEIGHT);
        across = COLONIES_ACROSS;
        lines += 1;
        // BUG(1995) B23: the list ends after ten lines, though the tally counts every colony.
        if lines == COLONY_LINES_SHOWN {
            break;
        }
    }
}

fn draw_the_message(
    game: &Game,
    host: &mut impl Drawing,
    port: &Port,
    font: &Font,
    across: i16,
    down: i16,
    alignment: i16,
) {
    let message = terminated_text(&game.message_buffer.text, 0, ROUTINE);
    host.draw_text(port, font, message, across, down, alignment);
}

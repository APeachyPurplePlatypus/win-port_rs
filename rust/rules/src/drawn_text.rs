//! The numbers and headings the windows write on their drawing ports.

use crate::current::set_europe;
use crate::dialog_buttons::CdControlWindow;
use crate::drawing::{
    font_height_1038_8739, port_width_1058_be8e, port_width_1060_6886, Font, Port,
};
use crate::game::Game;
use crate::host::{CdPlayer, Drawing, WindowSystem};
use crate::message_buffer::{
    message_buf_1060_686e, message_buf_cat_1060_684c, message_buf_set_1060_682a,
};
use crate::popup::Popup;
use crate::screen_area::Rect;
use crate::text::{
    append_text, say_string, strings, terminated_text, write_decimal, LONGEST_NUMBER_BYTES,
    TERMINATOR,
};
use crate::window_object::ChildWindow;
use crate::window_ref::Screen;
use crate::window_system::{copy_rect_to_screen_1040_af03, msget_text_length_1038_8713};

const LEFT_ALIGNED: i16 = 0;
const LABEL_ALIGNMENT: i16 = 1;
const REPORT_TITLE_ALIGNMENT: i16 = 0x10;

const BLACK: i16 = 0;
const PANEL_TEXT_COLOR: u8 = 12;
const REPORT_COLOR: u8 = 0xf9;

const LABEL_DROP: i16 = 2;

/// The original's `PutLabel`: writes a count over a stack of icons, twice a pixel apart to
/// thicken it, on a black box when one is asked for. A count of nought or less is not
/// written.
#[allow(clippy::too_many_arguments)]
pub fn put_label(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    font: &Font,
    count: i16,
    x: i16,
    y: i16,
    color: i16,
    is_boxed: i16,
) {
    if count <= 0 {
        return;
    }
    let top = y.wrapping_add(LABEL_DROP);
    let mut number_bytes = [0; LONGEST_NUMBER_BYTES];
    let digits = write_decimal(i32::from(count), &mut number_bytes);
    let width = msget_text_length_1038_8713(host, font, digits);
    let height = font_height_1038_8739(font);
    if is_boxed != 0 {
        let backing = Rect {
            left: x.wrapping_add(1),
            top: top.wrapping_add(1),
            right: x.wrapping_add(width).wrapping_add(1),
            bottom: top.wrapping_add(height).wrapping_sub(1),
        };
        host.fill_area(port, &backing, BLACK);
    }
    host.set_text_color(color as u8);
    let middle = (height / 2).wrapping_add(top);
    host.draw_text(
        port,
        font,
        digits,
        x.wrapping_add(1),
        middle,
        LABEL_ALIGNMENT,
    );
    host.draw_text(
        port,
        font,
        digits,
        x.wrapping_add(2),
        middle,
        LABEL_ALIGNMENT,
    );
}

/// An area of a window's inside, given from the inside's corner, as an area of its port.
fn area_inside(frame: &ChildWindow, left: i16, top: i16, right: i16, bottom: i16) -> Rect {
    Rect {
        left: left.wrapping_add(frame.rect.left),
        top: top.wrapping_add(frame.rect.top),
        right: right.wrapping_add(frame.rect.left),
        bottom: bottom.wrapping_add(frame.rect.top),
    }
}

const PANEL_TEXT_DOWN: i16 = 0x23;
const TRACK_NUMBER_ACROSS: i16 = 0x23;
const TIME_ACROSS: i16 = 0x96;

/// The original's `CDControlWin_DrawTrack`: writes the number of the track being played
/// in its box of the music window and shows the box.
pub fn cdcontrol_win_draw_track(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
    frame: &ChildWindow,
    window: &CdControlWindow,
) {
    let track_box = area_inside(frame, 10, 12, 0x3a, 0x3c);
    host.fill_area(port, &track_box, i16::from(game.draw_color));
    host.set_text_color(PANEL_TEXT_COLOR);
    let mut number_bytes = [0; LONGEST_NUMBER_BYTES];
    let track_number = write_decimal(i32::from(window.track), &mut number_bytes);
    host.draw_text(
        port,
        &game.fonts.small,
        track_number,
        frame.rect.left.wrapping_add(TRACK_NUMBER_ACROSS),
        frame.rect.top.wrapping_add(PANEL_TEXT_DOWN),
        LEFT_ALIGNED,
    );
    copy_rect_to_screen_1040_af03(host, port, screen, Some(&track_box));
}

/// Room for two numbers, the colon between them, a nought and the terminator.
const TIME_BYTES: usize = 24;
const TIME_UNKNOWN: &[u8] = b"00:00";
const FIRST_TWO_DIGIT_NUMBER: i16 = 10;

/// The original's `CDControlWin_DrawTime`: writes how far into the track the music is, as
/// minutes and two digits of seconds, in its box of the music window and shows the box.
/// When the player cannot say, the time written is nought.
pub fn cdcontrol_win_draw_time(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem + CdPlayer),
    port: &Port,
    screen: &Screen,
    frame: &ChildWindow,
) {
    const ROUTINE: &str = "CDControlWin_DrawTime";

    let time_box = area_inside(frame, 0x64, 0xc, 0xc6, 0x3c);
    host.fill_area(port, &time_box, i16::from(game.draw_color));
    host.set_text_color(PANEL_TEXT_COLOR);
    let mut time = [TERMINATOR; TIME_BYTES];
    match host.cd_time() {
        Some((minutes, seconds)) => {
            let mut number_bytes = [0; LONGEST_NUMBER_BYTES];
            append_text(
                &mut time,
                write_decimal(i32::from(minutes), &mut number_bytes),
                ROUTINE,
            );
            append_text(&mut time, b":", ROUTINE);
            if seconds < FIRST_TWO_DIGIT_NUMBER {
                append_text(&mut time, b"0", ROUTINE);
            }
            append_text(
                &mut time,
                write_decimal(i32::from(seconds), &mut number_bytes),
                ROUTINE,
            );
        }
        None => append_text(&mut time, TIME_UNKNOWN, ROUTINE),
    }
    host.draw_text(
        port,
        &game.fonts.small,
        terminated_text(&time, 0, ROUTINE),
        frame.rect.left.wrapping_add(TIME_ACROSS),
        frame.rect.top.wrapping_add(PANEL_TEXT_DOWN),
        LEFT_ALIGNED,
    );
    copy_rect_to_screen_1040_af03(host, port, screen, Some(&time_box));
}

const MISC_COLONY_ADVISOR_REPORT: usize = 51;
const MISC_NAVAL_ADVISOR_REPORT: usize = 52;
const MISC_SHIP: usize = 61;
const MISC_CARGO: usize = 62;
const MISC_LOCATION: usize = 63;
const MISC_DESTINATION: usize = 64;

const REPORT_TITLE_DOWN: i16 = 18;

fn write_report_title(
    game: &Game,
    drawing: &mut impl Drawing,
    port: &Port,
    frame: &ChildWindow,
    title_word: usize,
    middle: i16,
) {
    drawing.set_text_color(REPORT_COLOR);
    drawing.draw_text(
        port,
        &game.fonts.report,
        strings(&game.text_pool, game.misc_words[title_word]),
        middle,
        frame.rect.top.wrapping_add(REPORT_TITLE_DOWN),
        REPORT_TITLE_ALIGNMENT,
    );
}

/// The original's `ReportWin_ColonyReportTop`: writes the colony adviser's title across
/// the middle of the report window's top.
pub fn report_win_colony_report_top(
    game: &Game,
    drawing: &mut impl Drawing,
    port: &Port,
    frame: &ChildWindow,
) {
    let middle = port_width_1058_be8e(port) / 2;
    write_report_title(
        game,
        drawing,
        port,
        frame,
        MISC_COLONY_ADVISOR_REPORT,
        middle,
    );
}

const HEADING_BYTES: usize = 0x50;
const SHIP_TABLE_LEFT: i16 = 2;
const SHIP_TABLE_TOP: i16 = 40;
const SHIP_TABLE_BOTTOM: i16 = 368;
const SHIP_HEADINGS_DOWN: i16 = 42;
const SHIP_COLUMN_WIDTH: i16 = 150;
const SHIP_HEADING_INSET: i16 = 75;
const SHIP_COLUMN_HEADINGS: [usize; 4] = [MISC_SHIP, MISC_CARGO, MISC_LOCATION, MISC_DESTINATION];
const SHIP_ROW_HEIGHT: i16 = 35;
const SHIP_FIRST_RULE_DOWN: i16 = 53;
const SHIP_RULE_COUNT: i16 = 10;

/// The original's `ReportWin_ShipReportTop`: writes the naval adviser's title and the
/// headings of the four columns of ships, and rules the table's columns and rows. The
/// power the report is about becomes the current one.
pub fn report_win_ship_report_top(
    game: &mut Game,
    drawing: &mut impl Drawing,
    port: &Port,
    frame: &ChildWindow,
    nation: i16,
) {
    const ROUTINE: &str = "ReportWin_ShipReportTop";

    let middle = port_width_1058_be8e(port) / 2;
    write_report_title(
        game,
        drawing,
        port,
        frame,
        MISC_NAVAL_ADVISOR_REPORT,
        middle,
    );
    set_europe(game, nation);
    let table_left = frame.rect.left.wrapping_add(SHIP_TABLE_LEFT);
    let mut heading_across = SHIP_HEADING_INSET;
    for heading_word in SHIP_COLUMN_HEADINGS {
        let mut heading = [TERMINATOR; HEADING_BYTES];
        say_string(&mut heading, &game.text_pool, game.misc_words[heading_word]);
        drawing.set_text_color(PANEL_TEXT_COLOR);
        drawing.draw_text(
            port,
            &game.fonts.heading,
            terminated_text(&heading, 0, ROUTINE),
            table_left.wrapping_add(heading_across),
            frame.rect.top.wrapping_add(SHIP_HEADINGS_DOWN),
            LEFT_ALIGNED,
        );
        heading_across = heading_across.wrapping_add(SHIP_COLUMN_WIDTH);
    }
    for column in 1..SHIP_COLUMN_HEADINGS.len() as i16 {
        let across = table_left.wrapping_add(column.wrapping_mul(SHIP_COLUMN_WIDTH));
        drawing.set_text_color(REPORT_COLOR);
        drawing.draw_line(
            port,
            &Rect {
                left: across,
                top: frame.rect.top.wrapping_add(SHIP_TABLE_TOP),
                right: across,
                bottom: frame.rect.top.wrapping_add(SHIP_TABLE_BOTTOM),
            },
        );
    }
    for row in 0..SHIP_RULE_COUNT {
        let down = frame
            .rect
            .top
            .wrapping_add(row.wrapping_mul(SHIP_ROW_HEIGHT))
            .wrapping_add(SHIP_FIRST_RULE_DOWN);
        drawing.set_text_color(REPORT_COLOR);
        drawing.draw_line(
            port,
            &Rect {
                left: table_left,
                top: down,
                right: frame.rect.right.wrapping_sub(SHIP_TABLE_LEFT),
                bottom: down,
            },
        );
    }
}

/// What the window that lists the encyclopedia's entries keeps about its list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PediaWindow {
    /// Which kind of entry the window lists.
    pub kind: i16,
}

/// What each kind of entry is called in the window's title, in the order of the kinds.
const PEDIA_KIND_NAMES: [&[u8]; 6] = [
    b"Cargo' ",
    b"Unit' ",
    b"Terrain' ",
    b"Job skill' ",
    b"Building' ",
    b"Founding Father' ",
];
const PEDIA_TITLE_DOWN: i16 = 0x14;

/// The original's `PediaWin_DrawTitle`: writes "Choose a '...' Entry:" with the kind of
/// entry the window lists, starting at the middle of the window's top. A kind the window
/// has no name for is left out of the title.
pub fn pedia_win_draw_title(
    game: &mut Game,
    drawing: &mut impl Drawing,
    port: &Port,
    frame: &ChildWindow,
    window: &PediaWindow,
) {
    message_buf_set_1060_682a(&mut game.message_buffer, b"Choose a '");
    let kind_name = usize::try_from(window.kind)
        .ok()
        .and_then(|kind| PEDIA_KIND_NAMES.get(kind));
    if let Some(kind_name) = kind_name {
        message_buf_cat_1060_684c(&mut game.message_buffer, kind_name);
    }
    message_buf_cat_1060_684c(&mut game.message_buffer, b"Entry:");
    drawing.set_text_color(PANEL_TEXT_COLOR);
    let title = *message_buf_1060_686e(&mut game.message_buffer);
    drawing.draw_text(
        port,
        &game.fonts.small,
        terminated_text(&title, 0, "PediaWin_DrawTitle"),
        port_width_1060_6886(port) / 2,
        frame.rect.top.wrapping_add(PEDIA_TITLE_DOWN),
        LEFT_ALIGNED,
    );
}

/// The original's `Popup_do_colors`: makes one of a popup's three colours the colour text
/// is drawn in: its other colour when that is asked for, else its highlight when that is,
/// else its text's.
pub fn popup_do_colors(
    drawing: &mut impl Drawing,
    popup: &Popup,
    wants_alternate: i16,
    wants_highlight: i16,
) {
    let color = if wants_alternate != 0 {
        popup.alternate_color
    } else if wants_highlight != 0 {
        popup.highlight_color
    } else {
        popup.text_color
    };
    drawing.set_text_color(color as u8);
}

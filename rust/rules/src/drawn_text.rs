//! The numbers and headings the windows write on their drawing ports.

use crate::current::set_europe;
use crate::dialog_buttons::CdControlWindow;
use crate::drawing::{
    font_height_1038_8739, port_width_1058_be8e, port_width_1060_6886, Font, Port,
};
use crate::game::{Game, DIFFICULTY_LEVEL_COUNT};
use crate::host::{CdPlayer, Drawing, WindowSystem};
use crate::message_buffer::{
    message_buf_1030_e99a, message_buf_1060_686e, message_buf_cat_1060_684c,
    message_buf_set_1030_e978, message_buf_set_1060_682a,
};
use crate::named_lines::say_terrain;
use crate::nation::EUROPEAN_NATION_COUNT;
use crate::popup::Popup;
use crate::screen_area::{rect_height_1030_e9b2, rect_width_1030_e4e5, rect_width_1058_bd2d, Rect};
use crate::text::{
    append_text, close_string, open_string, say_string, strings, terminated_text, write_decimal,
    LONGEST_NUMBER_BYTES, TERMINATOR,
};
use crate::window_object::ChildWindow;
use crate::window_ref::Screen;
use crate::window_system::{
    copy_all_to_screen_1030_e504, copy_rect_to_screen_1040_af03, msget_text_length_1038_8713,
};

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
pub(crate) const MISC_LOCATION: usize = 63;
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
    /// Which group of entries the window shows, -1 once it is closed.
    pub category: i16,
    /// Not nought once the window's scroll bar is made.
    pub scroll_bar_made: i8,
    /// Not nought where the window was opened to be answered before anything else.
    pub modal: i8,
    pub initialised: i8,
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

const INFO_COLOR: u8 = 0xfa;
const INFO_ALIGNMENT: i16 = 5;
const INFO_LINE_BYTES: usize = 0x50;
const INFO_LINE_HEIGHT: i16 = 17;
const WIDEST_SMALL_DESKTOP: i16 = 640;

/// Writes in parentheses what `say` adds to a line, in the font that suits the desktop's
/// width, and moves `y` down to where the next line goes.
fn write_info_line(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    x: i16,
    y: &mut i16,
    routine: &str,
    say: impl FnOnce(&mut [u8]),
) {
    let mut line = [TERMINATOR; INFO_LINE_BYTES];
    host.set_text_color(INFO_COLOR);
    open_string(&mut line);
    say(&mut line);
    close_string(&mut line);
    let desktop = host.desktop_size();
    let font = if rect_width_1058_bd2d(&desktop) <= WIDEST_SMALL_DESKTOP {
        &game.fonts.info_small
    } else {
        &game.fonts.info_large
    };
    host.draw_text(
        port,
        font,
        terminated_text(&line, 0, routine),
        x,
        *y,
        INFO_ALIGNMENT,
    );
    *y = y.wrapping_add(INFO_LINE_HEIGHT);
}

/// The original's `InfoTerrain`: writes the name of a kind of terrain in parentheses as a
/// line of what is said about a square, and moves `y` down a line.
pub fn info_terrain(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    terrain_kind: i16,
    x: i16,
    y: &mut i16,
) {
    write_info_line(game, host, port, x, y, "InfoTerrain", |line| {
        say_terrain(line, game, terrain_kind)
    });
}

/// The original's `InfoTerrain2`: writes the name of a feature of the land in parentheses
/// as a line of what is said about a square, and moves `y` down a line.
pub fn info_terrain2(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    feature: i16,
    x: i16,
    y: &mut i16,
) {
    let name = usize::try_from(feature)
        .ok()
        .and_then(|feature| game.feature_words.get(feature))
        .unwrap_or_else(|| {
            panic!(
                "InfoTerrain2 is asked for feature {feature} of the {} that have names",
                game.feature_words.len()
            )
        });
    write_info_line(game, host, port, x, y, "InfoTerrain2", |line| {
        say_string(line, &game.text_pool, *name)
    });
}

/// How many boxes the dialog for customising a new world has: three for each of the four
/// things chosen.
pub const CUSTOMIZE_BOX_COUNT: usize = 12;
pub(crate) const CHOICES_IN_A_FAMILY: i16 = 3;
const CUSTOMIZE_FAMILIES: [&[u8]; 4] = [b"Land Mass:", b"Land Form:", b"Temperature:", b"Climate:"];
const CUSTOMIZE_CHOICES: [&[u8]; CUSTOMIZE_BOX_COUNT] = [
    b"Small",
    b"Moderate",
    b"Large",
    b"Archipelago",
    b"Normal",
    b"Continents",
    b"Cool",
    b"Temperate",
    b"Warm",
    b"Arid",
    b"Normal",
    b"Wet",
];
const UNCHOSEN_FAMILY_COLOR: u8 = 0xfa;
const CHOICE_NAME_DROP: i16 = 0x14;

/// The original's `Customize_DrawBoxText`: writes in one of the dialog's boxes what the
/// box chooses, under the name of the thing chosen, starting at the box's middle a third
/// of the way down. The boxes of the family the mouse is choosing in are written in the
/// panel's colour.
pub fn customize_draw_box_text(
    game: &mut Game,
    drawing: &mut impl Drawing,
    port: &Port,
    boxes: &[Rect; CUSTOMIZE_BOX_COUNT],
    chosen_family: i16,
    box_number: i16,
) {
    const ROUTINE: &str = "Customize_DrawBoxText";

    let box_index = usize::try_from(box_number)
        .ok()
        .filter(|index| *index < CUSTOMIZE_BOX_COUNT)
        .unwrap_or_else(|| {
            panic!("{ROUTINE} is asked for box {box_number} of the {CUSTOMIZE_BOX_COUNT}")
        });
    let family = box_number / CHOICES_IN_A_FAMILY;
    let color = if chosen_family == family {
        PANEL_TEXT_COLOR
    } else {
        UNCHOSEN_FAMILY_COLOR
    };
    drawing.set_text_color(color);
    let text_box = &boxes[box_index];
    let x = (rect_width_1030_e4e5(text_box) / 2).wrapping_add(text_box.left);
    let y = (rect_height_1030_e9b2(text_box) / 3).wrapping_add(text_box.top);
    let lines = [
        (CUSTOMIZE_FAMILIES[family as usize], y),
        (
            CUSTOMIZE_CHOICES[box_index],
            y.wrapping_add(CHOICE_NAME_DROP),
        ),
    ];
    for (text, line_y) in lines {
        message_buf_set_1030_e978(&mut game.message_buffer, text);
        let written = *message_buf_1030_e99a(&mut game.message_buffer);
        drawing.draw_text(
            port,
            &game.fonts.small,
            terminated_text(&written, 0, ROUTINE),
            x,
            line_y,
            LEFT_ALIGNED,
        );
    }
}

pub const CUSTOMIZE_CHOICE_COUNT: usize = 4;
const CUSTOMIZE_PICTURE: Rect = Rect {
    left: 0,
    top: 0,
    right: 0x280,
    bottom: 0x1e0,
};

/// What the dialog for customizing a game shows: its boxes, the box chosen in each
/// family, and the family the mouse is choosing in.
pub struct CustomizeChoices<'a> {
    pub boxes: &'a [Rect; CUSTOMIZE_BOX_COUNT],
    pub chosen_boxes: &'a [i16; CUSTOMIZE_CHOICE_COUNT],
    pub chosen_family: i16,
}

/// The original's `Customize_DrawIt`: draws the dialog afresh: its picture, then an outline
/// around each chosen box with what the box chooses written in it, and shows it all. The
/// boxes of the family the mouse is choosing in are outlined in the panel's colour.
pub fn customize_draw_it(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    picture: &Port,
    screen: &Screen,
    choices: &CustomizeChoices,
) {
    host.copy_to_port(picture, port, &CUSTOMIZE_PICTURE, &CUSTOMIZE_PICTURE);
    for &chosen_box in choices.chosen_boxes {
        let outline = usize::try_from(chosen_box)
            .ok()
            .and_then(|index| choices.boxes.get(index))
            .unwrap_or_else(|| {
                panic!("Customize_DrawIt outlines box {chosen_box} of the {CUSTOMIZE_BOX_COUNT}")
            });
        let color = if choices.chosen_family == chosen_box / CHOICES_IN_A_FAMILY {
            PANEL_TEXT_COLOR
        } else {
            UNCHOSEN_FAMILY_COLOR
        };
        host.set_text_color(color);
        host.draw_rect(port, outline);
        customize_draw_box_text(
            game,
            host,
            port,
            choices.boxes,
            choices.chosen_family,
            chosen_box,
        );
    }
    copy_all_to_screen_1030_e504(host, port, screen);
}

const CHOICE_DIALOG_HEADING_FRAME: Rect = Rect {
    left: 0x20,
    top: 0x32,
    right: 0xc0,
    bottom: 0xaa,
};
const HEADING_FRAME_DEPTH: i16 = -2;
const HEADING_FRAME_LIGHT: i16 = 0xff;
const HEADING_FRAME_DARK: i16 = 0;
const CHOICE_DIALOG_HEADING_ACROSS: i16 = 0x70;
const CHOICE_DIALOG_HEADING_DOWN: i16 = 0x3c;
const CHOICE_DIALOG_HEADING_LINE_DROP: i16 = 0x19;
const CHOICE_LINE_INSET: i16 = 0x12;
const CENTRED: i16 = 0x10;

/// What a dialog that asks for one choice of a few shows of the choice made.
struct ChoiceShown<'a> {
    heading: [&'a [u8]; 2],
    chosen_box: &'a Rect,
    outline_color: u8,
    /// The stored text that names the choice, shown in capitals.
    name: i16,
    /// The stored text that says what the choice means.
    description: i16,
}

/// Draws afresh a dialog that asks for one choice: its picture, its heading in a frame,
/// and an outline around the chosen box with the choice's name at its top and what it
/// means at its bottom; then shows it all.
fn draw_choice_dialog(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    picture: &Port,
    screen: &Screen,
    shown: &ChoiceShown,
    routine: &str,
) {
    host.copy_to_port(picture, port, &CUSTOMIZE_PICTURE, &CUSTOMIZE_PICTURE);
    host.frame_info_rect(
        port,
        &CHOICE_DIALOG_HEADING_FRAME,
        HEADING_FRAME_DEPTH,
        HEADING_FRAME_LIGHT,
        HEADING_FRAME_DARK,
    );
    host.set_text_color(UNCHOSEN_FAMILY_COLOR);
    let mut heading_down = CHOICE_DIALOG_HEADING_DOWN;
    for line in shown.heading {
        host.draw_text(
            port,
            &game.fonts.small,
            line,
            CHOICE_DIALOG_HEADING_ACROSS,
            heading_down,
            CENTRED,
        );
        heading_down += CHOICE_DIALOG_HEADING_LINE_DROP;
    }

    host.set_text_color(shown.outline_color);
    host.draw_rect(port, shown.chosen_box);
    let middle = (rect_width_1030_e4e5(shown.chosen_box) >> 1).wrapping_add(shown.chosen_box.left);
    let mut name = [TERMINATOR; HEADING_BYTES];
    say_string(&mut name, &game.text_pool, shown.name);
    name.make_ascii_uppercase();
    host.draw_text(
        port,
        &game.fonts.heading,
        terminated_text(&name, 0, routine),
        middle,
        shown.chosen_box.top.wrapping_add(CHOICE_LINE_INSET),
        CENTRED,
    );
    let mut description = [TERMINATOR; HEADING_BYTES];
    say_string(&mut description, &game.text_pool, shown.description);
    host.draw_text(
        port,
        &game.fonts.heading,
        terminated_text(&description, 0, routine),
        middle,
        shown.chosen_box.bottom.wrapping_sub(CHOICE_LINE_INSET),
        CENTRED,
    );
    copy_all_to_screen_1030_e504(host, port, screen);
}

/// A choice numbered from one as a place in a list of `count`. The original reads past its
/// lists for any other number; here that stops.
fn choice_index(choice: i16, count: usize, routine: &str) -> usize {
    usize::try_from(choice.wrapping_sub(1))
        .ok()
        .filter(|index| *index < count)
        .unwrap_or_else(|| panic!("{routine} is asked for choice {choice} of the {count}"))
}

const DIFFICULTY_COLORS: [u8; DIFFICULTY_LEVEL_COUNT] = [0xfa, 0xfc, 0x0c, 0x0d, 0xf9];
const MISC_EASIEST: usize = 165;
const MISC_IMMIGRATION: usize = 173;

/// The original's `SetDifficulty_DrawIt`: draws afresh the dialog that asks how hard the
/// game is to be, with the level chosen, numbered from one, outlined in its own colour.
pub fn set_difficulty_draw_it(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    picture: &Port,
    screen: &Screen,
    boxes: &[Rect; DIFFICULTY_LEVEL_COUNT],
    choice: i16,
) {
    const ROUTINE: &str = "SetDifficulty_DrawIt";

    let level = choice_index(choice, DIFFICULTY_LEVEL_COUNT, ROUTINE);
    let shown = ChoiceShown {
        heading: [b"Choose", b"Difficulty Level"],
        chosen_box: &boxes[level],
        outline_color: DIFFICULTY_COLORS[level],
        name: game.difficulty_words[level],
        description: game.misc_words[MISC_EASIEST + level],
    };
    draw_choice_dialog(game, host, port, picture, screen, &shown, ROUTINE);
}

/// The original's `SetNations_DrawIt`: draws afresh the dialog that asks which European
/// power to play, with the power chosen, numbered from one, outlined in its own colour.
pub fn set_nations_draw_it(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    picture: &Port,
    screen: &Screen,
    boxes: &[Rect; EUROPEAN_NATION_COUNT as usize],
    choice: i16,
) {
    const ROUTINE: &str = "SetNations_DrawIt";

    let nation = choice_index(choice, usize::from(EUROPEAN_NATION_COUNT), ROUTINE);
    let shown = ChoiceShown {
        heading: [b"Select", b"European Power"],
        chosen_box: &boxes[nation],
        outline_color: game.nation_colours[nation],
        name: game.nation_names[nation],
        description: game.misc_words[MISC_IMMIGRATION + nation],
    };
    draw_choice_dialog(game, host, port, picture, screen, &shown, ROUTINE);
}

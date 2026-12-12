//! The pages of the game's opening that say who the player is, shown one after another
//! while the map is made: each a picture with a line of the game's text on it, brought onto
//! the opening's window with a wipe. The first page also makes the window.

use crate::control_chain::Controls;
use crate::desktop_backdrop::GAME_PALETTE_AT;
use crate::drawing::{port_height_1040_abc7, port_width_1040_abae, Font, Port};
use crate::event_table::{
    set_on_keydown_1040_abfe, set_on_keydown_after_1040_ab75, set_on_lbutton_down_1040_ac37,
    set_on_lclick_1040_ab03, set_on_rclick_1040_ab3c,
};
use crate::game::Game;
use crate::host::{Drawing, Resources, TickClock, WindowSystem};
use crate::nation::leader_name;
use crate::port_making::grport_ctor;
use crate::row_wipe::{do_fizzle, Wipe};
use crate::screen_area::{Rect, ScreenBox};
use crate::screen_titles::word_of;
use crate::text::{append_text, say_number, say_string, terminated_text, text_close};
use crate::text_reader::{text_get, text_open};
use crate::window_making::{game_win_init, EventWindowParts};
use crate::window_marks::{OPENING_DISMISS_1040_7D80, OPENING_DISMISS_1040_7D94};
use crate::window_object::WindowMaking;
use crate::window_ref::{is_backdrop, WindowRef};
use crate::window_release::win_release_1040_acac;
use crate::window_system::{
    copy_all_to_screen_1040_abe0, msdo_all_tasks_1040_ac99, msget_ticks_1040_aaa0,
    mshide_window_of_1040_a80c, show_window_1040_a79d, win_center_1040_a778,
    win_show_and_focus_1040_ac70,
};

const ROUTINE: &str = "show_ship";

/// Where the original keeps the opening's window, an object of its data.
pub const OPENING_WINDOW_OBJECT: WindowRef = WindowRef((29 << 16) | 0x11ea);

const WINDOW_LOOK: WindowMaking = WindowMaking {
    title: b"",
    style: 0x801,
    place: ScreenBox {
        x: 0,
        y: 0,
        width: 0x280,
        height: 0x1e0,
    },
};

const FIRST_PAGE: i16 = 0;
const PAGE_COUNT: i16 = 10;
const TICKS_BETWEEN_PAGES: i32 = 600;
/// What the caller of [`build_check`] gives where the player may send the pages away.
const DISMISSAL_ENDS_THE_PAGES: i16 = 1;
const FIRST_PAGE_PICTURE: i16 = 0x4b0;
const PICTURE_FIRST_COLOR: i16 = 10;
const PICTURE_COLOR_COUNT: i16 = 0xea;

const TEXT_COLOR: u8 = 0xf5;
const TEXT_RED: u8 = 0xff;
const TEXT_GREEN: u8 = 0xff;
const TEXT_BLUE: u8 = 0;
const WINDOW_BACKGROUND: i16 = 0;

const TEXT_NAME_START: &[u8] = b"BUILD";
const TEXT_NAME_BYTES: usize = 0x50;
const LINE_BYTES: usize = 0x50;
const LINE_X: i16 = 0x140;
const FIRST_LINE_Y: i16 = 0x19;
const SECOND_LINE_Y: i16 = FIRST_LINE_Y + 0x18;
const CENTERED: i16 = 0x10;

const WIPE_TRANSPARENT_COLOR: i16 = -1;
const WIPE_ROWS_AT_A_TIME: i16 = 0x20;

const DUTCH: i16 = 3;
const SPACE: &[u8] = b" ";
const COMMA: &[u8] = b",";
const FULL_STOP: &[u8] = b".";
const DUTCH_RULER: &[u8] = b" Statholder ";
const RULER: &[u8] = b" King ";

/// The pages whose line says more than the text gives.
const PAGE_OF_THE_LEADER: i16 = 1;
const PAGE_OF_THE_HOME_PORT: i16 = 2;
const PAGE_OF_THE_RULER: i16 = 3;
const PAGE_OF_THE_COUNTRY: i16 = 6;

/// What the opening's pages need of the system: its windows, drawing, the game's
/// resources and its clock.
pub trait OpeningHost: WindowSystem + Drawing + Resources + TickClock {}

impl<Host: WindowSystem + Drawing + Resources + TickClock> OpeningHost for Host {}

/// The original's `build_check`: once 600 ticks have passed since the last page of the
/// opening was shown, shows the next, or, after the tenth, notes that the pages are over.
/// Once they are over, or the player has sent the opening away where `flag` is 1, the
/// opening's window is hidden and let go of. Gives 1 once the pages are over, and 0 before.
pub fn build_check(
    game: &mut Game,
    host: &mut impl OpeningHost,
    controls: &Controls,
    flag: i16,
) -> i16 {
    let now = msget_ticks_1040_aaa0(host);
    if is_a_page_due(game, now) {
        turn_the_page(game, host, controls, now);
    }
    msdo_all_tasks_1040_ac99(host);
    let is_sent_away = game.is_opening_dismissed && flag == DISMISSAL_ENDS_THE_PAGES;
    if is_sent_away || game.are_opening_pages_over {
        game.are_opening_pages_over = true;
        close_the_opening_window(game, host);
    }
    i16::from(game.are_opening_pages_over)
}

fn is_a_page_due(game: &Game, now: i32) -> bool {
    let last_shown = game.opening_page_shown_at;
    last_shown < 0 || now.wrapping_sub(last_shown) >= TICKS_BETWEEN_PAGES
}

fn turn_the_page(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing + Resources),
    controls: &Controls,
    now: i32,
) {
    let page = game.next_opening_page;
    if page >= PAGE_COUNT {
        game.are_opening_pages_over = true;
    } else {
        show_ship(game, host, controls, page);
        game.next_opening_page = page.wrapping_add(1);
    }
    game.opening_page_shown_at = now;
}

fn close_the_opening_window(game: &mut Game, host: &mut (impl WindowSystem + Drawing)) {
    let window = &mut game.opening_window;
    mshide_window_of_1040_a80c(host, &window.screen);
    msdo_all_tasks_1040_ac99(host);
    win_release_1040_acac(host, &mut window.port, &mut window.screen);
}

/// The original's `show_ship`: brings the opening's page `page` onto the opening's window
/// with a wipe: its picture, numbered from 0x4b0, with a line from the text `BUILD<page+1>`.
/// The first page makes the window, over the backdrop where one is open, which a click or a
/// key then also sends away, and over the main window otherwise; later pages draw into the
/// window as the first left it.
///
/// Panics for a line that does not fit the original's line buffer, for a player's nation
/// whose words the original would read from beside its tables, and where a backdrop is
/// named but not open.
pub fn show_ship(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing + Resources),
    controls: &Controls,
    page: i16,
) {
    let mut picture = Port::default();
    grport_ctor(&mut picture);
    if page == FIRST_PAGE {
        open_the_opening_window(game, host);
    }
    host.load_picture(
        &mut picture,
        FIRST_PAGE_PICTURE.wrapping_add(page),
        PICTURE_FIRST_COLOR,
        PICTURE_COLOR_COUNT,
        GAME_PALETTE_AT,
    );
    host.set_game_palette_color(i16::from(TEXT_COLOR), TEXT_RED, TEXT_GREEN, TEXT_BLUE);
    host.set_text_color(TEXT_COLOR);
    host.sync_port_colors(&mut picture, GAME_PALETTE_AT);
    let first_line = first_line_of_the_text(game, host, page);
    if page == FIRST_PAGE {
        text_close();
        write_on_the_first_page(game, host, controls, &picture, &first_line);
    } else {
        write_on_a_later_page(game, host, &picture, first_line, page);
    }
    let wipe = Wipe {
        area: whole_of(&picture),
        x: 0,
        y: 0,
        transparent_color: WIPE_TRANSPARENT_COLOR,
        rows_at_a_time: WIPE_ROWS_AT_A_TIME,
    };
    do_fizzle(
        &mut game.random,
        host,
        &picture,
        &game.opening_window,
        &wipe,
    );
    text_close();
    host.dispose_port(&mut picture);
}

fn open_the_opening_window(game: &mut Game, host: &mut (impl WindowSystem + Drawing)) {
    let is_over_backdrop = is_backdrop(game) != WindowRef::NONE;
    let owner = if is_over_backdrop {
        open_backdrop(game).screen
    } else {
        game.main_window
    };
    let colors = game.game_palette;
    game_win_init(
        host,
        &mut game.opening_window,
        OPENING_WINDOW_OBJECT,
        &WINDOW_LOOK,
        GAME_PALETTE_AT,
        &colors,
        &owner,
    );
    if is_over_backdrop {
        let table = &mut open_backdrop(game).table;
        set_on_lclick_1040_ab03(table, OPENING_DISMISS_1040_7D94);
        set_on_rclick_1040_ab3c(table, OPENING_DISMISS_1040_7D94);
        set_on_keydown_after_1040_ab75(table, OPENING_DISMISS_1040_7D80);
    }
}

fn open_backdrop(game: &mut Game) -> &mut EventWindowParts {
    game.backdrop
        .as_mut()
        .unwrap_or_else(|| panic!("{ROUTINE} opens its window over a backdrop that is not open"))
}

/// Opens the page's text and gives its first line, in a line buffer as the original's.
fn first_line_of_the_text(
    game: &mut Game,
    host: &mut impl Resources,
    page: i16,
) -> [u8; LINE_BYTES] {
    let mut name = [0; TEXT_NAME_BYTES];
    append_text(&mut name, TEXT_NAME_START, ROUTINE);
    say_number(&mut name, page.wrapping_add(1));
    let reader = &mut game.text_reader;
    text_open(reader, host, Some(text_of(&name)));
    line_starting(text_get(reader))
}

/// Clears the window, writes the first line on the page, and shows the window, which a
/// key or a press of the mouse then sends away.
fn write_on_the_first_page(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing),
    controls: &Controls,
    picture: &Port,
    first_line: &[u8; LINE_BYTES],
) {
    let window = &mut game.opening_window;
    host.fill_port(&window.port, WINDOW_BACKGROUND);
    write_line(
        host,
        &game.fonts.small,
        picture,
        text_of(first_line),
        FIRST_LINE_Y,
    );
    copy_all_to_screen_1040_abe0(host, &window.port, &window.screen);
    win_center_1040_a778(host, &window.screen);
    set_on_keydown_1040_abfe(&mut window.table, OPENING_DISMISS_1040_7D80);
    set_on_lbutton_down_1040_ac37(&mut window.table, OPENING_DISMISS_1040_7D94);
    win_show_and_focus_1040_ac70(host, controls, &window.screen, &window.dialog);
    show_window_1040_a79d(host, controls, &window.screen, &window.dialog);
    msdo_all_tasks_1040_ac99(host);
}

/// Adds to the first line what the page says of the player, and writes it on the page.
fn write_on_a_later_page(
    game: &mut Game,
    host: &mut impl Drawing,
    picture: &Port,
    mut line: [u8; LINE_BYTES],
    page: i16,
) {
    let nation = game.header.player_nation();
    let pool = &game.text_pool;
    match page {
        PAGE_OF_THE_LEADER => {
            let difficulty = i16::from(game.header.difficulty());
            append_text(&mut line, SPACE, ROUTINE);
            say_string(
                &mut line,
                pool,
                word_of(&game.difficulty_words, difficulty, ROUTINE),
            );
            append_text(&mut line, COMMA, ROUTINE);
            write_line(
                host,
                &game.fonts.small,
                picture,
                text_of(&line),
                FIRST_LINE_Y,
            );
            let mut leader = line_starting(&leader_name(&game.nation_texts, nation, ROUTINE));
            append_text(&mut leader, COMMA, ROUTINE);
            write_line(
                host,
                &game.fonts.small,
                picture,
                text_of(&leader),
                SECOND_LINE_Y,
            );
            return;
        }
        PAGE_OF_THE_HOME_PORT => {
            let home_port = word_of(&game.data_words.home_ports, nation, ROUTINE);
            append_text(&mut line, SPACE, ROUTINE);
            say_string(&mut line, pool, home_port);
            append_text(&mut line, SPACE, ROUTINE);
            let rest = line_starting(text_get(&mut game.text_reader));
            append_text(&mut line, text_of(&rest), ROUTINE);
        }
        PAGE_OF_THE_RULER => {
            let ruler = if nation == DUTCH { DUTCH_RULER } else { RULER };
            append_text(&mut line, ruler, ROUTINE);
            let rest = line_starting(text_get(&mut game.text_reader));
            append_text(&mut line, text_of(&rest), ROUTINE);
            append_text(&mut line, SPACE, ROUTINE);
            say_string(
                &mut line,
                pool,
                word_of(&game.nation_names, nation, ROUTINE),
            );
            append_text(&mut line, text_get(&mut game.text_reader), ROUTINE);
        }
        PAGE_OF_THE_COUNTRY => {
            append_text(&mut line, SPACE, ROUTINE);
            say_string(
                &mut line,
                pool,
                word_of(&game.nation_names, nation, ROUTINE),
            );
            append_text(&mut line, FULL_STOP, ROUTINE);
        }
        _ => {}
    }
    write_line(
        host,
        &game.fonts.small,
        picture,
        text_of(&line),
        FIRST_LINE_Y,
    );
}

fn write_line(host: &mut impl Drawing, font: &Font, picture: &Port, text: &[u8], y: i16) {
    host.draw_text(picture, font, text, LINE_X, y, CENTERED);
}

/// A line buffer as the original's, holding `start`.
fn line_starting(start: &[u8]) -> [u8; LINE_BYTES] {
    let mut line = [0; LINE_BYTES];
    append_text(&mut line, start, ROUTINE);
    line
}

fn text_of(line: &[u8]) -> &[u8] {
    terminated_text(line, 0, ROUTINE)
}

fn whole_of(picture: &Port) -> Rect {
    Rect {
        left: 0,
        top: 0,
        right: port_width_1040_abae(picture),
        bottom: port_height_1040_abc7(picture),
    }
}

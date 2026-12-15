//! Making the window about the game, and letting go of it: a black window over the whole
//! desktop, and over it the window of the credits' page, with the pictures the credits are
//! drawn from.

use crate::about_credits::AboutWindowParts;
use crate::about_pictures::{init_letter_sprites, AboutPictures};
use crate::color_tables::{ctable_ctor, ctable_dtor};
use crate::desktop_backdrop::GAME_PALETTE_AT;
use crate::drawing::{port_height_1060_86e2, port_width_1060_86c9, Port, Sprite};
use crate::event_table::{set_on_keydown_1060_867d, set_on_lbutton_down_1060_8644, EventTable};
use crate::fathers::FATHER_COUNT;
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::port_making::grport_ctor;
use crate::screen_area::{Rect, ScreenBox};
use crate::window_classes::{FIRST_GAME_COLOR, GAME_COLOR_BYTES, GAME_COLOR_COUNT};
use crate::window_making::{event_win_init, game_win_init, part_of, EventWindowParts};
use crate::window_making_copies::{
    event_win_ctor_1060_6a56, event_win_dtor_1060_6fec, game_win_ctor_1060_69df,
    game_win_dtor_1060_7043,
};
use crate::window_marks::{ABOUT_WIN_KEYS, ABOUT_WIN_MOUSE};
use crate::window_object::WindowMaking;
use crate::window_ref::{EventWindow, Screen, WindowRef};
use crate::window_system::{
    msdo_all_tasks_1060_86b6, msshow_window_of_1060_8623, win_center_1060_85fe,
    win_set_back_color_1060_85da,
};

/// How far into the window object the original keeps the window over the whole desktop.
const BACKDROP_PART_OFFSET: u16 = 0xc4;
const WINDOW_STYLE: i16 = 0x801;
const BLACK: i16 = 0;

const PAGE_PICTURE: i16 = 0x2ee;
const PAGE_FIRST_COLOR: i16 = 0x10;
const PAGE_COLOR_COUNT: i16 = 0xd2;
const TILE_PICTURE: i16 = 0xcb;
const TILE_FIRST_COLOR: i16 = 0xd3;
const TILE_COLOR_COUNT: i16 = 0x18;
const TILE_TRANSPARENT_COLOR: u8 = 0x78;
/// How high each of the two strips of the page is that the credits are drawn between.
const STRIP_HEIGHT: i16 = 0x64;

const NOT_SHOWN: i16 = 0;
const FIRST_STEP: i16 = 0;

/// The original's `AboutWin::AboutWin`: hides the menu bar, keeps the colours the window
/// changes, and shows a black window over the whole desktop that a click or a key hurries
/// on. It loads the page of the credits and the tile behind the logo, keeps the page's top
/// and bottom strips, and opens the window of the page over the black one, centred, with
/// the same handlers and the page drawn on it. The credits start at their first step with
/// no portrait shown, and the letters are loaded.
///
/// The window object is at `object`, and the window over the whole desktop is a part of it.
pub fn about_win_ctor(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    object: WindowRef,
) -> AboutWindowParts {
    let mut about = unmade_about_window(game, host);
    let mut cut_from = Port::default();
    grport_ctor(&mut cut_from);
    host.hide_menu_bar();
    let desktop = host.desktop_size();
    host.copy_palette_colors(
        &game.game_palette,
        FIRST_GAME_COLOR,
        GAME_COLOR_COUNT,
        &mut about.saved_colors,
    );
    show_backdrop(game, host, &mut about.backdrop, object, &desktop);
    load_picture(
        host,
        &mut about.page,
        PAGE_PICTURE,
        PAGE_FIRST_COLOR,
        PAGE_COLOR_COUNT,
    );
    load_picture(
        host,
        &mut cut_from,
        TILE_PICTURE,
        TILE_FIRST_COLOR,
        TILE_COLOR_COUNT,
    );
    cut_the_tile(host, &mut about.tile, &cut_from);
    keep_the_strips(host, &mut about);
    open_the_page_window(game, host, &mut about, object);
    about.shown = [NOT_SHOWN; FATHER_COUNT];
    game.about_step = FIRST_STEP;
    init_letter_sprites(host, &mut about.pictures);
    game.is_about_done = false;
    host.dispose_port(&mut cut_from);
    about
}

/// The original's `AboutWin::~AboutWin`: lets go of the window's pictures, its ports and its
/// colour table, then closes the black window and the page's window, each part in the
/// reverse of the order it was made in.
pub fn about_win_dtor(host: &mut (impl Drawing + WindowSystem), about: &mut AboutWindowParts) {
    host.dispose_sprite(&mut about.tile);
    for letter in about.pictures.letters.iter_mut().rev() {
        host.dispose_sprite(letter);
    }
    host.dispose_sprite(&mut about.pictures.logo);
    for port in [&mut about.overlay, &mut about.background, &mut about.page] {
        host.dispose_port(port);
    }
    ctable_dtor(host, &about.colors);
    let backdrop = &mut about.backdrop;
    event_win_dtor_1060_6fec(host, &mut backdrop.screen, &mut backdrop.table);
    game_win_dtor_1060_7043(host, &mut about.window);
}

/// The window object as its parts' own constructors leave it, before its body runs.
fn unmade_about_window(game: &mut Game, host: &mut impl Drawing) -> AboutWindowParts {
    let mut window = Default::default();
    game_win_ctor_1060_69df(&mut window);
    let mut backdrop = EventWindowParts {
        screen: Screen::default(),
        table: EventTable::EMPTY,
        events: EventWindow::default(),
    };
    event_win_ctor_1060_6a56(
        &mut backdrop.screen,
        &mut backdrop.table,
        &mut backdrop.events,
    );
    let colors = ctable_ctor(&mut game.random, host);
    let mut about = AboutWindowParts {
        window,
        backdrop,
        colors,
        saved_colors: [0; GAME_COLOR_BYTES],
        page: Port::default(),
        background: Port::default(),
        overlay: Port::default(),
        whole: Rect::default(),
        top_strip: Rect::default(),
        bottom_strip: Rect::default(),
        pictures: AboutPictures::EMPTY,
        tile: Sprite::EMPTY,
        start: 0,
        last: 0,
        shown: [0; FATHER_COUNT],
    };
    for port in [&mut about.page, &mut about.background, &mut about.overlay] {
        grport_ctor(port);
    }
    about
}

fn show_backdrop(
    game: &Game,
    host: &mut impl WindowSystem,
    backdrop: &mut EventWindowParts,
    object: WindowRef,
    desktop: &Rect,
) {
    let making = WindowMaking {
        title: b"",
        style: WINDOW_STYLE,
        place: ScreenBox {
            x: 0,
            y: 0,
            width: desktop.right,
            height: desktop.bottom,
        },
    };
    event_win_init(
        host,
        &mut backdrop.screen,
        &mut backdrop.table,
        part_of(object, BACKDROP_PART_OFFSET),
        &making,
        GAME_PALETTE_AT,
        &game.game_palette,
    );
    win_set_back_color_1060_85da(host, &backdrop.screen, BLACK);
    win_center_1060_85fe(host, &backdrop.screen);
    msshow_window_of_1060_8623(host, &backdrop.screen);
    hurry_on_click_or_key(&mut backdrop.table);
    msdo_all_tasks_1060_86b6(host);
}

fn hurry_on_click_or_key(table: &mut EventTable) {
    set_on_lbutton_down_1060_8644(table, ABOUT_WIN_MOUSE);
    set_on_keydown_1060_867d(table, ABOUT_WIN_KEYS);
}

fn load_picture(
    host: &mut impl Drawing,
    port: &mut Port,
    picture: i16,
    first_color: i16,
    color_count: i16,
) {
    host.load_picture(port, picture, first_color, color_count, GAME_PALETTE_AT);
}

/// Cuts the whole of the picture loaded into `cut_from` into the tile behind the logo.
fn cut_the_tile(host: &mut impl Drawing, tile: &mut Sprite, cut_from: &Port) {
    host.extract_sprite(
        tile,
        cut_from,
        TILE_TRANSPARENT_COLOR,
        0,
        0,
        port_width_1060_86c9(cut_from),
        port_height_1060_86e2(cut_from),
    );
}

/// Copies the top strip of the page into the background and its bottom strip into the
/// overlay, each at the top of a port as large as a strip.
fn keep_the_strips(host: &mut impl Drawing, about: &mut AboutWindowParts) {
    let page_width = port_width_1060_86c9(&about.page);
    let page_height = port_height_1060_86e2(&about.page);
    about.top_strip = area(0, 0, page_width, STRIP_HEIGHT);
    host.init_port(&mut about.background, Some(&about.top_strip));
    host.copy_to_port(
        &about.page,
        &about.background,
        &about.top_strip,
        &about.top_strip,
    );
    about.bottom_strip = area(
        0,
        page_height.wrapping_sub(STRIP_HEIGHT),
        page_width,
        page_height,
    );
    host.init_port(&mut about.overlay, Some(&about.top_strip));
    host.copy_to_port(
        &about.page,
        &about.overlay,
        &about.bottom_strip,
        &about.top_strip,
    );
}

fn open_the_page_window(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    about: &mut AboutWindowParts,
    object: WindowRef,
) {
    let page_width = port_width_1060_86c9(&about.page);
    let page_height = port_height_1060_86e2(&about.page);
    about.whole = area(0, 0, page_width, page_height);
    let making = WindowMaking {
        title: b"",
        style: WINDOW_STYLE,
        place: ScreenBox {
            x: 0,
            y: 0,
            width: page_width,
            height: page_height,
        },
    };
    game_win_init(
        host,
        &mut about.window,
        object,
        &making,
        GAME_PALETTE_AT,
        &game.game_palette,
        &about.backdrop.screen,
    );
    win_center_1060_85fe(host, &about.window.screen);
    hurry_on_click_or_key(&mut about.window.table);
    host.copy_to_port(&about.page, &about.window.port, &about.whole, &about.whole);
}

fn area(left: i16, top: i16, right: i16, bottom: i16) -> Rect {
    Rect {
        left,
        top,
        right,
        bottom,
    }
}

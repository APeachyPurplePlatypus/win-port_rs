//! The window that shows a picture over the desktop while the game waits on it.

use crate::control_chain::Controls;
use crate::desktop_backdrop::GAME_PALETTE_AT;
use crate::event_table::{
    set_on_keydown_after_1050_8544, set_on_lclick_1050_8f80, set_on_rclick_1050_8fb9, EventTable,
    Handler,
};
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::screen_area::{rect_height_1050_832b, rect_width_1050_830c, ScreenBox};
use crate::window_classes::{SuperWindowParts, FIRST_GAME_COLOR, GAME_COLOR_COUNT};
use crate::window_making::{event_win_init, game_win_init, part_of};
use crate::window_object::WindowMaking;
use crate::window_ref::WindowRef;
use crate::window_system::{
    copy_all_to_screen_1050_843b, dialog_dispose_window_1050_906a, msdo_all_tasks_1050_8be7,
    mshide_window_of_1050_8cd8, msshow_window_of_1050_8ff2, show_window_1050_8bc8,
    win_center_1050_851f, win_set_back_color_1050_8f5c,
};

/// Where the original keeps [`crate::window_marks::super_win_left_mouse_down`].
pub const SUPER_WIN_LEFT_MOUSE_DOWN: Handler = Handler(0x1050_6bfb);
/// Where the original keeps [`crate::window_marks::super_win_right_mouse_down`].
pub const SUPER_WIN_RIGHT_MOUSE_DOWN: Handler = Handler(0x1050_6c16);
/// Where the original keeps [`crate::window_marks::super_win_key_down`].
pub const SUPER_WIN_KEY_DOWN: Handler = Handler(0x1050_6c31);

/// How far into the window object the original keeps the window as large as the desktop.
const BACKDROP_PART_OFFSET: u16 = 0xc4;
const WINDOW_STYLE: i16 = 0x801;
const BLACK: i16 = 0;
const PICTURE_PLACE: ScreenBox = ScreenBox {
    x: 0,
    y: 0,
    width: 0x280,
    height: 0x1e0,
};

/// The original's `SuperWin_Init`: hides the menu bar, keeps the colours the game may change,
/// opens a black window as large as the desktop and over it the window of the picture, has a
/// click of either button or a key on either send the window away, and shows them.
pub fn super_win_init(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing),
    window: &mut SuperWindowParts,
    object: WindowRef,
) {
    host.hide_menu_bar();
    game.is_modal_done = false;
    host.copy_palette_colors(
        &game.game_palette,
        FIRST_GAME_COLOR,
        GAME_COLOR_COUNT,
        &mut window.saved_colors,
    );
    let desktop = host.desktop_size();
    let backdrop = WindowMaking {
        title: b"",
        style: WINDOW_STYLE,
        place: ScreenBox {
            x: 0,
            y: 0,
            width: rect_width_1050_830c(&desktop),
            height: rect_height_1050_832b(&desktop),
        },
    };
    event_win_init(
        host,
        &mut window.backdrop_screen,
        &mut window.backdrop_table,
        part_of(object, BACKDROP_PART_OFFSET),
        &backdrop,
        GAME_PALETTE_AT,
        &game.game_palette,
    );
    win_set_back_color_1050_8f5c(host, &window.backdrop_screen, BLACK);
    let picture = WindowMaking {
        title: b"",
        style: WINDOW_STYLE,
        place: PICTURE_PLACE,
    };
    game_win_init(
        host,
        &mut window.window,
        object,
        &picture,
        GAME_PALETTE_AT,
        &game.game_palette,
        &window.backdrop_screen,
    );
    send_away_on_click_or_key(&mut window.window.table);
    send_away_on_click_or_key(&mut window.backdrop_table);
    msshow_window_of_1050_8ff2(host, &window.backdrop_screen);
    msdo_all_tasks_1050_8be7(host);
}

fn send_away_on_click_or_key(table: &mut EventTable) {
    set_on_lclick_1050_8f80(table, SUPER_WIN_LEFT_MOUSE_DOWN);
    set_on_rclick_1050_8fb9(table, SUPER_WIN_RIGHT_MOUSE_DOWN);
    set_on_keydown_after_1050_8544(table, SUPER_WIN_KEY_DOWN);
}

/// The original's `SuperWin_Execute`: shows a window that shows a picture over the desktop,
/// in the middle of the desktop, and handles the system's events until a handler says the
/// game's modal wait is done, which leaves it not done again.
pub fn super_win_execute(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    controls: &Controls,
    window: &mut SuperWindowParts,
) {
    let shown = &mut window.window;
    copy_all_to_screen_1050_843b(host, &shown.port, &shown.screen);
    win_center_1050_851f(host, &shown.screen);
    show_window_1050_8bc8(host, controls, &shown.screen, &shown.dialog);
    msdo_all_tasks_1050_8be7(host);
    while !game.is_modal_done {
        host.do_modal_task(game, shown);
    }
    msdo_all_tasks_1050_8be7(host);
    game.is_modal_done = false;
}

/// The original's `SuperWin_GoAway`: puts the menu bar back, hides the window, gives the
/// palette back the colours saved for it, then hides and closes the window as large as the
/// desktop, letting the system handle what is waiting after each.
pub fn super_win_go_away(host: &mut (impl Drawing + WindowSystem), window: &mut SuperWindowParts) {
    host.show_menu_bar();
    mshide_window_of_1050_8cd8(host, &window.window.screen);
    host.fill_game_palette(FIRST_GAME_COLOR, GAME_COLOR_COUNT, &window.saved_colors);
    msdo_all_tasks_1050_8be7(host);
    mshide_window_of_1050_8cd8(host, &window.backdrop_screen);
    dialog_dispose_window_1050_906a(host, &mut window.backdrop_screen);
    msdo_all_tasks_1050_8be7(host);
}

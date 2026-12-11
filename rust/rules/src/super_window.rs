//! The window that shows a picture over the desktop while the game waits on it.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::window_classes::{SuperWindowParts, FIRST_GAME_COLOR, GAME_COLOR_COUNT};
use crate::window_system::{
    copy_all_to_screen_1050_843b, dialog_dispose_window_1050_906a, msdo_all_tasks_1050_8be7,
    mshide_window_of_1050_8cd8, show_window_1050_8bc8, win_center_1050_851f,
};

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

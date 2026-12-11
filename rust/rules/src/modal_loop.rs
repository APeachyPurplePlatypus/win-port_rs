//! A window's modal loop: the game waits on the system's events until a handler of the
//! window ends the loop.

use crate::game::Game;
use crate::host::WindowSystem;
use crate::window_making::GameWindowParts;
use crate::window_ref::{get_win_1060_ab6e, EventWindow, Screen, WindowRef};

/// A window object that can run a modal loop: what the original reaches through its
/// pointer to the object.
pub trait ModalWindow {
    fn screen(&self) -> &Screen;
    fn events(&mut self) -> &mut EventWindow;
}

impl ModalWindow for GameWindowParts {
    fn screen(&self) -> &Screen {
        &self.screen
    }

    fn events(&mut self) -> &mut EventWindow {
        &mut self.events
    }
}

const RUNNING: i16 = 1;

/// The original's `EventWin_Modal`: makes a window the game's modal window and handles the
/// system's events, with the window that owns it taking no input, until a handler ends the
/// window's loop. `address` is where the original keeps the window object.
pub fn event_win_modal(
    game: &mut Game,
    system: &mut impl WindowSystem,
    window: &mut impl ModalWindow,
    address: WindowRef,
) {
    window.events().running = RUNNING;
    game.modal_window = address;
    let system_window = get_win_1060_ab6e(window.screen());
    system.disable_parent(system_window);
    while window.events().running != 0 {
        system.do_modal_task(game, window);
    }
    system.enable_parent(system_window);
}

//! Whether the player, closing the main window, leaves the game.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::popup_text::PopupFonts;
use crate::text_dialogs::ask_text_resource;
use crate::window_classes::ReportWindowParts;

/// The text that asks the player whether to leave the game for the operating system.
const LEAVE_QUESTION: &[u8] = b"DOS";
/// The answer to it that leaves.
const ANSWER_LEAVE: i16 = 2;
const MAY_CLOSE: i16 = 1;
const MAY_NOT_CLOSE: i16 = 0;

/// The original's `MainWin_CanClose`: asks the player whether to leave the game. Leaving stops
/// the watch for the system running low on memory, notes that the game is to end, and lets
/// the main window close.
pub fn main_win_can_close(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) -> i16 {
    let answer = ask_text_resource(game, host, controls, report, LEAVE_QUESTION, fonts);
    if answer != ANSWER_LEAVE {
        return MAY_NOT_CLOSE;
    }
    host.disable_low_memory_check();
    game.is_quitting = true;
    MAY_CLOSE
}

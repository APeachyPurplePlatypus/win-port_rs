//! The cheat menu's own entries.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::popup_text::PopupFonts;
use crate::text_dialogs::ask_text_resource;
use crate::window_classes::ReportWindowParts;

const MEMORY_TEXT: &[u8] = b"MEMORY";

/// The original's `memory_check`: shows the text about the program's memory, and nothing
/// else.
pub fn memory_check(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &ReportWindowParts,
    fonts: PopupFonts,
) {
    ask_text_resource(game, host, controls, report, MEMORY_TEXT, fonts);
}

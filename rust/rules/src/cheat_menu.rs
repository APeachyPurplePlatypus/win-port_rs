//! The cheat menu's own entries.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::message_arguments::set_text_arg_i_1048_db6a;
use crate::popup_text::PopupFonts;
use crate::text_dialogs::ask_text_resource;
use crate::window_classes::ReportWindowParts;

const MEMORY_TEXT: &[u8] = b"MEMORY";
const TEST_TEXT: &[u8] = b"TEST";

const INDEPENDENCE_DECLARED: i16 = 0x1;
const INTERVENTION_DECLARED: i16 = 0x2;
const REVOLUTION_WON: i16 = 0x8;
/// The game's flags of the war of independence, which the test entry starts over.
const WAR_OF_INDEPENDENCE_FLAGS: i16 =
    INDEPENDENCE_DECLARED | INTERVENTION_DECLARED | REVOLUTION_WON;

const UNIT_COUNT_ARGUMENT: i16 = 0;
const COLONY_COUNT_ARGUMENT: i16 = 1;

/// The original's `memory_check`: shows the text about the program's memory, and nothing
/// else.
pub fn memory_check(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    ask_text_resource(game, host, controls, report, MEMORY_TEXT, fonts);
}

/// The original's `test_routine`: undoes the declaration of independence, the
/// intervention and the revolution's victory, and shows the TEST text with the counts of
/// units and colonies.
pub fn test_routine(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let flags = game.header.game_flags() & !WAR_OF_INDEPENDENCE_FLAGS;
    game.header.set_game_flags(flags);
    let (unit_count, colony_count) = (game.header.unit_count(), game.header.colony_count());
    set_text_arg_i_1048_db6a(&mut game.message_arguments, UNIT_COUNT_ARGUMENT, unit_count);
    set_text_arg_i_1048_db6a(
        &mut game.message_arguments,
        COLONY_COUNT_ARGUMENT,
        colony_count,
    );
    ask_text_resource(game, host, controls, report, TEST_TEXT, fonts);
}

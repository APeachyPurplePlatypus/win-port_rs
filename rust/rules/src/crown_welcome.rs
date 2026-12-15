//! The king's welcome to a power new to the game.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::message_arguments::{popup_say, set_name_slot_1048_de36};
use crate::nation::leader_name;
use crate::popup_text::PopupFonts;
use crate::screen_titles::word_of;
use crate::text_dialogs::ask_text_resource;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "king_welcome";

const WELCOME_TEXT: &[u8] = b"KINGWELCOME0";
const DIFFICULTY_SLOT: i16 = 0;
const LEADER_SLOT: i16 = 1;

/// The original's `king_welcome`: names the level of difficulty and the current power's
/// leader in the king's welcome, and shows it.
pub fn king_welcome(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let difficulty = i16::from(game.header.difficulty());
    let difficulty_word = word_of(&game.difficulty_words, difficulty, ROUTINE);
    popup_say(game, DIFFICULTY_SLOT, difficulty_word);
    let leader = leader_name(&game.nation_texts, game.current.nation, ROUTINE);
    set_name_slot_1048_de36(&mut game.message_arguments, LEADER_SLOT, &leader);
    ask_text_resource(game, host, controls, report, WELCOME_TEXT, fonts);
}

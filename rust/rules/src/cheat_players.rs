//! The cheat menu's entry that hands a power to the human player.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_redraw::draw_map;
use crate::nation::{NationControl, EUROPEAN_NATION_COUNT};
use crate::popup_text::PopupFonts;
use crate::text_dialogs::ask_text_resource;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "CheatMenuHuman";

const HUMAN_PLAYER_TEXT: &[u8] = b"SETHUMAN";
const AUTOPLAY_TEXT: &[u8] = b"SETAUTO";
const CANCELLED: i16 = -1;
/// The answer to the question of autoplay that turns it on.
const AUTOPLAY_CHOSEN: i16 = 1;
const ASKING_FIGURE: i16 = 3;

/// The original's `CheatMenuHuman`: asks which power the human player is to lead. Every
/// power goes to the computer, and the one chosen back to the human, who then leads it,
/// takes its turn and sees its map. Choosing past the four powers asks instead whether
/// the game is to play on by itself. Unless cancelled, the turn starts again from choosing
/// a unit.
pub fn cheat_menu_human(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    game.popup_figure = ASKING_FIGURE;
    let answer = ask_text_resource(game, host, controls, report, HUMAN_PLAYER_TEXT, fonts);
    if answer != CANCELLED {
        let nation = answer.wrapping_sub(1);
        hand_every_power_to_the_computer(game);
        if nation < i16::from(EUROPEAN_NATION_COUNT) {
            hand_to_the_human(game, nation);
            draw_map(game, host, controls, report, true, fonts);
        } else if ask_text_resource(game, host, controls, report, AUTOPLAY_TEXT, fonts)
            == AUTOPLAY_CHOSEN
        {
            game.is_autoplay = true;
        }
    }
    game.is_unit_reselected = true;
}

fn hand_every_power_to_the_computer(game: &mut Game) {
    for nation_text in game
        .nation_texts
        .iter_mut()
        .take(usize::from(EUROPEAN_NATION_COUNT))
    {
        nation_text.set_control(NationControl::COMPUTER);
    }
}

fn hand_to_the_human(game: &mut Game, nation: i16) {
    let nation_text = usize::try_from(nation)
        .ok()
        .and_then(|nation| game.nation_texts.get_mut(nation))
        .unwrap_or_else(|| {
            panic!("{ROUTINE} hands nation {nation} to the human player, outside the table")
        });
    nation_text.set_control(NationControl::HUMAN);
    game.header.set_player_nation(nation);
    game.header.set_turn_nation(nation);
    game.header.set_view_nation(nation);
}

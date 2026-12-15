//! A power's first landfall in the New World, where its player names the land.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::nation::{NationText, COUNTRY_OFFSET};
use crate::popup_asking::popup_ask_nocancel;
use crate::popup_text::{PopupFonts, PopupText};
use crate::record::{field_position, table_byte_mut};
use crate::text::terminated_text;
use crate::text_dialogs::popm;
use crate::window_classes::ReportWindowParts;
use crate::woodcut_showing::woodcut;

const ROUTINE: &str = "land_ho";
const DISCOVERY_OF_THE_NEW_WORLD: i16 = 1;
const FIRST_FIGURE: i16 = 0;
const NAMING_THE_LAND: &[u8] = b"LANDHO";
/// The longest name the player may give the land: the country's field less its terminator.
const LONGEST_COUNTRY_NAME: i16 = 0x17;
const TUTORIAL_FLAG: i16 = 0x0080;
const TUTORIAL_TEXT: &[u8] = b"TUTORIAL2";
const TERMINATOR: u8 = 0;

/// The original's `land_ho`: shows the woodcut of the discovery of the New World, asks the
/// player of the power whose turn it is to name its land, offering the name it has, and
/// keeps the answer as its country. In the tutorial its next step is shown.
#[allow(clippy::too_many_arguments)]
pub fn land_ho(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    woodcut(game, host, clock, controls, DISCOVERY_OF_THE_NEW_WORLD);
    game.popup_figure = FIRST_FIGURE;
    let nation = game.header.turn_nation();
    let offered_name = country_name(game, nation);
    let text = PopupText {
        name: NAMING_THE_LAND,
        chosen: LONGEST_COUNTRY_NAME,
        typed: Some(&offered_name),
    };
    popup_ask_nocancel(game, host, controls, report, text, fonts);
    // The answer is in the first name slot, which the original copies as one text with the
    // slots after it.
    let answer = terminated_text(&game.message_arguments.names, 0, ROUTINE).to_vec();
    copy_into_the_country(game, nation, &answer);
    if game.header.game_flags() & TUTORIAL_FLAG != 0 {
        popm(game, host, controls, report, TUTORIAL_TEXT, 0, fonts);
    }
}

fn country_name(game: &Game, nation: i16) -> Vec<u8> {
    terminated_text(game.nation_texts[nation as usize].country(), 0, ROUTINE).to_vec()
}

/// Copies the name and its terminator into the country's field, as the original's string
/// copy does: a name too long for the field runs on into the bytes after it.
fn copy_into_the_country(game: &mut Game, nation: i16, name: &[u8]) {
    let start = field_position::<NationText>(nation, COUNTRY_OFFSET);
    for (place, &byte) in name.iter().chain([TERMINATOR].iter()).enumerate() {
        *table_byte_mut(&mut game.nation_texts, start + place as i32, ROUTINE) = byte;
    }
}

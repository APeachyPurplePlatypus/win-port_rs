//! The message that tells the player of something in one of their colonies.

use crate::colony::NAME_OFFSET;
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Handlers, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::map_redraw::possibly_center;
use crate::message_arguments::set_name_slot_1018_b3f6;
use crate::popup::Popup;
use crate::popup_closing::popup_dtor;
use crate::popup_lists::popup_item;
use crate::popup_making::popup_ctor;
use crate::popup_running::popup_run_thunk_1018_b44f;
use crate::popup_text::PopupFonts;
use crate::sound::sound_play;
use crate::text::{strings, terminated_text};
use crate::text_dialogs::show_plain_dialog_1018_b41f;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "possible_popup";

const ANNOUNCEMENT_POPUP_BYTES: u16 = 0x800;
const PLAIN_DIALOG: i16 = 0;
const COLONY_NAME_SLOT: i16 = 0;
/// The column that stands for the colony's own square.
const COLONY_SQUARE: i16 = 0;
/// The figure shown once no message is told.
const NO_FIGURE: i16 = -1;

const MISC_CONTINUE_TURN: usize = 34;
const MISC_ZOOM_TO_COLONY: usize = 35;
const CONTINUE_TURN_ITEM: i16 = 1;
const ZOOM_TO_COLONY_ITEM: i16 = 2;
/// The popup's answer for its second choice, "zoom to colony", one more than its id.
const ZOOM_TO_COLONY_ANSWER: i16 = ZOOM_TO_COLONY_ITEM + 1;

/// The original's `possible_popup`: tells the player of something in the current colony,
/// when it is theirs, with the message named `message`, showing `figure`, and with `sound`
/// played when it is above nought. Off the colony screen the map is first brought to
/// (`x`, `y`), or to the colony when `x` is nought; and with `ask` not nought the player may
/// also continue the turn or zoom to the colony. Gives whether they zoomed to it, keeping
/// `remember` as the colony mode then unless it is below nought.
#[allow(clippy::too_many_arguments)]
pub fn possible_popup(
    game: &mut Game,
    host: &mut (impl Drawing
              + Handlers
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    message: &[u8],
    ask: i16,
    remember: i16,
    (x, y): (i16, i16),
    figure: i16,
    sound: i16,
    fonts: PopupFonts,
) -> bool {
    let mut popup = Popup::default();
    popup_ctor(
        host,
        &mut popup,
        ANNOUNCEMENT_POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    let is_zoomed_to = game.current.is_colony_of_viewing_player
        && tell_of_the_colony(
            game,
            host,
            controls,
            report,
            &mut popup,
            message,
            ask,
            (x, y),
            figure,
            sound,
            fonts,
        ) == ZOOM_TO_COLONY_ANSWER;
    if is_zoomed_to && remember >= 0 {
        game.colony_mode = remember as u8;
    }
    game.popup_figure = NO_FIGURE;
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
    is_zoomed_to
}

/// Shows the message about the current colony, and gives the popup's answer.
#[allow(clippy::too_many_arguments)]
fn tell_of_the_colony(
    game: &mut Game,
    host: &mut (impl Drawing
              + Handlers
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    popup: &mut Popup,
    message: &[u8],
    ask: i16,
    square: (i16, i16),
    figure: i16,
    sound: i16,
    fonts: PopupFonts,
) -> i16 {
    let colony = game.colonies[game.current.colony_record];
    if !game.is_colony_window_open {
        let (x, y) = if square.0 == COLONY_SQUARE {
            (i16::from(colony.x()), i16::from(colony.y()))
        } else {
            square
        };
        possibly_center(game, host, controls, report, (x, y), (x, y), false, fonts);
    }
    let name = terminated_text(&colony.0, NAME_OFFSET, ROUTINE);
    set_name_slot_1018_b3f6(&mut game.message_arguments, COLONY_NAME_SLOT, name);
    game.popup_figure = figure;
    show_plain_dialog_1018_b41f(
        game,
        host,
        controls,
        report,
        popup,
        message,
        PLAIN_DIALOG,
        fonts,
    );
    if ask != 0 && !game.is_colony_window_open {
        add_word_item(game, host, popup, MISC_CONTINUE_TURN, CONTINUE_TURN_ITEM);
        add_word_item(game, host, popup, MISC_ZOOM_TO_COLONY, ZOOM_TO_COLONY_ITEM);
    }
    if sound > 0 {
        sound_play(game, host, sound as u16);
    }
    popup_run_thunk_1018_b44f(game, host, controls, popup, report)
}

fn add_word_item(
    game: &Game,
    host: &mut impl WindowSystem,
    popup: &mut Popup,
    misc_word: usize,
    id: i16,
) {
    let font = popup.font;
    let word = strings(&game.text_pool, game.misc_words[misc_word]);
    popup_item(host, popup, &font, word, id);
}

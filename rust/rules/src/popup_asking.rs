//! Asks the player through a popup started from a text: the popup is run, and started and
//! run again, for as long as it is answered with nothing in the first name slot.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::popup::Popup;
use crate::popup_closing::popup_dtor;
use crate::popup_making::{popup_ctor, PopupPlace};
use crate::popup_running::{run_popup, TypedTextDestination};
use crate::popup_sizing::HAS_A_CANCEL_BUTTON;
use crate::popup_text::{popup_start, PopupFonts, PopupText, POPUP_STARTED};
use crate::text::TERMINATOR;
use crate::window_classes::ReportWindowParts;

/// How many bytes an asking popup's block holds for its texts and lists.
const ASKING_POPUP_BYTES: u16 = 0x800;
/// What a popup gives when the player cancels it.
const CANCELLED: i16 = -1;

/// Whether the popup asking keeps the button that cancels it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cancelling {
    Allowed,
    Refused,
}

/// The original's `popup_ask`: asks through the popup the text describes, with a button that
/// cancels it, until the player cancels or leaves something in the first name slot. Gives
/// the popup's answer, nought where there is no such text.
pub fn popup_ask(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &ReportWindowParts,
    text: PopupText,
    fonts: PopupFonts,
) -> i16 {
    ask(
        game,
        host,
        controls,
        report,
        text,
        fonts,
        Cancelling::Allowed,
    )
}

/// The original's `popup_ask_nocancel`: as [`popup_ask`], with the popup's button that
/// cancels taken away each time it is run.
pub fn popup_ask_nocancel(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &ReportWindowParts,
    text: PopupText,
    fonts: PopupFonts,
) -> i16 {
    ask(
        game,
        host,
        controls,
        report,
        text,
        fonts,
        Cancelling::Refused,
    )
}

fn ask(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &ReportWindowParts,
    text: PopupText,
    fonts: PopupFonts,
    cancelling: Cancelling,
) -> i16 {
    let framing = PopupFraming::of(game);
    let mut popup = Popup::default();
    popup_ctor(
        host,
        &mut popup,
        ASKING_POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    let mut answer = 0;
    let mut is_started = start(game, host, controls, &mut popup, text, fonts);
    while is_started {
        if cancelling == Cancelling::Refused {
            popup.flags &= !HAS_A_CANCEL_BUTTON;
        }
        let destination = TypedTextDestination::FirstNameSlot;
        answer = run_popup(game, host, controls, &mut popup, report, destination);
        if answer == CANCELLED || !is_first_name_slot_empty(game) {
            break;
        }
        is_started = start(game, host, controls, &mut popup, text, fonts);
        framing.restore(game);
    }
    popup_dtor(game, host, controls, &mut popup, fonts.normal);
    answer
}

fn start(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + Resources),
    controls: &mut Controls,
    popup: &mut Popup,
    text: PopupText,
    fonts: PopupFonts,
) -> bool {
    let place = PopupPlace::default();
    popup_start(
        game,
        host,
        controls,
        popup,
        text,
        place,
        HAS_A_CANCEL_BUTTON,
        fonts,
    ) == POPUP_STARTED
}

fn is_first_name_slot_empty(game: &Game) -> bool {
    game.message_arguments.names[0] == TERMINATOR
}

/// The figure, tribe and nation a popup is framed with, which running it forgets.
struct PopupFraming {
    figure: i16,
    tribe: i16,
    nation: i16,
}

impl PopupFraming {
    fn of(game: &Game) -> PopupFraming {
        PopupFraming {
            figure: game.popup_figure,
            tribe: game.popup_tribe,
            nation: game.popup_nation,
        }
    }

    fn restore(&self, game: &mut Game) {
        game.popup_figure = self.figure;
        game.popup_tribe = self.tribe;
        game.popup_nation = self.nation;
    }
}

//! Asks the player through a popup started from a text and gives the answer: a dialog run
//! once, or a question run again for as long as it is answered with nothing in the first
//! name slot.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::popup::{popup_help_me, Popup};
use crate::popup_closing::popup_dtor;
use crate::popup_lists::{popup_get_check, popup_set_check};
use crate::popup_making::{popup_ctor, PopupPlace};
use crate::popup_running::{popup_run_default, run_popup, TypedTextDestination};
use crate::popup_sizing::HAS_A_CANCEL_BUTTON;
use crate::popup_text::{popup_start, PopupFonts, PopupText, CHECK_BOX_FLAG, POPUP_STARTED};
use crate::text::{write_decimal, LONGEST_NUMBER_BYTES, TERMINATOR};
use crate::text_edit::atol_1050_8de2;
use crate::window_classes::ReportWindowParts;

/// How many bytes the block of a popup run here holds for its texts and lists.
const ASKING_POPUP_BYTES: u16 = 0x800;
/// How many letters the box asking for a number takes.
const NUMBER_LETTER_LIMIT: i16 = 5;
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
    report: &mut ReportWindowParts,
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
    report: &mut ReportWindowParts,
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

/// The original's `popup_ask_number`: asks through the popup the text describes, its box
/// starting with `number`, as [`popup_ask`] does, and keeps the number the first name slot
/// then starts with as the first number of the messages. Gives the popup's answer.
pub fn popup_ask_number(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    name: &[u8],
    number: i16,
    fonts: PopupFonts,
) -> i16 {
    let mut digits = [0; LONGEST_NUMBER_BYTES];
    let text = PopupText {
        name,
        chosen: NUMBER_LETTER_LIMIT,
        typed: Some(write_decimal(i32::from(number), &mut digits)),
    };
    let answer = popup_ask(game, host, controls, report, text, fonts);
    let typed_number = atol_1050_8de2(&game.message_arguments.names);
    game.message_arguments.numbers[0] = i32::from(typed_number);
    answer
}

/// The original's `run_text_dialog`: runs the popup the text describes once, placed and
/// flagged as given, and gives its answer, nought where there is no such text. Check boxes
/// start as the game's check marks say and leave their marks there; which extra button
/// closed the popup and whether it offered help are kept.
#[allow(clippy::too_many_arguments)]
pub fn run_text_dialog(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    name: &[u8],
    chosen: i16,
    place: PopupPlace,
    kind: i16,
    fonts: PopupFonts,
) -> i16 {
    let mut popup = Popup::default();
    popup_ctor(
        host,
        &mut popup,
        ASKING_POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    game.dialog_offered_help = 0;
    let text = PopupText {
        name,
        chosen,
        typed: None,
    };
    let mut answer = chosen;
    if popup_start(
        game, host, controls, report, &mut popup, text, place, kind, fonts,
    ) == POPUP_STARTED
    {
        answer = run_dialog(game, host, controls, &mut popup, report);
    }
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
    answer
}

fn run_dialog(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock),
    controls: &mut Controls,
    popup: &mut Popup,
    report: &mut ReportWindowParts,
) -> i16 {
    let has_check_boxes = popup.flags & CHECK_BOX_FLAG != 0;
    if has_check_boxes {
        for item in 0..popup.item_count {
            popup_set_check(popup, item, check_mark_bit(item) & game.check_mask);
        }
    }
    let answer = popup_run_default(game, host, controls, popup, report);
    game.dialog_extra_button = popup.extra_button_chosen;
    if has_check_boxes {
        game.check_mask = 0;
        for item in 0..popup.item_count {
            if popup_get_check(popup, item) != 0 {
                game.check_mask |= check_mark_bit(item);
            }
        }
    }
    if popup_help_me(popup) != 0 {
        game.dialog_offered_help = 1;
    }
    answer
}

/// The bit of the check marks that item `item` keeps, as the original's 16-bit shift on a
/// 386 gives it: the count is taken modulo 32, and a bit shifted past the sixteenth is lost.
fn check_mark_bit(item: i16) -> i16 {
    let shift = u32::from(item as u16) % u32::BITS;
    (1u32 << shift) as i16
}

fn ask(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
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
    let mut is_started = start(game, host, controls, report, &mut popup, text, fonts);
    while is_started {
        if cancelling == Cancelling::Refused {
            popup.flags &= !HAS_A_CANCEL_BUTTON;
        }
        let destination = TypedTextDestination::FirstNameSlot;
        answer = run_popup(game, host, controls, &mut popup, report, destination);
        if answer == CANCELLED || !is_first_name_slot_empty(game) {
            break;
        }
        is_started = start(game, host, controls, report, &mut popup, text, fonts);
        framing.restore(game);
    }
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
    answer
}

fn start(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    popup: &mut Popup,
    text: PopupText,
    fonts: PopupFonts,
) -> bool {
    let place = PopupPlace::default();
    popup_start(
        game,
        host,
        controls,
        report,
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

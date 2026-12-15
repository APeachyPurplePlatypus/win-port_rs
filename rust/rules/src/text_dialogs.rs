//! The small functions each module of the original has of its own to show a popup from a
//! text: each gives the popup's item chosen, its flags, or both, as nought, and passes the
//! rest on. The text file they name is not passed on: the popup's text is always looked for
//! among the program's resources.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::popup::Popup;
use crate::popup_asking::run_text_dialog;
use crate::popup_making::PopupPlace;
use crate::popup_running::KING_TRIBE;
use crate::popup_text::{
    text_dialog_plain_1008_db4e, text_dialog_plain_1010_ef3c, text_dialog_plain_1018_b4bd,
    text_dialog_plain_1020_ad27, text_dialog_plain_1028_e509, text_dialog_plain_1030_ef1a,
    text_dialog_plain_1048_e7f3, PopupFonts,
};
use crate::window_classes::ReportWindowParts;

const FIRST_ITEM_CHOSEN: i16 = 0;
const NO_FLAGS: i16 = 0;

/// A routine that runs the popup the text describes once, with the item chosen and the
/// flags given, placed nowhere.
macro_rules! runs_once_as_chosen_and_flagged {
    (pub fn $routine:ident) => {
        #[doc = concat!(
            "The original's `", stringify!($routine), "`: runs the popup the text describes ",
            "once, with the item chosen and the flags given, as [`run_text_dialog`] does. ",
            "Gives its answer."
        )]
        #[allow(clippy::too_many_arguments)]
        pub fn $routine(
            game: &mut Game,
            host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
            controls: &mut Controls,
            report: &mut ReportWindowParts,
            name: &[u8],
            chosen: i16,
            kind: i16,
            fonts: PopupFonts,
        ) -> i16 {
            let place = PopupPlace::default();
            run_text_dialog(
                game, host, controls, report, name, chosen, place, kind, fonts,
            )
        }
    };
}

/// A routine that runs the popup with the flags given, as `$next` does, adding the item
/// chosen where one is written.
macro_rules! runs_once_as_flagged {
    (pub fn $routine:ident => $next:ident $(, $chosen:expr)?) => {
        #[doc = concat!(
            "The original's `", stringify!($routine), "`: runs the popup the text describes ",
            "once, with the flags given, as [`", stringify!($next), "`] does. Gives its answer."
        )]
        pub fn $routine(
            game: &mut Game,
            host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
            controls: &mut Controls,
            report: &mut ReportWindowParts,
            name: &[u8],
            kind: i16,
            fonts: PopupFonts,
        ) -> i16 {
            $next(game, host, controls, report, name, $($chosen,)? kind, fonts)
        }
    };
}

/// A routine that runs the popup as `$next` does, adding the flags where they are written.
macro_rules! runs_once {
    (pub fn $routine:ident => $next:ident $(, $kind:expr)?) => {
        #[doc = concat!(
            "The original's `", stringify!($routine), "`: runs the popup the text describes ",
            "once, as [`", stringify!($next), "`] does. Gives its answer."
        )]
        pub fn $routine(
            game: &mut Game,
            host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
            controls: &mut Controls,
            report: &mut ReportWindowParts,
            name: &[u8],
            fonts: PopupFonts,
        ) -> i16 {
            $next(game, host, controls, report, name, $($kind,)? fonts)
        }
    };
}

/// A routine that starts the popup with the flags given and the first item chosen, as
/// `$next` does.
macro_rules! starts_as_flagged {
    (pub fn $routine:ident => $next:ident) => {
        #[doc = concat!(
            "The original's `", stringify!($routine), "`: starts the popup afresh from the ",
            "text, with the first item chosen and the flags given, as [`",
            stringify!($next), "`] does. Gives what it gives."
        )]
        #[allow(clippy::too_many_arguments)]
        pub fn $routine(
            game: &mut Game,
            host: &mut (impl Drawing + WindowSystem + SystemControls + Resources),
            controls: &mut Controls,
            report: &mut ReportWindowParts,
            popup: &mut Popup,
            name: &[u8],
            kind: i16,
            fonts: PopupFonts,
        ) -> i16 {
            $next(game, host, controls, report, popup, name, FIRST_ITEM_CHOSEN, kind, fonts)
        }
    };
}

/// A routine that starts the popup as `$next` does, adding the flags where they are
/// written.
macro_rules! starts {
    (pub fn $routine:ident => $next:ident $(, $kind:expr)?) => {
        #[doc = concat!(
            "The original's `", stringify!($routine), "`: starts the popup afresh from the ",
            "text, as [`", stringify!($next), "`] does. Gives what it gives."
        )]
        pub fn $routine(
            game: &mut Game,
            host: &mut (impl Drawing + WindowSystem + SystemControls + Resources),
            controls: &mut Controls,
            report: &mut ReportWindowParts,
            popup: &mut Popup,
            name: &[u8],
            fonts: PopupFonts,
        ) -> i16 {
            $next(game, host, controls, report, popup, name, $($kind,)? fonts)
        }
    };
}

runs_once_as_chosen_and_flagged! {
    pub fn text_dialog_1008_ebd0
}
runs_once_as_chosen_and_flagged! {
    pub fn text_dialog_1010_f161
}
runs_once_as_chosen_and_flagged! {
    pub fn text_dialog_1018_b525
}
runs_once_as_chosen_and_flagged! {
    pub fn text_dialog_1020_b169
}
runs_once_as_chosen_and_flagged! {
    pub fn text_dialog_1020_e7b1
}
runs_once_as_chosen_and_flagged! {
    pub fn text_dialog_1028_e598
}
runs_once_as_chosen_and_flagged! {
    pub fn text_dialog_1030_f2a8
}
runs_once_as_chosen_and_flagged! {
    pub fn text_dialog_1038_8c3c
}
runs_once_as_chosen_and_flagged! {
    pub fn text_dialog_1048_ecef
}
runs_once_as_chosen_and_flagged! {
    pub fn text_dialog_1050_8e85
}

runs_once_as_flagged! {
    pub fn text_dialog_1008_e651 => text_dialog_1008_ebd0, FIRST_ITEM_CHOSEN
}
runs_once_as_flagged! {
    pub fn text_dialog_1010_f0c1 => text_dialog_1010_f161, FIRST_ITEM_CHOSEN
}
runs_once_as_flagged! {
    pub fn text_dialog_1018_b4fb => text_dialog_1018_b525, FIRST_ITEM_CHOSEN
}
runs_once_as_flagged! {
    pub fn text_dialog_1020_b05e => text_dialog_1020_b169, FIRST_ITEM_CHOSEN
}
runs_once_as_flagged! {
    pub fn text_dialog_1020_e787 => text_dialog_1020_e7b1, FIRST_ITEM_CHOSEN
}
runs_once_as_flagged! {
    pub fn text_dialog_1028_e56e => text_dialog_1028_e598, FIRST_ITEM_CHOSEN
}
runs_once_as_flagged! {
    pub fn text_dialog_1030_f158 => text_dialog_1030_f2a8, FIRST_ITEM_CHOSEN
}
runs_once_as_flagged! {
    pub fn text_dialog_1038_8b3c => text_dialog_1038_8c3c, FIRST_ITEM_CHOSEN
}
runs_once_as_flagged! {
    pub fn text_dialog_1048_e911 => text_dialog_1048_ecef, FIRST_ITEM_CHOSEN
}
runs_once_as_flagged! {
    pub fn show_text_dialog_1048_e3ae => text_dialog_1048_e911
}
runs_once_as_flagged! {
    pub fn show_text_dialog_a => text_dialog_1028_e56e
}

runs_once! {
    pub fn text_dialog_1008_db8c => text_dialog_1008_e651, NO_FLAGS
}
runs_once! {
    pub fn text_dialog_1010_ed45 => text_dialog_1010_f0c1, NO_FLAGS
}
runs_once! {
    pub fn text_dialog_1018_b496 => text_dialog_1018_b4fb, NO_FLAGS
}
runs_once! {
    pub fn text_dialog_1020_ad65 => text_dialog_1020_b05e, NO_FLAGS
}
runs_once! {
    pub fn text_dialog_1020_e760 => text_dialog_1020_e787, NO_FLAGS
}
runs_once! {
    pub fn text_dialog_1028_e547 => text_dialog_1028_e56e, NO_FLAGS
}
runs_once! {
    pub fn text_dialog_1030_ef58 => text_dialog_1030_f158, NO_FLAGS
}
runs_once! {
    pub fn text_dialog_1038_8940 => text_dialog_1038_8b3c, NO_FLAGS
}
runs_once! {
    pub fn text_dialog_1048_e6ed => text_dialog_1048_e911, NO_FLAGS
}
runs_once! {
    pub fn show_text_dialog_1008_cdf3 => text_dialog_1008_db8c
}
runs_once! {
    pub fn show_text_dialog_1010_e528 => text_dialog_1010_ed45
}
runs_once! {
    pub fn show_text_dialog_1018_b3d1 => text_dialog_1018_b496
}
runs_once! {
    pub fn show_text_dialog_1020_aa02 => text_dialog_1020_ad65
}
runs_once! {
    pub fn show_text_dialog_1020_e73b => text_dialog_1020_e760
}
runs_once! {
    pub fn show_text_dialog_1028_e48e => text_dialog_1028_e547
}
runs_once! {
    pub fn show_text_dialog_1030_ec0a => text_dialog_1030_ef58
}
runs_once! {
    pub fn show_text_dialog_1038_865b => text_dialog_1038_8940
}

starts_as_flagged! {
    pub fn show_plain_dialog_1008_cd53 => text_dialog_plain_1008_db4e
}
starts_as_flagged! {
    pub fn show_plain_dialog_1010_ec06 => text_dialog_plain_1010_ef3c
}
starts_as_flagged! {
    pub fn show_plain_dialog_1018_b41f => text_dialog_plain_1018_b4bd
}
starts_as_flagged! {
    pub fn show_plain_dialog_1020_a8d3 => text_dialog_plain_1020_ad27
}
starts_as_flagged! {
    pub fn show_plain_dialog_1028_e43b => text_dialog_plain_1028_e509
}
starts_as_flagged! {
    pub fn show_plain_dialog_1030_ebb7 => text_dialog_plain_1030_ef1a
}
starts_as_flagged! {
    pub fn show_plain_dialog_1048_dde3 => text_dialog_plain_1048_e7f3
}
starts_as_flagged! {
    pub fn text_plain_step_1010_ed15 => text_dialog_plain_1010_ef3c
}
starts_as_flagged! {
    pub fn text_plain_step_1048_de5f => text_dialog_plain_1048_e7f3
}

starts! {
    pub fn show_plain_step_1010_e484 => text_plain_step_1010_ed15, NO_FLAGS
}
starts! {
    pub fn show_plain_step_1048_e8e4 => text_plain_step_1048_de5f, NO_FLAGS
}
starts! {
    pub fn show_text_dialog_1048_e35c => show_plain_step_1048_e8e4
}

/// The original's `win_draw_text_default`: starts the popup afresh from the text, with the
/// item given chosen and the popup's own flags.
#[allow(clippy::too_many_arguments)]
pub fn win_draw_text_default(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    popup: &mut Popup,
    name: &[u8],
    chosen: i16,
    fonts: PopupFonts,
) {
    let kind = popup.flags;
    text_dialog_plain_1048_e7f3(
        game, host, controls, report, popup, name, chosen, kind, fonts,
    );
}

/// The original's `game_text_dialog`: runs the popup the text describes once, with the item
/// chosen given and no flags. Gives its answer.
pub fn game_text_dialog(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    name: &[u8],
    chosen: i16,
    fonts: PopupFonts,
) -> i16 {
    text_dialog_1050_8e85(game, host, controls, report, name, chosen, NO_FLAGS, fonts)
}

/// The original's `text_dialog_sel_b0`: runs the popup the text describes once, framed for
/// the nation given, with the first item chosen and no flags. Gives its answer.
pub fn text_dialog_sel_b0(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    name: &[u8],
    nation: i16,
    fonts: PopupFonts,
) -> i16 {
    game.popup_nation = nation;
    game_text_dialog(game, host, controls, report, name, FIRST_ITEM_CHOSEN, fonts)
}

/// The original's `text_dialog_dude`: runs the popup the text describes once, framed with
/// the figure given, with the item chosen given and no flags. Gives its answer.
#[allow(clippy::too_many_arguments)]
pub fn text_dialog_dude(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    name: &[u8],
    chosen: i16,
    figure: i16,
    fonts: PopupFonts,
) -> i16 {
    game.popup_figure = figure;
    game_text_dialog(game, host, controls, report, name, chosen, fonts)
}

/// The original's `text_dialog_nation`: runs the popup the text describes once, framed for
/// the nation given, with the item chosen given and no flags. Gives its answer.
#[allow(clippy::too_many_arguments)]
pub fn text_dialog_nation(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    name: &[u8],
    chosen: i16,
    nation: i16,
    fonts: PopupFonts,
) -> i16 {
    game.popup_nation = nation;
    game_text_dialog(game, host, controls, report, name, chosen, fonts)
}

/// The original's `text_dialog_tribe`: runs the popup the text describes once, framed for
/// the tribe given, with the item chosen given and no flags. Gives its answer.
#[allow(clippy::too_many_arguments)]
pub fn text_dialog_tribe(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    name: &[u8],
    chosen: i16,
    tribe: i16,
    fonts: PopupFonts,
) -> i16 {
    game.popup_tribe = tribe;
    game_text_dialog(game, host, controls, report, name, chosen, fonts)
}

/// The original's `popm`: runs the popup the text describes once, framed with the figure
/// given, with the first item chosen and no flags. Gives its answer.
pub fn popm(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    name: &[u8],
    figure: i16,
    fonts: PopupFonts,
) -> i16 {
    let chosen = FIRST_ITEM_CHOSEN;
    text_dialog_dude(game, host, controls, report, name, chosen, figure, fonts)
}

/// The original's `popi`: runs the popup the text describes once, framed for the tribe
/// given, with the first item chosen and no flags. Gives its answer.
pub fn popi(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    name: &[u8],
    tribe: i16,
    fonts: PopupFonts,
) -> i16 {
    let chosen = FIRST_ITEM_CHOSEN;
    text_dialog_tribe(game, host, controls, report, name, chosen, tribe, fonts)
}

/// The original's `popk`: runs the popup the text describes once as a message from the
/// crown, with the first item chosen and no flags. Gives its answer.
pub fn popk(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    name: &[u8],
    fonts: PopupFonts,
) -> i16 {
    popi(game, host, controls, report, name, KING_TRIBE, fonts)
}

/// The original's `ask_text_resource`: runs the popup the text describes once, as
/// [`text_dialog_1048_e6ed`] does. Gives its answer.
pub fn ask_text_resource(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    name: &[u8],
    fonts: PopupFonts,
) -> i16 {
    text_dialog_1048_e6ed(game, host, controls, report, name, fonts)
}

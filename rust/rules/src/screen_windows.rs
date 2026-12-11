//! The windows of the colony screen and of Europe's screen: what each shows, the messages
//! written on them, and what closing them leaves behind.

use crate::child_window::{col_child_add_to_message, text_number_of_word, OwnMessage};
use crate::control::Control;
use crate::current::{set_colony, set_europe};
use crate::desktop_backdrop::GAME_PALETTE_AT;
use crate::drawing::Port;
use crate::fixed_answers::colony_win_do_exit;
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::screen_area::Rect;
use crate::window_ref::{event_win_end_modal, EventWindow, Screen, WindowRef};
use crate::window_system::{
    copy_rect_to_screen, mshide_window_of_1010_eb6e, msset_focus_of_1010_eb8f,
    msset_focus_of_1048_e0cd,
};
use crate::window_system::{mshide_control_1010_e54d, msshow_control_1010_e574};

/// The band of the Europe screen that holds its big picture, as the screen's picture
/// keeps it and as the window shows it.
const BIG_PICTURE_WIDTH: i16 = 640;
const BIG_PICTURE_HEIGHT: i16 = 250;
const BIG_PICTURE_TOP_IN_PICTURE: i16 = -2;
const BIG_PICTURE_TOP_IN_WINDOW: i16 = 8;

/// What a screen answers when it is asked to close.
const ANSWER_TO_CLOSING: i16 = 0;

/// What a screen shows while it is closed.
const NOTHING_SHOWN: i16 = -1;

/// The Europe screen's own part of its window object.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EuropeWindow {
    /// The power whose Europe the screen shows.
    pub nation: i16,
}

/// The colony screen's own part of its window object.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ColonyWindow {
    /// The colony the screen shows.
    pub colony: i16,
    /// Non-zero while the screen's panel shows the colony's people.
    pub panel: i16,
}

/// The picture of Europe the Europe screen is drawn from, and which of the game's colours
/// it sets.
const EUROPE_PICTURE: i16 = 0xfb;
const EUROPE_FIRST_COLOR: i16 = 0x28;
const EUROPE_COLOR_COUNT: i16 = 0x60;

/// The original's `EuropeWin_LoadEurope`: loads the picture of Europe, setting its colours
/// of the game's palette, into the port the Europe screen keeps it in.
pub fn europe_win_load_europe(host: &mut impl Drawing, europe_picture: &mut Port) {
    host.load_picture(
        europe_picture,
        EUROPE_PICTURE,
        EUROPE_FIRST_COLOR,
        EUROPE_COLOR_COUNT,
        GAME_PALETTE_AT,
    );
}

/// The original's `EuropeWin_Done`: the Europe screen shows no power's Europe any more,
/// and the main window has the keyboard again.
pub fn europe_win_done(
    game: &mut Game,
    system: &mut impl WindowSystem,
    europe_window: &mut EuropeWindow,
) {
    europe_window.nation = NOTHING_SHOWN;
    game.is_europe_screen_open = false;
    msset_focus_of_1048_e0cd(system, &game.main_window);
}

/// The original's `ColonyWin_Done`: hides the colony screen, which shows no colony any
/// more, and gives the main window the keyboard again.
pub fn colony_win_done(
    game: &Game,
    system: &mut impl WindowSystem,
    colony_window: &mut ColonyWindow,
    colony_screen: &Screen,
) {
    mshide_window_of_1010_eb6e(system, colony_screen);
    colony_window.colony = NOTHING_SHOWN;
    msset_focus_of_1010_eb8f(system, &game.main_window);
}

/// The original's `ColonyWin_ColonyMessage`: makes the colony the screen shows current,
/// and adds one of the colony screen's words to the screen's message, with a space after
/// it.
pub fn colony_win_colony_message(
    game: &mut Game,
    colony_window: &ColonyWindow,
    message: &mut OwnMessage,
    word: i16,
) {
    set_colony(game, colony_window.colony);
    let text_number =
        text_number_of_word(&game.colony_message_words, word, "ColonyWin_ColonyMessage");
    col_child_add_to_message(message, &game.text_pool, text_number);
}

/// The original's `EuropeWin_EuropeMessage`: makes the power whose Europe the screen shows
/// current, and adds one of the colony screen's words to the screen's message, with a
/// space after it.
pub fn europe_win_europe_message(
    game: &mut Game,
    europe_window: &EuropeWindow,
    message: &mut OwnMessage,
    word: i16,
) {
    set_europe(game, europe_window.nation);
    let text_number =
        text_number_of_word(&game.colony_message_words, word, "EuropeWin_EuropeMessage");
    col_child_add_to_message(message, &game.text_pool, text_number);
}

/// What a screen draws with: the port of its window, the port it keeps its picture in,
/// and where in the window the picture is shown.
#[derive(Clone, Copy, Debug)]
pub struct ScreenPicture<'a> {
    pub window_port: &'a Port,
    pub picture: &'a Port,
    pub shown_at: &'a Rect,
}

fn show_part_of_picture(
    drawing: &mut impl Drawing,
    screen: &ScreenPicture,
    x: i16,
    y: i16,
    width: i16,
    height: i16,
) {
    let part = Rect {
        left: x,
        top: y,
        right: x.wrapping_add(width),
        bottom: y.wrapping_add(height),
    };
    let in_window = Rect {
        left: part.left.wrapping_add(screen.shown_at.left),
        top: part.top.wrapping_add(screen.shown_at.top),
        right: part.right.wrapping_add(screen.shown_at.left),
        bottom: part.bottom.wrapping_add(screen.shown_at.top),
    };
    drawing.copy_to_port(screen.picture, screen.window_port, &part, &in_window);
}

/// The original's `EuropeWin_UpdateEurope`: copies a part of the Europe screen's picture
/// onto its window, where the picture is shown.
pub fn europe_win_update_europe(
    drawing: &mut impl Drawing,
    europe_screen: &ScreenPicture,
    x: i16,
    y: i16,
    width: i16,
    height: i16,
) {
    show_part_of_picture(drawing, europe_screen, x, y, width, height);
}

/// The original's `ColonyWin_UpdateColony`: copies a part of the colony screen's picture
/// onto its window, where the picture is shown.
pub fn colony_win_update_colony(
    drawing: &mut impl Drawing,
    colony_screen: &ScreenPicture,
    x: i16,
    y: i16,
    width: i16,
    height: i16,
) {
    show_part_of_picture(drawing, colony_screen, x, y, width, height);
}

/// The original's `ColonyWin_TimerProc`: each tick of the colony screen's timer hides the
/// button that blinks, or shows it again.
pub fn colony_win_timer_proc(
    game: &mut Game,
    system: &mut impl WindowSystem,
    blinking_button: &Control,
) {
    game.colony_control_visible = i16::from(game.colony_control_visible == 0);
    if game.colony_control_visible == 0 {
        mshide_control_1010_e54d(system, blinking_button);
    } else {
        msshow_control_1010_e574(system, blinking_button);
    }
}

/// The original's `EuropeWin_OnOKClick`: a click on the Europe screen's OK button shows
/// the menu bar and ends the screen's modal loop. The original finds the screen as the
/// window whose event is being handled, and does nothing while there is none.
pub fn europe_win_on_okclick(
    game: &mut Game,
    system: &mut impl WindowSystem,
    europe_screen: &mut EventWindow,
    _number: i16,
) {
    if game.event_window == WindowRef::NONE {
        return;
    }
    system.show_menu_bar();
    event_win_end_modal(game, europe_screen);
}

/// The original's `ColonyWin_OnOKClick`: a click on the colony screen's exit button shows
/// the menu bar and, when the colony may be left, ends the screen's modal loop. The
/// original finds the screen as the window whose event is being handled, and does nothing
/// while there is none.
pub fn colony_win_on_okclick(
    game: &mut Game,
    system: &mut impl WindowSystem,
    colony_screen: &mut EventWindow,
    _number: i16,
) {
    if game.event_window == WindowRef::NONE {
        return;
    }
    system.show_menu_bar();
    if colony_win_do_exit() != 0 {
        event_win_end_modal(game, colony_screen);
    }
}

/// The original's `EuropeWin_EuropeClearBig`: makes the power whose Europe the screen
/// shows current, and puts the band of the big picture back on the window from the
/// screen's picture.
pub fn europe_win_europe_clear_big(
    game: &mut Game,
    drawing: &mut impl Drawing,
    europe_window: &EuropeWindow,
    europe_screen: &ScreenPicture,
) {
    set_europe(game, europe_window.nation);
    europe_win_update_europe(
        drawing,
        europe_screen,
        0,
        BIG_PICTURE_TOP_IN_PICTURE,
        BIG_PICTURE_WIDTH,
        BIG_PICTURE_HEIGHT,
    );
}

/// The original's `EuropeWin_EuropeShowBig`: makes the power whose Europe the screen
/// shows current, and copies the band of the big picture from the window's port onto the
/// window, where the picture is shown.
pub fn europe_win_europe_show_big(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    europe_window: &EuropeWindow,
    window_port: &Port,
    screen: &Screen,
    shown_at: &Rect,
) {
    set_europe(game, europe_window.nation);
    let band = Rect {
        left: shown_at.left,
        top: BIG_PICTURE_TOP_IN_WINDOW.wrapping_add(shown_at.top),
        right: BIG_PICTURE_WIDTH.wrapping_add(shown_at.left),
        bottom: BIG_PICTURE_TOP_IN_WINDOW
            .wrapping_add(BIG_PICTURE_HEIGHT)
            .wrapping_add(shown_at.top),
    };
    copy_rect_to_screen(host, window_port, screen, Some(&band));
}

/// The original's `EuropeWin_Close`: shows the menu bar and closes the Europe screen. The
/// original finds the screen as the window whose event is being handled, and closes
/// nothing while there is none.
pub fn europe_win_close(
    game: &mut Game,
    system: &mut impl WindowSystem,
    europe_window: &mut EuropeWindow,
) -> i16 {
    system.show_menu_bar();
    if game.event_window != WindowRef::NONE {
        europe_win_done(game, system, europe_window);
    }
    ANSWER_TO_CLOSING
}

/// The original's `ColonyWin_Close`: closes the colony screen. The original finds the
/// screen as the window whose event is being handled, and closes nothing while there is
/// none.
pub fn colony_win_close(
    game: &Game,
    system: &mut impl WindowSystem,
    colony_window: &mut ColonyWindow,
    colony_screen: &Screen,
) -> i16 {
    if game.event_window != WindowRef::NONE {
        colony_win_done(game, system, colony_window, colony_screen);
    }
    ANSWER_TO_CLOSING
}

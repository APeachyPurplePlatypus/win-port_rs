//! The keys the Europe screen acts on.

use crate::control_chain::Controls;
use crate::europe_screen_redraw::europe_change_mode;
use crate::europe_ships::EuropeView;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::nation::{Nation, GOLD_OFFSET, TAX_OFFSET};
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_byte_mut, write_table_i32};
use crate::screen_titles::europe_win_draw_title;
use crate::screen_windows::{europe_win_on_okclick, ScreenPicture};
use crate::treasury::check_gold;
use crate::window_caption::TitledWindow;
use crate::window_classes::ReportWindowParts;
use crate::window_ref::{EventWindow, Screen, EUROPE_WINDOW_DIALOG};

/// The key that leaves the Europe screen, as its OK button does.
const LEAVE_KEY: i16 = 0xd2;
/// The key that gives the current power gold while the cheat menu is shown.
const CHEAT_GOLD_KEY: i16 = 0x134;
const CHEAT_GOLD: i32 = 1000;
/// The keys that lower and raise the current power's tax while the cheat menu is shown.
const TAX_DOWN_KEY: u8 = b'[';
const TAX_UP_KEY: u8 = b']';
/// The number the OK button's routine is given, which it does not read.
const OK_CLICK_NUMBER: i16 = 0;

/// What the Europe screen is drawn on and with, and the part of it that takes events.
pub struct EuropeScreenParts<'a> {
    pub view: &'a EuropeView<'a>,
    pub picture: &'a ScreenPicture<'a>,
    pub screen: &'a Screen,
    pub title: TitledWindow<'a>,
    pub events: &'a mut EventWindow,
}

/// The original's `EuropeWin_EuropeKeyParse`: while the Europe screen's modal loop runs,
/// leaves the screen on its leaving key, and on the cheat key, while the cheat menu is
/// shown, gives the current power gold and draws the screen again.
pub fn europe_win_europe_key_parse(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    parts: EuropeScreenParts,
    fonts: PopupFonts,
    key: i16,
) {
    if !game.is_europe_modal {
        return;
    }
    match key {
        LEAVE_KEY => europe_win_on_okclick(game, host, parts.events, OK_CLICK_NUMBER),
        CHEAT_GOLD_KEY if game.header.is_cheat_menu_shown() => {
            give_cheat_gold(game);
            draw_the_screen_again(game, host, controls, report, parts, fonts);
        }
        _ => {}
    }
}

/// The original's `LabelKeyProc`: a key pressed while the label over a market's goods is
/// shown is handled as the Europe screen's own, that screen being made the window whose
/// event is handled.
pub fn label_key_proc(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    parts: EuropeScreenParts,
    fonts: PopupFonts,
    key: i16,
) {
    game.event_window = EUROPE_WINDOW_DIALOG;
    europe_win_europe_key_parse(game, host, controls, report, parts, fonts, key);
}

/// The original's `EuropeWin_MotherFuckinAsciiParse`: while the Europe screen's modal loop
/// runs and the cheat menu is shown, its cheat keys lower or raise the current power's tax by
/// one, with nothing to keep it within any limit, and draw the screen again.
pub fn europe_win_mother_fuckin_ascii_parse(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    parts: EuropeScreenParts,
    fonts: PopupFonts,
    key: u8,
) {
    const ROUTINE: &str = "EuropeWin_MotherFuckinAsciiParse";

    if !game.is_europe_modal || !game.header.is_cheat_menu_shown() {
        return;
    }
    let tax_change: i8 = match key {
        TAX_DOWN_KEY => -1,
        TAX_UP_KEY => 1,
        _ => return,
    };
    let position = field_position::<Nation>(game.current.nation, TAX_OFFSET);
    let tax = table_byte_mut(&mut game.nations, position, ROUTINE);
    *tax = (*tax as i8).wrapping_add(tax_change) as u8;
    draw_the_screen_again(game, host, controls, report, parts, fonts);
}

/// Draws the Europe screen again, and then its title once more.
fn draw_the_screen_again(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    parts: EuropeScreenParts,
    fonts: PopupFonts,
) {
    let EuropeScreenParts {
        view,
        picture,
        screen,
        mut title,
        ..
    } = parts;
    europe_change_mode(
        game,
        host,
        controls,
        report,
        title.reborrow(),
        view,
        picture,
        screen,
        fonts,
    );
    europe_win_draw_title(game, host, title, view.window);
}

/// Adds the cheat's gold to the current power's, with nothing to keep it within the most a
/// power can hold.
fn give_cheat_gold(game: &mut Game) {
    const ROUTINE: &str = "EuropeWin_EuropeKeyParse";
    let nation = game.current.nation;
    let gold = check_gold(&game.nations, nation).wrapping_add(CHEAT_GOLD);
    let position = field_position::<Nation>(nation, GOLD_OFFSET);
    write_table_i32(&mut game.nations, position, gold, ROUTINE);
}

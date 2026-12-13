//! Drawing the whole Europe screen again.

use crate::control_chain::Controls;
use crate::dock_units::europe_win_draw_units;
use crate::drawn_goods::europe_win_draw_market;
use crate::europe_port_ships::europe_win_draw_europe_ships;
use crate::europe_ships::EuropeView;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::popup_text::PopupFonts;
use crate::screen_titles::europe_win_draw_title;
use crate::screen_windows::ScreenPicture;
use crate::window_caption::TitledWindow;
use crate::window_classes::ReportWindowParts;
use crate::window_ref::Screen;

/// The original's `europe_change_mode`: draws the game's Europe screen again: its title,
/// then the ships in port, the market and the units on the docks, each of the last three
/// copied to the screen as it is drawn.
#[allow(clippy::too_many_arguments)]
pub fn europe_change_mode(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &ReportWindowParts,
    title: TitledWindow,
    view: &EuropeView,
    europe_screen: &ScreenPicture,
    screen: &Screen,
    fonts: PopupFonts,
) {
    const SHOWN_AT_ONCE: bool = true;
    europe_win_draw_title(game, host, title, view.window);
    europe_win_draw_europe_ships(
        game,
        host,
        controls,
        report,
        view,
        europe_screen,
        screen,
        SHOWN_AT_ONCE,
        fonts,
    );
    europe_win_draw_market(
        game,
        host,
        europe_screen,
        screen,
        view.window,
        SHOWN_AT_ONCE,
    );
    europe_win_draw_units(
        game,
        host,
        controls,
        report,
        view,
        europe_screen,
        screen,
        SHOWN_AT_ONCE,
        fonts,
    );
}

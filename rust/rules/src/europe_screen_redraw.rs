//! Drawing the whole Europe screen again.

use crate::control_chain::Controls;
use crate::current::set_europe;
use crate::dock_units::europe_win_draw_units;
use crate::drawn_goods::europe_win_draw_market;
use crate::europe_port_ships::europe_win_draw_europe_ships;
use crate::europe_ships::EuropeView;
use crate::europe_voyages::europe_win_draw_transit;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::popup_text::PopupFonts;
use crate::screen_titles::europe_win_draw_title;
use crate::screen_windows::{europe_win_update_europe, ScreenPicture};
use crate::stack_counts::compute_europe_parameters;
use crate::window_caption::TitledWindow;
use crate::window_classes::ReportWindowParts;
use crate::window_ref::Screen;
use crate::window_system::copy_all_to_screen_1048_dd24;

/// The size of the picture of Europe, the whole of the Europe screen.
const EUROPE_PICTURE_WIDTH: i16 = 640;
const EUROPE_PICTURE_HEIGHT: i16 = 480;

/// The original's `europe_change_mode`: draws the game's Europe screen again: its title,
/// then the ships in port, the market and the units on the docks, each of the last three
/// copied to the screen as it is drawn.
#[allow(clippy::too_many_arguments)]
pub fn europe_change_mode(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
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

/// The original's `EuropeWin_DrawEurope`: draws the whole Europe screen again from its
/// picture, with the screen's power made current and its ships and docks recounted, then
/// copies all of it to the screen at once.
#[allow(clippy::too_many_arguments)]
pub fn europe_win_draw_europe(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    title: TitledWindow,
    view: &EuropeView,
    europe_screen: &ScreenPicture,
    screen: &Screen,
    fonts: PopupFonts,
) {
    const SHOWN_AT_ONCE: bool = false;
    europe_win_update_europe(
        host,
        europe_screen,
        0,
        0,
        EUROPE_PICTURE_WIDTH,
        EUROPE_PICTURE_HEIGHT,
    );
    set_europe(game, view.window.nation);
    compute_europe_parameters(game, host, controls, report, fonts);
    europe_win_draw_market(
        game,
        host,
        europe_screen,
        screen,
        view.window,
        SHOWN_AT_ONCE,
    );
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
    europe_win_draw_transit(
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
    copy_all_to_screen_1048_dd24(host, view.port, screen);
}

/// The original's `draw_europe_screen`: `EuropeWin_DrawEurope` on the game's Europe screen.
#[allow(clippy::too_many_arguments)]
pub fn draw_europe_screen(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    title: TitledWindow,
    view: &EuropeView,
    europe_screen: &ScreenPicture,
    screen: &Screen,
    fonts: PopupFonts,
) {
    europe_win_draw_europe(
        game,
        host,
        controls,
        report,
        title,
        view,
        europe_screen,
        screen,
        fonts,
    );
}

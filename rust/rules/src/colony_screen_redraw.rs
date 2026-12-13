//! Drawing the whole colony screen again.

use crate::colonists_panel::colony_win_draw_colonists;
use crate::colony_building_site::colony_win_draw_buildings;
use crate::colony_docks::colony_win_draw_colony_ships;
use crate::colony_misc_panel::colony_win_draw_miscellaneous;
use crate::colony_refreshing::compute_colony_dynamic;
use crate::control::Control;
use crate::control_chain::Controls;
use crate::drawing::Port;
use crate::drawn_goods::colony_win_draw_market;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::placeholders::colony_win_draw_buttons;
use crate::popup_text::PopupFonts;
use crate::screen_titles::colony_win_draw_title;
use crate::screen_windows::{ColonyWindow, ScreenPicture};
use crate::window_caption::TitledWindow;
use crate::window_classes::ReportWindowParts;
use crate::window_ref::Screen;
use crate::work_squares::colony_win_draw_colony_map;

/// What the colony screen's panels are drawn on: the screen's picture, the terrain its map
/// is drawn from, the screen, the screen's own part of its window object, and its buttons
/// that buy and change what the colony builds.
#[derive(Clone, Copy, Debug)]
pub struct ColonyScreenParts<'a> {
    pub picture: &'a ScreenPicture<'a>,
    pub terrain: &'a Port,
    pub screen: &'a Screen,
    pub window: &'a ColonyWindow,
    pub building_buttons: [&'a Control; 2],
}

/// The original's `colony_change_mode`: works out again what the colony makes, then draws
/// every panel of the colony screen again, each copied to the screen as it is drawn, and
/// the title last.
pub fn colony_change_mode(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &ReportWindowParts,
    parts: ColonyScreenParts,
    title: TitledWindow,
    fonts: PopupFonts,
) {
    const SHOWN_AT_ONCE: bool = true;
    const DRAW_BUTTONS_FIRST: i16 = 1;
    const DRAW_BUTTONS_SECOND: i16 = 0;

    let ColonyScreenParts {
        picture,
        terrain,
        screen,
        window,
        building_buttons,
    } = parts;
    compute_colony_dynamic(game, host, controls, report, fonts);
    colony_win_draw_colonists(game, host, picture, screen, window, SHOWN_AT_ONCE);
    colony_win_draw_buildings(
        game,
        host,
        controls,
        report,
        picture,
        screen,
        window,
        SHOWN_AT_ONCE,
        fonts,
    );
    colony_win_draw_colony_map(
        game,
        host,
        controls,
        report,
        picture.window_port,
        picture.shown_at,
        terrain,
        screen,
        window,
        SHOWN_AT_ONCE,
        fonts,
    );
    colony_win_draw_buttons(DRAW_BUTTONS_FIRST, DRAW_BUTTONS_SECOND);
    colony_win_draw_miscellaneous(
        game,
        host,
        controls,
        report,
        picture,
        screen,
        window,
        building_buttons,
        SHOWN_AT_ONCE,
        fonts,
    );
    colony_win_draw_colony_ships(
        game,
        host,
        controls,
        report,
        picture,
        screen,
        window,
        SHOWN_AT_ONCE,
        fonts,
    );
    colony_win_draw_market(game, host, picture, screen, window, SHOWN_AT_ONCE);
    colony_win_draw_title(game, host, title, window);
}

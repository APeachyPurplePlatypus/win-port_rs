//! The colony screen's lower-right panel, which shows in turn what the colony makes, the
//! units on its square, or what it is building.

use crate::colony_square_units::colony_win_draw_colony_units;
use crate::control::Control;
use crate::control_chain::Controls;
use crate::current::set_colony;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::make_list::colony_win_draw_make_list;
use crate::popup_text::PopupFonts;
use crate::production_panel::colony_win_draw_production;
use crate::screen_area::Rect;
use crate::screen_windows::{colony_win_update_colony, ColonyWindow, ScreenPicture};
use crate::window_classes::ReportWindowParts;
use crate::window_ref::Screen;
use crate::window_system::{copy_rect_to_screen_1010_e6a4, mshide_control_1010_e54d};

/// Where the panel is on the colony screen, from its corner, and how big it is.
const PANEL_LEFT: i16 = 0x19e;
const PANEL_TOP: i16 = 0x110;
const PANEL_WIDTH: i16 = 0xba;
const PANEL_HEIGHT: i16 = 0x73;

/// What the panel shows, as the game's colony mode numbers it.
const SHOWS_WHAT_IS_MADE: u8 = 0;
const SHOWS_UNITS_ON_THE_SQUARE: u8 = 1;
const SHOWS_WHAT_IS_BUILT: u8 = 2;

/// The original's `ColonyWin_DrawMiscellaneous`: draws the colony screen's lower-right
/// panel as the colony mode has it, kept inside the panel: what the colony makes or the
/// units on its square, with the buttons to buy and to change what is built hidden, or
/// what the colony is building. A mode of none of these leaves the panel's picture bare.
/// With `is_shown_at_once`, the panel is copied to the screen.
#[allow(clippy::too_many_arguments)]
pub fn colony_win_draw_miscellaneous(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &ReportWindowParts,
    colony_screen: &ScreenPicture,
    screen: &Screen,
    window: &ColonyWindow,
    building_buttons: [&Control; 2],
    is_shown_at_once: bool,
    fonts: PopupFonts,
) {
    let port = colony_screen.window_port;
    let frame = colony_screen.shown_at;
    set_colony(game, window.colony);
    colony_win_update_colony(
        host,
        colony_screen,
        PANEL_LEFT,
        PANEL_TOP,
        PANEL_WIDTH,
        PANEL_HEIGHT,
    );
    let panel = Rect {
        left: frame.left.wrapping_add(PANEL_LEFT),
        top: frame.top.wrapping_add(PANEL_TOP),
        right: frame.left.wrapping_add(PANEL_LEFT + PANEL_WIDTH),
        bottom: frame.top.wrapping_add(PANEL_TOP + PANEL_HEIGHT),
    };
    host.set_clip(port, &panel);
    match game.colony_mode {
        SHOWS_WHAT_IS_MADE => {
            colony_win_draw_make_list(game, host, port, frame, window);
            hide_building_buttons(host, building_buttons);
        }
        SHOWS_UNITS_ON_THE_SQUARE => {
            colony_win_draw_colony_units(
                game,
                host,
                controls,
                report,
                colony_screen,
                window,
                fonts,
            );
            hide_building_buttons(host, building_buttons);
        }
        SHOWS_WHAT_IS_BUILT => colony_win_draw_production(game, host, port, frame, window),
        _ => {}
    }
    host.reset_clip(port);
    if is_shown_at_once {
        copy_rect_to_screen_1010_e6a4(host, port, screen, Some(&panel));
    }
}

fn hide_building_buttons(system: &mut impl WindowSystem, building_buttons: [&Control; 2]) {
    for button in building_buttons {
        mshide_control_1010_e54d(system, button);
    }
}

//! Drawing the whole colony screen again.

use crate::colonists_panel::colony_win_draw_colonists;
use crate::colony_base::compute_colony_parameters;
use crate::colony_base_map::colony_win_generate_colony_base_map;
use crate::colony_building_site::colony_win_draw_buildings;
use crate::colony_docks::colony_win_draw_colony_ships;
use crate::colony_misc_panel::colony_win_draw_miscellaneous;
use crate::colony_people::sort_colonists_by_profession;
use crate::colony_refreshing::compute_colony_dynamic;
use crate::control::Control;
use crate::control_chain::Controls;
use crate::current::set_colony;
use crate::drawing::Port;
use crate::drawn_goods::colony_win_draw_market;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::placeholders::colony_win_draw_buttons;
use crate::popup_text::PopupFonts;
use crate::screen_titles::colony_win_draw_title;
use crate::screen_windows::{colony_win_update_colony, ColonyWindow, ScreenPicture};
use crate::text_dialogs::show_text_dialog_1010_e528;
use crate::window_caption::TitledWindow;
use crate::window_classes::ReportWindowParts;
use crate::window_ref::Screen;
use crate::window_system::{
    copy_all_to_screen_1010_e3e6, win_disable_1010_e459, win_enable_1010_e4d4,
};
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

/// The colony screen's picture, which covers the whole of its window.
const COLONY_SCREEN_WIDTH: i16 = 0x280;
const COLONY_SCREEN_HEIGHT: i16 = 0x1b8;

/// The original's `ColonyWin_DrawColony`: works out the window's colony afresh, draws the
/// land around it into `terrain`, then draws the whole colony screen, its picture, its title
/// and every panel, into the window and copies it to the screen at the end.
#[allow(clippy::too_many_arguments)]
pub fn colony_win_draw_colony(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    picture: &ScreenPicture,
    terrain: &mut Port,
    window: &ColonyWindow,
    building_buttons: [&Control; 2],
    title: TitledWindow,
    fonts: PopupFonts,
) {
    const SHOWN_WITH_THE_REST: bool = false;
    const DRAW_BUTTONS_FIRST: i16 = 0;
    const DRAW_BUTTONS_SECOND: i16 = 0;

    let screen = title.screen;
    set_colony(game, window.colony);
    compute_colony_parameters(game, host, clock, controls, report, fonts);
    sort_colonists_by_profession(game);
    colony_win_generate_colony_base_map(game, host, controls, report, window, terrain, fonts);
    colony_win_update_colony(
        host,
        picture,
        0,
        0,
        COLONY_SCREEN_WIDTH,
        COLONY_SCREEN_HEIGHT,
    );
    colony_win_draw_title(game, host, title, window);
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
        SHOWN_WITH_THE_REST,
        fonts,
    );
    colony_win_draw_colonists(game, host, picture, screen, window, SHOWN_WITH_THE_REST);
    colony_win_draw_market(game, host, picture, screen, window, SHOWN_WITH_THE_REST);
    colony_win_draw_buttons(DRAW_BUTTONS_FIRST, DRAW_BUTTONS_SECOND);
    colony_win_draw_colony_ships(
        game,
        host,
        controls,
        report,
        picture,
        screen,
        window,
        SHOWN_WITH_THE_REST,
        fonts,
    );
    colony_win_draw_miscellaneous(
        game,
        host,
        controls,
        report,
        picture,
        screen,
        window,
        building_buttons,
        SHOWN_WITH_THE_REST,
        fonts,
    );
    colony_win_draw_buildings(
        game,
        host,
        controls,
        report,
        picture,
        screen,
        window,
        SHOWN_WITH_THE_REST,
        fonts,
    );
    copy_all_to_screen_1010_e3e6(host, picture.window_port, screen);
}

/// The original's `colony_change_mode`: works out again what the colony makes, then draws
/// every panel of the colony screen again, each copied to the screen as it is drawn, and
/// the title last.
pub fn colony_change_mode(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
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

/// The game's mark that a game is the tutorial.
const TUTORIAL_GAME: i16 = 0x0080;
/// The tutorial's mark that the lesson on food has been given.
const FOOD_LESSON_GIVEN: i16 = 0x0010;
const FOOD_LESSON: &[u8] = b"TUTORIAL16";
const FOOD: usize = 0;

/// The original's `colony_change_selected`: after the colony's people were changed, draws
/// the colony screen again as `colony_change_mode` does, with the colonists' panel marked to
/// be shown. In the tutorial, the first time the colony eats more food than it grows, it
/// then gives the lesson on food, the colony screen taking no input meanwhile.
/// `colony_screen` is the window object `parts` draws on.
#[allow(clippy::too_many_arguments)]
pub fn colony_change_selected(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    parts: ColonyScreenParts,
    title: TitledWindow,
    colony_screen: &mut Screen,
    fonts: PopupFonts,
) {
    const PANEL_SHOWN: i16 = 1;
    game.panel_toggle = PANEL_SHOWN;
    colony_change_mode(game, host, controls, report, parts, title, fonts);
    if !is_the_food_lesson_due(game) {
        return;
    }
    win_disable_1010_e459(host, colony_screen);
    show_text_dialog_1010_e528(game, host, controls, report, FOOD_LESSON, fonts);
    win_enable_1010_e4d4(host, colony_screen);
    let flags = game.header.tutorial_flags();
    game.header.set_tutorial_flags(flags | FOOD_LESSON_GIVEN);
}

fn is_the_food_lesson_due(game: &Game) -> bool {
    let header = &game.header;
    let is_food_short = game.cash_flow.deficit[FOOD] != 0 || game.cash_flow.shortfall[FOOD] != 0;
    header.game_flags() & TUTORIAL_GAME != 0
        && header.tutorial_flags() & FOOD_LESSON_GIVEN == 0
        && is_food_short
}

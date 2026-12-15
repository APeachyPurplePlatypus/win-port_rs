//! Moving on from a unit whose turn has ended to the next that wants orders, or winding up
//! the turn when none is left.

use crate::control_chain::Controls;
use crate::exploration::explore_square;
use crate::game::Game;
use crate::game_window::game_win_redraw;
use crate::host::{
    CdPlayer, Drawing, Handlers, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::main_screen_layout::MainScreenWindow;
use crate::map::on_map;
use crate::map_redraw::{draw_map_region, game_brains_set_view_mode, possibly_center};
use crate::map_view::set_cursor_pos;
use crate::menu_items::freeze_menus;
use crate::mini_map_highlight::MiniMapPicture;
use crate::orders_menu::main_win_check_menu_items;
use crate::popup_text::PopupFonts;
use crate::tutorial_hints::check_tut;
use crate::unit::{Orders, Unit};
use crate::unit_activation::unit_activate;
use crate::unit_facts::{get_next_active_unit, unit_special_active};
use crate::unit_table::unit_before_the_table;
use crate::window_classes::ReportWindowParts;
use crate::window_object::Menu;

const ROUTINE: &str = "GameBrains_EndUnitTurn";
const NO_UNIT: i16 = -1;
const GIVING_ORDERS: i16 = 0;
const TUTORIAL_FLAG: i16 = 0x0080;
/// The game's option to have the end of each turn confirmed.
const END_OF_TURN_CONFIRMED_FLAG: i16 = 0x0800;
const CURSOR_LEFT_IN_PLACE: bool = false;
/// Orders that keep a unit busy, so that it needs no attention when it comes up.
const BUSY_ORDERS: [Orders; 4] = [
    Orders::FORTIFY,
    Orders::FORTIFIED,
    Orders::PLOW,
    Orders::BUILD_ROAD,
];

/// The windows the end of a unit's turn brings up to date: the small map, the main window's
/// menu and the panel that tells about the selected unit.
pub struct TurnEndWindows<'a> {
    pub mini_map: &'a MiniMapPicture<'a>,
    pub menu: &'a Menu,
    pub panel: &'a MainScreenWindow<'a>,
}

/// The original's `GameBrains_EndUnitTurn`: the selected unit has its square explored and
/// drawn; then, when it can no longer be moved or `is_forced`, the next unit that wants
/// orders is selected. With a unit selected the map turns to it, unless it is busy with its
/// orders, and the menu and the panel are brought up to date; with none the turn is wound
/// up. Gives whether the unit moved on to is busy with its orders.
#[allow(clippy::too_many_arguments)]
pub fn game_brains_end_unit_turn(
    game: &mut Game,
    host: &mut (impl Drawing
              + Handlers
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    windows: &TurnEndWindows,
    is_forced: bool,
    fonts: PopupFonts,
) -> bool {
    let mut is_busy = false;
    let mut is_view_turned = game.header.view_mode() != GIVING_ORDERS;
    let unit = game.header.selected_unit();
    if unit >= 0 {
        draw_square_explored(game, host, clock, controls, report, windows, unit, fonts);
    }
    if !unit_special_active(game, unit) || is_forced {
        let next_unit = get_next_active_unit(game, unit);
        unit_activate(
            game,
            host,
            clock,
            controls,
            report,
            windows.mini_map,
            next_unit,
            fonts,
        );
        is_busy = BUSY_ORDERS.contains(&orders_of(game, game.header.selected_unit()));
        is_view_turned = !is_busy;
    }
    let unit = game.header.selected_unit();
    if unit >= 0 {
        game.header.set_view_mode(GIVING_ORDERS);
        game.header.set_end_of_turn_pending(false);
        if !is_busy {
            turn_cursor_to(game, host, controls, report, unit, is_view_turned, fonts);
        }
        main_win_check_menu_items(game, host, controls, report, windows.menu, fonts);
        let panel = windows.panel;
        let parts = panel.parts;
        game_win_redraw(
            game,
            host,
            panel.object,
            &parts.game,
            &parts.port,
            &parts.screen,
        );
    } else {
        wind_up_the_turn(game, host, controls, report, windows, fonts);
    }
    if game.header.selected_unit() >= 0 && game.header.game_flags() & TUTORIAL_FLAG != 0 {
        check_tut(game, host, controls, report, fonts);
    }
    is_busy
}

/// Explores around the unit and draws its square, the unit not blinking meanwhile.
#[allow(clippy::too_many_arguments)]
fn draw_square_explored(
    game: &mut Game,
    host: &mut (impl Drawing
              + Handlers
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    windows: &TurnEndWindows,
    unit: i16,
    fonts: PopupFonts,
) {
    game.is_unit_blinking = false;
    explore_square(game, host, clock, controls, report, unit, fonts);
    let (column, row) = square_of(game, unit);
    draw_map_region(
        game,
        host,
        controls,
        report,
        windows.mini_map,
        column,
        row,
        1,
        1,
        true,
        fonts,
    );
    game.is_unit_blinking = true;
}

/// Puts the cursor on the unit's square when that is on the map, and brings it into view
/// when asked.
fn turn_cursor_to(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit: i16,
    is_view_turned: bool,
    fonts: PopupFonts,
) {
    let (column, row) = square_of(game, unit);
    if !on_map(game.map_size, column, row) {
        return;
    }
    set_cursor_pos(game, column, row);
    if is_view_turned {
        let cursor = (game.cursor.column, game.cursor.row);
        possibly_center(
            game,
            host,
            controls,
            report,
            cursor,
            cursor,
            CURSOR_LEFT_IN_PLACE,
            fonts,
        );
    }
}

/// With no unit left to give orders to: marks the end of the turn as pending, shows the
/// map's pieces, ends a turn handed to the player unless its end is to be confirmed, and
/// greys the orders.
fn wind_up_the_turn(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    windows: &TurnEndWindows,
    fonts: PopupFonts,
) {
    game.header.set_end_of_turn_pending(true);
    game_brains_set_view_mode(
        game,
        host,
        controls,
        report,
        windows.mini_map,
        windows.menu,
        fonts,
    );
    let is_end_confirmed = game.header.game_flags() & END_OF_TURN_CONFIRMED_FLAG != 0;
    if game.is_turn_handed_to_player && !is_end_confirmed {
        game.header.set_human_turn_active(false);
    }
    freeze_menus(host, windows.menu);
}

fn square_of(game: &Game, unit: i16) -> (i16, i16) {
    let record = unit_record(game, unit);
    (i16::from(record.x()), i16::from(record.y()))
}

/// The orders of a unit, which may be none.
// BUG(1995) B130: with no unit left, the orders read are unit -1's, the last bytes of the
// colony table.
fn orders_of(game: &Game, unit: i16) -> Orders {
    if unit == NO_UNIT {
        return unit_before_the_table(&game.colonies).orders();
    }
    unit_record(game, unit).orders()
}

fn unit_record(game: &Game, unit: i16) -> &Unit {
    usize::try_from(unit)
        .ok()
        .and_then(|place| game.units.records.get(place))
        .unwrap_or_else(|| panic!("{ROUTINE} reads unit {unit}, outside the unit table"))
}

/// The original's `orders_wait`: the selected unit waits, and the next unit that wants
/// orders is selected even if it could still be moved.
#[allow(clippy::too_many_arguments)]
pub fn orders_wait(
    game: &mut Game,
    host: &mut (impl Drawing
              + Handlers
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    windows: &TurnEndWindows,
    fonts: PopupFonts,
) {
    const MOVE_ON_FORCED: bool = true;
    game_brains_end_unit_turn(
        game,
        host,
        clock,
        controls,
        report,
        windows,
        MOVE_ON_FORCED,
        fonts,
    );
}

//! Clicks on the trade routes report.

use std::ops::Range;

use crate::control_chain::Controls;
use crate::drawing::font_height_1058_be4f;
use crate::event_table::Handler;
use crate::game::Game;
use crate::game_window::game_win_redraw;
use crate::host::{Drawing, Handlers, Resources, SystemControls, TickClock, WindowSystem};
use crate::popup_asking::popup_ask;
use crate::popup_text::{PopupFonts, PopupText};
use crate::record::{table_byte_mut, table_text};
use crate::route_box::route_box_parse;
use crate::text::{terminated_text, TERMINATOR};
use crate::window_classes::ReportWindowParts;
use crate::window_ref::{
    get_event_window, set_popup_parent, WindowRef, MAIN_WINDOW_OBJECT, REPORT_WINDOW_DIALOG,
};
use crate::window_system::msdo_all_tasks_1058_bc15;

const ROUTINE: &str = "ReportWin_OnTradeRouteClick";

/// The original's `ReportWin_OnTradeRouteClick`, which the trade routes report has a left
/// click call.
pub const REPORT_WIN_ON_TRADE_ROUTE_CLICK: Handler = Handler(0x1058_8868);

/// The rows of the report that show the route's stops, counted from the window's top.
const STOP_ROWS: Range<i16> = 0x69..0x195;
/// Where the line that names the route starts, counted from the window's top.
const NAME_LINE_TOP: i16 = 0x19;
/// How far the line that names the route reaches below two lines of the small font.
const NAME_LINE_BELOW_TWO_LINES: i16 = 0x1d;

const ASKING_THE_NAME: &[u8] = b"TRADENAME";
const LONGEST_NAME: i16 = 0x1f;
const NAMED: i16 = 0;
/// The bytes the original keeps the offered name in, its zero byte included.
const OFFERED_NAME_BYTES: usize = 0x50;
const NAME_SLOT_OF_THE_TYPED_NAME: usize = 0;

const IS_BUSY: i16 = 1;
const IS_IDLE: i16 = 0;

/// The original's `ReportWin_OnTradeRouteClick`: a click on the trade routes report, unless
/// one is being handled already. Inside the report window, with popups opening over it, a
/// click on the rows of stops goes to [`route_box_parse`] and one on the line naming the
/// route asks for a new name; either draws the report afresh, as a name given does. Popups
/// open over the main window again afterwards.
#[allow(clippy::too_many_arguments)]
pub fn report_win_on_trade_route_click(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources + Handlers),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    mouse_x: i16,
    mouse_y: i16,
    fonts: PopupFonts,
) {
    if game.trade_click_busy != IS_IDLE {
        return;
    }
    game.trade_click_busy = IS_BUSY;
    handle_the_click(game, host, controls, report, mouse_x, mouse_y, fonts);
    game.trade_click_busy = IS_IDLE;
    msdo_all_tasks_1058_bc15(host);
    set_popup_parent(game, MAIN_WINDOW_OBJECT);
}

#[allow(clippy::too_many_arguments)]
fn handle_the_click(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources + Handlers),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    mouse_x: i16,
    mouse_y: i16,
    fonts: PopupFonts,
) {
    let window = report_window_handling_the_event(game);
    let area = report.child.frame.rect;
    let is_outside =
        area.left > mouse_x || area.right < mouse_x || area.top > mouse_y || area.bottom < mouse_y;
    if is_outside {
        return;
    }
    let x = mouse_x.wrapping_sub(area.left);
    let y = mouse_y.wrapping_sub(area.top);
    set_popup_parent(game, window);
    if STOP_ROWS.contains(&y) {
        route_box_parse(game, host, controls, report, x, y, fonts);
        redraw(game, host, report);
        return;
    }
    if y < NAME_LINE_TOP || y >= name_line_bottom(game) {
        return;
    }
    if ask_the_name(game, host, controls, report, fonts) == NAMED {
        rename_the_route(game);
        redraw(game, host, report);
    }
}

/// The original takes the window whose event is handled for the report window, which is the
/// only one the port keeps for it.
fn report_window_handling_the_event(game: &Game) -> WindowRef {
    let window = get_event_window(game);
    assert!(
        window == REPORT_WINDOW_DIALOG,
        "{ROUTINE} takes the window object at {:#010x}, handling the event, for the report window",
        window.0
    );
    window
}

fn name_line_bottom(game: &Game) -> i16 {
    font_height_1058_be4f(&game.fonts.small)
        .wrapping_mul(2)
        .wrapping_add(NAME_LINE_BELOW_TWO_LINES)
}

fn ask_the_name(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) -> i16 {
    let offered_name = current_route_name(game);
    let text = PopupText {
        name: ASKING_THE_NAME,
        chosen: LONGEST_NAME,
        typed: Some(&offered_name),
    };
    popup_ask(game, host, controls, report, text, fonts)
}

fn current_route_name(game: &Game) -> Vec<u8> {
    let start = i32::from(game.current.route_record_position);
    let name = table_text(&game.routes, start, ROUTINE);
    assert!(
        name.len() < OFFERED_NAME_BYTES,
        "{ROUTINE} copies a route name of {} letters into {OFFERED_NAME_BYTES} bytes",
        name.len()
    );
    name
}

/// Copies the name typed over the current route's, with the zero byte that ends it, as the
/// original's copy does.
fn rename_the_route(game: &mut Game) {
    let typed_name = terminated_text(
        &game.message_arguments.names,
        NAME_SLOT_OF_THE_TYPED_NAME,
        ROUTINE,
    )
    .to_vec();
    let start = i32::from(game.current.route_record_position);
    for (position, &letter) in (start..).zip(typed_name.iter().chain([&TERMINATOR])) {
        *table_byte_mut(&mut game.routes, position, ROUTINE) = letter;
    }
}

fn redraw(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem),
    report: &ReportWindowParts,
) {
    let window = &report.child.window;
    game_win_redraw(
        game,
        host,
        REPORT_WINDOW_DIALOG,
        &window.game,
        &window.port,
        &window.screen,
    );
}

//! The clicks and requests that close a report window.

use crate::control_chain::Controls;
use crate::event_table::Handler;
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::window_classes::{report_win_done, ReportWindowParts};
use crate::window_ref::WindowRef;
use crate::window_system::col_child_is_small_desktop;

/// What a report window answers when it is asked to close: that it may.
const MAY_CLOSE: i16 = 1;

/// Where the original keeps [`report_win_on_trade_route_extra_click`], which a button names
/// as the routine its click calls.
pub const TRADE_ROUTE_EXTRA_CLICK: Handler = Handler(0x1058_89ea);

/// The original's `ReportWin_Close`: closes the report, when it is the window whose event is
/// being handled, and answers that it may close.
pub fn report_win_close(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
) -> i16 {
    if game.event_window != WindowRef::NONE {
        report_win_done(game, host, controls, report);
    }
    MAY_CLOSE
}

/// The original's `ReportWin_OnOKClick`: a click on the report's OK button closes it.
pub fn report_win_on_okclick(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
) {
    if game.event_window == WindowRef::NONE {
        return;
    }
    report_win_done(game, host, controls, report);
}

/// The original's `ReportWin_LeftMouseClick`: a click on the report closes it when the
/// desktop is no wider than the game's screen, or the report runs as a modal window. The
/// original is also handed where the click was, which it never reads.
pub fn report_win_left_mouse_click(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
) {
    if game.event_window == WindowRef::NONE {
        return;
    }
    if col_child_is_small_desktop(host) != 0 || report.report.is_modal != 0 {
        report_win_done(game, host, controls, report);
    }
}

/// The original's `ReportWin_OnTradeRouteExtraClick`: a click on the trade route report's
/// extra button closes the report.
pub fn report_win_on_trade_route_extra_click(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
) {
    // BUG(1995) B83: no test for a window whose event is handled; the original would close the report at the null pointer.
    if game.event_window == WindowRef::NONE {
        panic!("ReportWin_OnTradeRouteExtraClick closes the report at the null pointer");
    }
    report_win_done(game, host, controls, report);
}

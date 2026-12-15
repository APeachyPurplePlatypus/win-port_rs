//! A click on the information panel's window.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Handlers, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::information_panel::{update_stats, InformationPanel, INFORMATION_WINDOW_OBJECT};
use crate::map_redraw::game_brains_set_view_mode;
use crate::next_unit::{game_brains_end_unit_turn, TurnEndWindows};
use crate::popup_text::PopupFonts;
use crate::screen_area::Rect;
use crate::window_classes::ReportWindowParts;
use crate::window_object::DialogWindow;
use crate::window_ref::get_event_window;
use crate::window_system::win_show_and_focus_1058_bc47;

const ROUTINE: &str = "StatWin_LeftMouseClick";

const VIEWING_THE_MAP: i16 = 1;
const IS_MOVE_ON_FORCED: bool = false;

/// The information panel's window as a click on it reaches it: the panel, and the part of
/// the window that gives the keyboard to its controls.
pub struct ClickedPanel<'parts> {
    pub panel: InformationPanel<'parts>,
    pub dialog: &'parts DialogWindow,
}

/// The original's `StatWin_LeftMouseClick`: a click inside the information window gives it
/// the keyboard. Then, with the turn waiting to end, the player's part of the turn is over;
/// while the map is viewed, the selected unit's turn ends; otherwise the map is viewed and
/// the panel drawn again.
#[allow(clippy::too_many_arguments)]
pub fn stat_win_left_mouse_click(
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
    clicked: ClickedPanel,
    x: i16,
    y: i16,
    fonts: PopupFonts,
) {
    let event_window = get_event_window(game);
    assert!(
        event_window == INFORMATION_WINDOW_OBJECT,
        "{ROUTINE} reads the window whose event is handled, {event_window:?}, as the information window"
    );
    let window = &clicked.panel.window;
    if !is_inside_the_edges(&window.child.rect, x, y) {
        return;
    }
    win_show_and_focus_1058_bc47(host, controls, window.screen, clicked.dialog);
    if game.header.is_end_of_turn_pending() {
        game.header.set_human_turn_active(false);
        return;
    }
    if game.header.view_mode() == VIEWING_THE_MAP {
        game_brains_end_unit_turn(
            game,
            host,
            clock,
            controls,
            report,
            windows,
            IS_MOVE_ON_FORCED,
            fonts,
        );
        return;
    }
    game_brains_set_view_mode(
        game,
        host,
        controls,
        report,
        windows.mini_map,
        windows.menu,
        fonts,
    );
    update_stats(game, host, controls, report, clicked.panel, fonts);
}

fn is_inside_the_edges(area: &Rect, x: i16, y: i16) -> bool {
    area.left < x && area.right > x && area.top < y && area.bottom > y
}

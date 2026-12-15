//! The Europe screen's two panels of ships at sea: those sailing to Europe and those
//! sailing from it.

use crate::control_chain::Controls;
use crate::current::set_europe;
use crate::europe_ships::{europe_win_draw_transit_unit, EuropeView, ShipRow};
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_searches::top_unit_in_square;
use crate::popup_text::PopupFonts;
use crate::screen_area::Rect;
use crate::screen_windows::{europe_win_update_europe, ScreenPicture};
use crate::text::{append_text, say_string, strings, terminated_text, TERMINATOR};
use crate::unit_chain::next_unit;
use crate::window_classes::ReportWindowParts;
use crate::window_ref::Screen;
use crate::window_system::copy_rect_to_screen;

const INBOUND_ROUTINE: &str = "EuropeWin_DrawInbound";
const OUTBOUND_ROUTINE: &str = "EuropeWin_DrawOutBound";

const PANEL_TOP: i16 = 0x102;
const PANEL_WIDTH: i16 = 0x8b;
const PANEL_HEIGHT: i16 = 0x79;
const SHIPS_PER_ROW: i16 = 0xd;
const FULL_SIZE_GAP: i16 = 1;
const NO_OUTLINE: i16 = -1;

/// The heading over each panel: its colour, how far down its lines are written and how.
const HEADING_COLOR: u8 = 0x77;
const HEADING_DOWN: i16 = 0x10c;
const SECOND_LINE_DOWN: i16 = 0x11b;
const HEADING_ALIGNMENT: i16 = 0;
const LINE_BYTES: usize = 0x50;
const MISC_EXPECTED_SOON: usize = 9;
const MISC_BOUND_FOR: usize = 10;

/// Each power's units at sea stand on squares off the map, numbered back from the power's
/// own number: two kinds of passage each way.
const SAILING_TO_EUROPE: [i16; 2] = [0x10, 0xc];
const SAILING_FROM_EUROPE: [i16; 2] = [0x1c, 0x18];

/// A panel of ships at sea: where it is, where its heading is written and where its row of
/// ships starts.
struct VoyagePanel {
    left: i16,
    heading_across: i16,
    lane_x: i16,
    sailing: [i16; 2],
}

const OUTBOUND_PANEL: VoyagePanel = VoyagePanel {
    left: 2,
    heading_across: 0x47,
    lane_x: 3,
    sailing: SAILING_TO_EUROPE,
};
const INBOUND_PANEL: VoyagePanel = VoyagePanel {
    left: 0x8f,
    heading_across: 0xd4,
    lane_x: 0x90,
    sailing: SAILING_FROM_EUROPE,
};

/// The original's `EuropeWin_DrawOutBound`: draws the panel of the ships sailing to Europe,
/// headed "Expected soon". With `is_shown_at_once`, the panel is copied to the screen.
#[allow(clippy::too_many_arguments)]
pub fn europe_win_draw_out_bound(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    view: &EuropeView,
    europe_screen: &ScreenPicture,
    screen: &Screen,
    is_shown_at_once: bool,
    fonts: PopupFonts,
) {
    set_europe(game, view.window.nation);
    update_panel(host, europe_screen, &OUTBOUND_PANEL);
    let mut heading = [TERMINATOR; LINE_BYTES];
    let expected_soon = strings(&game.text_pool, game.misc_words[MISC_EXPECTED_SOON]);
    append_text(&mut heading, expected_soon, OUTBOUND_ROUTINE);
    host.set_text_color(HEADING_COLOR);
    let heading = terminated_text(&heading, 0, OUTBOUND_ROUTINE);
    write_line(game, host, view, &OUTBOUND_PANEL, heading, HEADING_DOWN);
    draw_ships_at_sea(game, host, controls, report, view, &OUTBOUND_PANEL, fonts);
    if is_shown_at_once {
        copy_panel_to_screen(host, view, screen, &OUTBOUND_PANEL);
    }
}

/// The original's `EuropeWin_DrawInbound`: draws the panel of the ships sailing from Europe,
/// headed "Bound for" and the name of the power's country. With `is_shown_at_once`, the
/// panel is copied to the screen.
#[allow(clippy::too_many_arguments)]
pub fn europe_win_draw_inbound(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    view: &EuropeView,
    europe_screen: &ScreenPicture,
    screen: &Screen,
    is_shown_at_once: bool,
    fonts: PopupFonts,
) {
    set_europe(game, view.window.nation);
    update_panel(host, europe_screen, &INBOUND_PANEL);
    let mut heading = [TERMINATOR; LINE_BYTES];
    say_string(
        &mut heading,
        &game.text_pool,
        game.misc_words[MISC_BOUND_FOR],
    );
    host.set_text_color(HEADING_COLOR);
    let heading = terminated_text(&heading, 0, INBOUND_ROUTINE);
    write_line(game, host, view, &INBOUND_PANEL, heading, HEADING_DOWN);
    let mut country = [TERMINATOR; LINE_BYTES];
    append_text(
        &mut country,
        country_of_the_current_power(game),
        INBOUND_ROUTINE,
    );
    let country = terminated_text(&country, 0, INBOUND_ROUTINE);
    write_line(game, host, view, &INBOUND_PANEL, country, SECOND_LINE_DOWN);
    draw_ships_at_sea(game, host, controls, report, view, &INBOUND_PANEL, fonts);
    if is_shown_at_once {
        copy_panel_to_screen(host, view, screen, &INBOUND_PANEL);
    }
}

fn update_panel(
    host: &mut (impl Drawing + WindowSystem),
    europe_screen: &ScreenPicture,
    panel: &VoyagePanel,
) {
    europe_win_update_europe(
        host,
        europe_screen,
        panel.left,
        PANEL_TOP,
        PANEL_WIDTH,
        PANEL_HEIGHT,
    );
}

/// Panics for a power with no country's name: the original would read past the table of
/// them.
fn country_of_the_current_power(game: &Game) -> &[u8] {
    let nation = game.current.nation;
    let texts = usize::try_from(nation)
        .ok()
        .and_then(|nation| game.nation_texts.get(nation))
        .unwrap_or_else(|| panic!("{INBOUND_ROUTINE} reads the country of power {nation}"));
    terminated_text(texts.country(), 0, INBOUND_ROUTINE)
}

fn write_line(
    game: &Game,
    drawing: &mut impl Drawing,
    view: &EuropeView,
    panel: &VoyagePanel,
    line: &[u8],
    down: i16,
) {
    drawing.draw_text(
        view.port,
        &game.fonts.report_small,
        line,
        view.frame.left.wrapping_add(panel.heading_across),
        view.frame.top.wrapping_add(down),
        HEADING_ALIGNMENT,
    );
}

/// The units on both of the panel's squares at sea, in one row.
fn draw_ships_at_sea(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    view: &EuropeView,
    panel: &VoyagePanel,
    fonts: PopupFonts,
) {
    let row = ShipRow {
        lane_x: panel.lane_x,
        quarter_size_ship_count: SHIPS_PER_ROW,
        full_size_gap: FULL_SIZE_GAP,
    };
    let mut ship_number = 0;
    for back_from_the_power in panel.sailing {
        let square = game.current.nation.wrapping_sub(back_from_the_power);
        let mut unit = top_unit_in_square(game, host, controls, report, square, square, fonts);
        while unit >= 0 {
            europe_win_draw_transit_unit(
                game,
                host,
                view,
                unit,
                &row,
                &mut ship_number,
                NO_OUTLINE,
            );
            unit = next_unit(&game.units, unit);
        }
    }
}

fn copy_panel_to_screen(
    drawing: &mut (impl Drawing + WindowSystem),
    view: &EuropeView,
    screen: &Screen,
    panel: &VoyagePanel,
) {
    let frame = view.frame;
    let area = Rect {
        left: frame.left.wrapping_add(panel.left),
        top: frame.top.wrapping_add(PANEL_TOP),
        right: frame.left.wrapping_add(panel.left + PANEL_WIDTH),
        bottom: frame.top.wrapping_add(PANEL_TOP + PANEL_HEIGHT),
    };
    copy_rect_to_screen(drawing, view.port, screen, Some(&area));
}

/// The original's `EuropeWin_DrawTransit`: draws both panels of ships at sea, those sailing
/// from Europe first. With `is_shown_at_once`, each is copied to the screen.
#[allow(clippy::too_many_arguments)]
pub fn europe_win_draw_transit(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    view: &EuropeView,
    europe_screen: &ScreenPicture,
    screen: &Screen,
    is_shown_at_once: bool,
    fonts: PopupFonts,
) {
    europe_win_draw_inbound(
        game,
        host,
        controls,
        report,
        view,
        europe_screen,
        screen,
        is_shown_at_once,
        fonts,
    );
    europe_win_draw_out_bound(
        game,
        host,
        controls,
        report,
        view,
        europe_screen,
        screen,
        is_shown_at_once,
        fonts,
    );
}

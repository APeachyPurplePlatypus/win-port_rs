//! The Europe screen's ships in port and the holds of the one chosen.

use crate::cargo::{get_cargo, get_cargo_amount};
use crate::control_chain::Controls;
use crate::current::set_europe;
use crate::drawn_icons::icon;
use crate::europe_ships::{europe_win_draw_transit_unit, EuropeView, ShipRow};
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::numbered_units::nth_europe_vessel;
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_i16};
use crate::screen_area::{compute_europe_cargo_box, Rect};
use crate::screen_windows::{europe_win_update_europe, ScreenPicture};
use crate::text::{colon_string, say_string, space_string, strings, terminated_text, TERMINATOR};
use crate::unit::{Unit, UnitKind};
use crate::unit_type::{unit_type_byte, UnitType, HOLDS_OFFSET, NAME_OFFSET};
use crate::window_classes::ReportWindowParts;
use crate::window_ref::Screen;
use crate::window_system::copy_rect_to_screen;

const ROUTINE: &str = "EuropeWin_DrawEuropeShips";

/// Where the ships in port are in the Europe screen's picture, and how big.
const PORT_LEFT: i16 = 0x11c;
const PORT_TOP: i16 = 0x102;
const PORT_WIDTH: i16 = 0xa3;
const PORT_HEIGHT: i16 = 0x90;

/// The heading over the ships: its colour, where its lines are written and how.
const HEADING_COLOR: u8 = 0x77;
const HEADING_ACROSS: i16 = 0x16d;
const HEADING_DOWN: i16 = 0x10c;
const SECOND_LINE_DOWN: i16 = 0x11b;
const HEADING_ALIGNMENT: i16 = 0;
const LINE_BYTES: usize = 0x50;
const MISC_NO_SHIPS_IN_PORT: usize = 11;
const MISC_LOADING: usize = 23;
/// A merchantman's name is too long to share the heading's line.
const MERCHANTMAN: UnitKind = UnitKind(14);

/// The row the ships in port stand in.
const PORT_ROW: ShipRow = ShipRow {
    lane_x: 0x11f,
    quarter_size_ship_count: 5,
    full_size_gap: 2,
};
const NO_OUTLINE: i16 = -1;
const CHOSEN_OUTLINE: i16 = 10;
const DRAGGED_OUTLINE: i16 = 15;
const DRAGGING_FROM_A_SHIP: i16 = 1;

const HOLDS_SHOWN: i16 = 6;
const EMPTY_HOLD_PICTURE: i16 = 123;
/// The pictures of goods carried: a full load of a hundred or more, and less.
const FULL_LOAD_PICTURES: i16 = 0x17;
const PART_LOAD_PICTURES: i16 = 0x27;
const FULL_LOAD: i16 = 100;
const GOODS_ACROSS_IN_HOLD: i16 = 0xc;

/// The original's `EuropeWin_DrawEuropeShips`: draws the ships in port on the Europe screen.
/// With none it says so and shows empty holds. Otherwise it names the chosen ship, draws the
/// ships in a row, the chosen one outlined, and shows the chosen ship's holds with the goods
/// in them. With `is_shown_at_once`, the ships in port are copied to the screen.
#[allow(clippy::too_many_arguments)]
pub fn europe_win_draw_europe_ships(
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
    europe_win_update_europe(
        host,
        europe_screen,
        PORT_LEFT,
        PORT_TOP,
        PORT_WIDTH,
        PORT_HEIGHT,
    );
    if game.ships_in_port == 0 {
        let no_ships = game.misc_words[MISC_NO_SHIPS_IN_PORT];
        host.set_text_color(HEADING_COLOR);
        let text = strings(&game.text_pool, no_ships);
        write_line(game, host, view, text, HEADING_DOWN);
        for hold in 0..HOLDS_SHOWN {
            draw_empty_hold(game, host, view, hold);
        }
    } else {
        let chosen = chosen_ship(game, host, controls, report, fonts);
        write_heading(game, host, view, chosen);
        draw_ships(game, host, controls, report, view, fonts);
        let chosen = chosen_ship(game, host, controls, report, fonts);
        draw_holds(game, host, view, chosen);
    }
    if is_shown_at_once {
        let frame = view.frame;
        let ships_in_port = Rect {
            left: frame.left.wrapping_add(PORT_LEFT),
            top: frame.top.wrapping_add(PORT_TOP),
            right: frame.left.wrapping_add(PORT_LEFT + PORT_WIDTH),
            bottom: frame.top.wrapping_add(PORT_TOP + PORT_HEIGHT),
        };
        copy_rect_to_screen(host, view.port, screen, Some(&ships_in_port));
    }
}

fn chosen_ship(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) -> i16 {
    let chosen = game.europe_selected_ship;
    nth_europe_vessel(game, host, controls, report, chosen, fonts)
}

/// "Loading: " and the ship's kind; a merchantman's kind goes on a line of its own, in the
/// game's text colour.
fn write_heading(game: &Game, drawing: &mut impl Drawing, view: &EuropeView, ship: i16) {
    let kind = ship_record(game, ship).kind();
    let kind_name = kind_name_of(game, kind);
    let mut heading = [TERMINATOR; LINE_BYTES];
    say_string(&mut heading, &game.text_pool, game.misc_words[MISC_LOADING]);
    colon_string(&mut heading);
    if kind != MERCHANTMAN {
        space_string(&mut heading);
        say_string(&mut heading, &game.text_pool, kind_name);
    }
    drawing.set_text_color(HEADING_COLOR);
    let text = terminated_text(&heading, 0, ROUTINE);
    write_line(game, drawing, view, text, HEADING_DOWN);
    if kind != MERCHANTMAN {
        return;
    }
    let mut second_line = [TERMINATOR; LINE_BYTES];
    say_string(&mut second_line, &game.text_pool, kind_name);
    drawing.set_text_color(game.text_color);
    let text = terminated_text(&second_line, 0, ROUTINE);
    write_line(game, drawing, view, text, SECOND_LINE_DOWN);
}

fn kind_name_of(game: &Game, kind: UnitKind) -> i16 {
    let name_at = field_position::<UnitType>(i16::from(kind.0), NAME_OFFSET);
    table_i16(&game.unit_types, name_at, ROUTINE)
}

fn write_line(game: &Game, drawing: &mut impl Drawing, view: &EuropeView, text: &[u8], down: i16) {
    drawing.draw_text(
        view.port,
        &game.fonts.report_small,
        text,
        view.frame.left.wrapping_add(HEADING_ACROSS),
        view.frame.top.wrapping_add(down),
        HEADING_ALIGNMENT,
    );
}

/// Panics for a ship that is not in port: the original would read the bytes before the
/// unit table.
fn ship_record(game: &Game, ship: i16) -> &Unit {
    usize::try_from(ship)
        .ok()
        .and_then(|ship| game.units.records.get(ship))
        .unwrap_or_else(|| panic!("{ROUTINE} reads ship unit {ship}"))
}

fn draw_ships(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    view: &EuropeView,
    fonts: PopupFonts,
) {
    let mut ship_number = 0;
    for ship_in_port in 0..game.ships_in_port {
        let ship = nth_europe_vessel(game, host, controls, report, ship_in_port, fonts);
        let outline = ship_outline(game, ship_in_port);
        europe_win_draw_transit_unit(game, host, view, ship, &PORT_ROW, &mut ship_number, outline);
    }
}

/// The chosen ship is outlined, more brightly while goods are dragged from a ship. The
/// original also outlines the highlighted ship brightly under a test of a word that nothing in
/// the game writes, so that test never passes and is left out, as is a second test of another
/// such word that always passes.
fn ship_outline(game: &Game, ship_in_port: i16) -> i16 {
    let is_chosen = ship_in_port == game.europe_selected_ship;
    if !is_chosen && ship_in_port != game.europe_ship_highlight {
        return NO_OUTLINE;
    }
    if game.europe_drag_mode == DRAGGING_FROM_A_SHIP {
        DRAGGED_OUTLINE
    } else if is_chosen {
        CHOSEN_OUTLINE
    } else {
        NO_OUTLINE
    }
}

/// Each hold the ship's kind has shows the goods in it; the others show an empty hold.
fn draw_holds(game: &Game, drawing: &mut impl Drawing, view: &EuropeView, ship: i16) {
    let kind = ship_record(game, ship).kind();
    let holds = i16::from(unit_type_byte(
        &game.unit_types,
        kind,
        HOLDS_OFFSET,
        ROUTINE,
    ));
    for hold in 0..HOLDS_SHOWN {
        if hold >= holds {
            draw_empty_hold(game, drawing, view, hold);
            continue;
        }
        let goods = get_cargo(&game.units, ship, hold);
        if goods < 0 {
            continue;
        }
        let amount = get_cargo_amount(&game.units, ship, hold);
        let first_picture = if amount >= FULL_LOAD {
            FULL_LOAD_PICTURES
        } else {
            PART_LOAD_PICTURES
        };
        let place = compute_europe_cargo_box(hold);
        let goods_picture = icon(game, first_picture.wrapping_add(goods), ROUTINE);
        let left = view
            .frame
            .left
            .wrapping_add(place.x)
            .wrapping_add(GOODS_ACROSS_IN_HOLD);
        let top = view.frame.top.wrapping_add(place.y);
        drawing.draw_sprite(goods_picture, view.port, left, top);
    }
}

fn draw_empty_hold(game: &Game, drawing: &mut impl Drawing, view: &EuropeView, hold: i16) {
    let place = compute_europe_cargo_box(hold);
    drawing.draw_sprite(
        icon(game, EMPTY_HOLD_PICTURE, ROUTINE),
        view.port,
        view.frame.left.wrapping_add(place.x),
        view.frame.top.wrapping_add(place.y),
    );
}

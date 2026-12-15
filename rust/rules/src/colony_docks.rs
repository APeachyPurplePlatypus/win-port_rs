//! The colony screen's docks: the carriers in port and the holds of the one chosen.

use crate::cargo::{get_cargo, get_cargo_amount};
use crate::control_chain::Controls;
use crate::current::set_colony;
use crate::drawing::{sprite_width_1010_e60f, Port};
use crate::drawn_icons::icon;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::numbered_units::nth_cargo_vessel;
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_i16};
use crate::screen_area::{compute_colony_cargo_box, Rect};
use crate::screen_windows::{colony_win_update_colony, ColonyWindow, ScreenPicture};
use crate::text::{append_text, colon_string, say_string, strings, terminated_text, TERMINATOR};
use crate::unit::Unit;
use crate::unit_facts::is_ship;
use crate::unit_piece::piece_draw;
use crate::unit_type::{unit_type_byte, UnitType, HOLDS_OFFSET, NAME_OFFSET};
use crate::window_classes::ReportWindowParts;
use crate::window_ref::Screen;
use crate::window_system::copy_rect_to_screen_1010_e6a4;

const ROUTINE: &str = "ColonyWin_DrawColonyShips";

/// Where the docks are in the colony screen's picture, and how big.
const DOCKS_LEFT: i16 = 0xf2;
const DOCKS_TOP: i16 = 0x110;
const DOCKS_WIDTH: i16 = 0xaa;
const DOCKS_HEIGHT: i16 = 0x73;

/// The heading over the docks: its colour, where it is written and how.
const HEADING_COLOR: u8 = 0x39;
const HEADING_ACROSS: i16 = 0x147;
const HEADING_DOWN: i16 = 0x119;
const HEADING_ALIGNMENT: i16 = 0;
const LINE_BYTES: usize = 0x50;
const MISC_NO_SHIPS_IN_PORT: usize = 11;
const MISC_LOADING: usize = 23;

const HOLDS_SHOWN: i16 = 6;
const EMPTY_HOLD_PICTURE: i16 = 123;
/// The pictures of goods carried: a full load of a hundred or more, and less.
const FULL_LOAD_PICTURES: i16 = 0x17;
const PART_LOAD_PICTURES: i16 = 0x27;
const FULL_LOAD: i16 = 100;
/// Goods pictures wider than an empty hold less this are drawn at four fifths.
const HOLD_ROOM_LEFT: i16 = 10;
const NARROWED: (i16, i16) = (4, 5);
const WHOLE_SIZE: (i16, i16) = (1, 1);
/// Where goods are drawn in their hold.
const GOODS_ACROSS_IN_HOLD: i16 = 0xd;
const GOODS_DOWN_IN_HOLD: i16 = 3;

/// The carriers stand in two rows: a few drawn far apart, then many counted close together
/// and not drawn.
const FIRST_ROW: CarrierRow = CarrierRow {
    across: 0x106,
    down: 0x13c,
    carriers: 4,
    apart: 0x22,
};
const SECOND_ROW: CarrierRow = CarrierRow {
    across: 0xf5,
    down: 0x119,
    carriers: 0x10,
    apart: 5,
};
/// A ship in the first row stands higher than other carriers, and each ship after the
/// first one more.
const SHIP_RAISED: i16 = 5;
const LATER_SHIP_RAISED: i16 = 1;
const PIECE_FLAGS: i16 = 0;
const PIECE_WITH_BOYCOTT: i16 = 0x64;

/// The box around the chosen carrier, and around the highlighted one.
const CHOSEN_COLOR: u8 = 0xff;
const HIGHLIGHTED_COLOR: u8 = 0xfa;
const BOX_HALF_WIDTH: i16 = 0x10;
const BOX_ABOVE: i16 = 3;
const BOX_BELOW: i16 = 0x20;

#[derive(Clone, Copy)]
struct CarrierRow {
    across: i16,
    down: i16,
    carriers: i16,
    apart: i16,
}

/// The original's `ColonyWin_DrawColonyShips`: draws the colony screen's docks. With no
/// carrier in port it says so and shows empty holds. Otherwise it names the chosen carrier,
/// draws the carriers of the first row, boxes the chosen and the highlighted one unless a
/// scout is visiting, and shows the chosen carrier's holds with the goods in them. With
/// `is_shown_at_once`, the docks are copied to the screen.
#[allow(clippy::too_many_arguments)]
pub fn colony_win_draw_colony_ships(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    colony_screen: &ScreenPicture,
    screen: &Screen,
    window: &ColonyWindow,
    is_shown_at_once: bool,
    fonts: PopupFonts,
) {
    set_colony(game, window.colony);
    colony_win_update_colony(
        host,
        colony_screen,
        DOCKS_LEFT,
        DOCKS_TOP,
        DOCKS_WIDTH,
        DOCKS_HEIGHT,
    );
    let port = colony_screen.window_port;
    let frame = colony_screen.shown_at;
    if game.colony_square_carriers == 0 {
        let no_ships = game.misc_words[MISC_NO_SHIPS_IN_PORT];
        write_heading(game, host, port, frame, strings(&game.text_pool, no_ships));
        for hold in 0..HOLDS_SHOWN {
            draw_empty_hold(game, host, port, frame, hold);
        }
    } else {
        let chosen = chosen_carrier(game, host, controls, report, fonts);
        let heading = loading_heading(game, chosen);
        write_heading(
            game,
            host,
            port,
            frame,
            terminated_text(&heading, 0, ROUTINE),
        );
        draw_carriers(game, host, controls, report, port, frame, fonts);
        let chosen = chosen_carrier(game, host, controls, report, fonts);
        draw_holds(game, host, port, frame, chosen);
    }
    if is_shown_at_once {
        let docks = Rect {
            left: frame.left.wrapping_add(DOCKS_LEFT),
            top: frame.top.wrapping_add(DOCKS_TOP),
            right: frame.left.wrapping_add(DOCKS_LEFT + DOCKS_WIDTH),
            bottom: frame.top.wrapping_add(DOCKS_TOP + DOCKS_HEIGHT),
        };
        copy_rect_to_screen_1010_e6a4(host, port, screen, Some(&docks));
    }
}

fn chosen_carrier(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) -> i16 {
    let chosen = game.selected_carrier;
    nth_cargo_vessel(game, host, controls, report, chosen, fonts)
}

/// "Loading: " and the name of the carrier's kind.
fn loading_heading(game: &Game, carrier: i16) -> [u8; LINE_BYTES] {
    let mut heading = [TERMINATOR; LINE_BYTES];
    say_string(&mut heading, &game.text_pool, game.misc_words[MISC_LOADING]);
    colon_string(&mut heading);
    let kind = carrier_record(game, carrier).kind();
    let kind_name_at = field_position::<UnitType>(i16::from(kind.0), NAME_OFFSET);
    let kind_name = table_i16(&game.unit_types, kind_name_at, ROUTINE);
    append_text(&mut heading, strings(&game.text_pool, kind_name), ROUTINE);
    heading
}

fn write_heading(
    game: &Game,
    drawing: &mut impl Drawing,
    port: &Port,
    frame: &Rect,
    heading: &[u8],
) {
    drawing.set_text_color(HEADING_COLOR);
    drawing.draw_text(
        port,
        &game.fonts.report_small,
        heading,
        frame.left.wrapping_add(HEADING_ACROSS),
        frame.top.wrapping_add(HEADING_DOWN),
        HEADING_ALIGNMENT,
    );
}

/// Panics for a carrier the colony's square does not have: the original would read the
/// bytes before the unit table.
fn carrier_record(game: &Game, carrier: i16) -> &Unit {
    usize::try_from(carrier)
        .ok()
        .and_then(|carrier| game.units.records.get(carrier))
        .unwrap_or_else(|| panic!("{ROUTINE} reads carrier unit {carrier}"))
}

fn draw_carriers(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    port: &Port,
    frame: &Rect,
    fonts: PopupFonts,
) {
    let mut row = FIRST_ROW;
    let mut is_first_row = true;
    let mut across = row.across;
    let mut in_row = 0;
    for carrier_number in 0..game.colony_square_carriers {
        let carrier = nth_cargo_vessel(game, host, controls, report, carrier_number, fonts);
        let mut down = row.down;
        if is_ship(carrier_record(game, carrier).kind()) && is_first_row {
            down = down.wrapping_sub(SHIP_RAISED);
            if carrier_number != 0 {
                down = down.wrapping_sub(LATER_SHIP_RAISED);
            }
        }
        let left = frame.left.wrapping_add(across);
        let top = frame.top.wrapping_add(down);
        if is_first_row {
            piece_draw(
                game,
                host,
                port,
                carrier,
                PIECE_FLAGS,
                left,
                top,
                PIECE_WITH_BOYCOTT,
            );
        }
        box_if_chosen(game, host, port, carrier_number, left, top);
        across = across.wrapping_add(row.apart);
        in_row += 1;
        if in_row >= row.carriers {
            if !is_first_row {
                break;
            }
            is_first_row = false;
            row = SECOND_ROW;
            across = row.across;
            in_row = 0;
        }
    }
}

/// Boxes the chosen carrier, or else the highlighted one, unless a scout is visiting.
fn box_if_chosen(
    game: &Game,
    drawing: &mut impl Drawing,
    port: &Port,
    carrier_number: i16,
    left: i16,
    top: i16,
) {
    let color = if game.selected_carrier == carrier_number {
        CHOSEN_COLOR
    } else if game.highlighted_carrier == carrier_number {
        HIGHLIGHTED_COLOR
    } else {
        return;
    };
    if game.scout_visit != 0 {
        return;
    }
    drawing.set_text_color(color);
    let outline = Rect {
        left: left.wrapping_sub(BOX_HALF_WIDTH),
        top: top.wrapping_sub(BOX_ABOVE),
        right: left.wrapping_add(BOX_HALF_WIDTH),
        bottom: top.wrapping_add(BOX_BELOW),
    };
    drawing.draw_rect(port, &outline);
}

/// Each hold the carrier's kind has shows the goods in it; the others show an empty hold.
fn draw_holds(game: &Game, drawing: &mut impl Drawing, port: &Port, frame: &Rect, carrier: i16) {
    let kind = carrier_record(game, carrier).kind();
    let holds = i16::from(unit_type_byte(
        &game.unit_types,
        kind,
        HOLDS_OFFSET,
        ROUTINE,
    ));
    for hold in 0..HOLDS_SHOWN {
        if hold >= holds {
            draw_empty_hold(game, drawing, port, frame, hold);
            continue;
        }
        let goods = get_cargo(&game.units, carrier, hold);
        if goods < 0 {
            continue;
        }
        let amount = get_cargo_amount(&game.units, carrier, hold);
        let first_picture = if amount >= FULL_LOAD {
            FULL_LOAD_PICTURES
        } else {
            PART_LOAD_PICTURES
        };
        let place = compute_colony_cargo_box(hold);
        let goods_picture = icon(game, first_picture.wrapping_add(goods), ROUTINE);
        let left = frame
            .left
            .wrapping_add(place.x)
            .wrapping_add(GOODS_ACROSS_IN_HOLD);
        let top = frame
            .top
            .wrapping_add(place.y)
            .wrapping_add(GOODS_DOWN_IN_HOLD);
        if is_wider_than_a_hold(game, first_picture.wrapping_add(goods)) {
            drawing.set_sprite_scale(NARROWED.0, NARROWED.1);
            drawing.draw_sprite(goods_picture, port, left, top);
            drawing.set_sprite_scale(WHOLE_SIZE.0, WHOLE_SIZE.1);
        } else {
            drawing.draw_sprite(goods_picture, port, left, top);
        }
    }
}

fn is_wider_than_a_hold(game: &Game, picture: i16) -> bool {
    let picture_width = sprite_width_1010_e60f(icon(game, picture, ROUTINE));
    let hold_width = sprite_width_1010_e60f(icon(game, EMPTY_HOLD_PICTURE, ROUTINE));
    picture_width > hold_width.wrapping_sub(HOLD_ROOM_LEFT)
}

fn draw_empty_hold(game: &Game, drawing: &mut impl Drawing, port: &Port, frame: &Rect, hold: i16) {
    let place = compute_colony_cargo_box(hold);
    let empty_hold = icon(game, EMPTY_HOLD_PICTURE, ROUTINE);
    drawing.draw_sprite(
        empty_hold,
        port,
        frame.left.wrapping_add(place.x),
        frame.top.wrapping_add(place.y),
    );
}

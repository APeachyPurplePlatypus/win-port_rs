//! The trade routes report's page: the current route's name and kind, the heads of its
//! columns and the panels its stops are listed in.

use crate::advisor_reports::report_win_trade_route1;
use crate::control_chain::Controls;
use crate::drawing::{
    font_height_1058_be4f, sprite_height_1058_c24c, sprite_width_1058_c203, Font, Port,
};
use crate::event_table::set_on_lclick_1058_bdb7;
use crate::game::Game;
use crate::host::{Drawing, SystemControls, WindowSystem};
use crate::port_making::grport_ctor;
use crate::port_setup::grport_init_wh_1058_c064;
use crate::record::{table_byte, table_text};
use crate::route_picking::BY_SEA_OFFSET;
use crate::screen_area::{rect_height_1058_bd4c, rect_width_1058_bd2d, Rect};
use crate::text::{say_string, space_string, strings, terminated_text};
use crate::trade_route_background::report_win_trade_route2;
use crate::trade_route_click::REPORT_WIN_ON_TRADE_ROUTE_CLICK;
use crate::window_classes::ReportWindowParts;
use crate::window_system::{msdo_all_tasks_1058_bc15, msget_text_length_1058_be29};

const ROUTINE: &str = "ReportWin_TradeRoutes";

const ROUTE_NAME_LABEL: usize = 1;
const ROUTE_KIND_LABEL: usize = 2;
const BY_SEA_LABEL: usize = 3;
const BY_LAND_LABEL: usize = 4;
const DESTINATION_LABEL: usize = 5;
const UNLOAD_CARGO_LABEL: usize = 6;
const LOAD_CARGO_LABEL: usize = 7;

const LABEL_COLOR: u8 = 0xff;
const VALUE_COLOR: u8 = 0x0c;
const COLUMN_HEAD_COLOR: u8 = 0xfa;
const LEFT_ALIGNED: i16 = 1;
const LINE_BYTES: usize = 0x50;

const HEADER_ACROSS: i16 = 10;
const HEADER_DOWN: i16 = 0x19;
/// How far the values stand right of their labels' column.
const VALUE_GAP: i16 = 10;
const GAP_BELOW_A_HEADER_LINE: i16 = 2;

/// The widest stop number the list prints, which places the column of destinations.
const WIDEST_STOP_NUMBER: &[u8] = b"0.  ";
const UNLOAD_CARGO_ACROSS: i16 = 0xe1;
const LOAD_CARGO_ACROSS: i16 = 0x1a9;
const GAP_ABOVE_THE_PANELS: i16 = 1;
const COLUMN_HEADS_LOWERED: i16 = 3;

/// The raised box about the header reaches from this far above the column heads' line.
const HEADER_BOX_ABOVE_THE_HEADS: i16 = 12;
const HEADER_BOX_LEFT: i16 = 1;
const HEADER_BOX_BOTTOM: i16 = 0x68;
const HEADER_BOX_SHORT_OF_THE_RIGHT: i16 = 2;

const PANELS_TOP: i16 = 0x69;
const PANEL: Rect = Rect {
    left: 0,
    top: 0,
    right: 0x12c,
    bottom: 0x4b,
};
const PANEL_ROWS: i16 = 5;
/// The panels' left edges in a row, the last reaching to one short of the report's right.
const PANEL_LEFTS: [i16; 3] = [1, 0xd7, 0x19f];
const LAST_PANEL_SHORT_OF_THE_RIGHT: i16 = 1;
const PANEL_FRAME_DEPTH: i16 = -2;
const PANEL_FRAME_LIGHT: i16 = 0xff;
const PANEL_FRAME_DARK: i16 = 7;

/// The original's `ReportWin_TradeRoutes`: draws the trade routes report's background and
/// close button, then its page for the current route: its name and kind, the heads of the
/// columns of stops in a raised box, and five rows of three panels painted with the
/// panel picture, which [`report_win_trade_route1`] lists the route's stops over. A left
/// click on the report then goes to the trade route click handler.
///
/// Panics where the original divides by nought: for a background tile of no width, or of
/// no height where a column of it fits.
pub fn report_win_trade_routes(
    game: &mut Game,
    host: &mut (impl Drawing + SystemControls + WindowSystem),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
) {
    let mut panel = Port::default();
    grport_ctor(&mut panel);
    report_win_trade_route2(game, host, controls, report);
    // The original first composes the route's number after label 0 and throws it away
    // without drawing it.
    let port = report.child.window.port;
    let area = report.child.frame.rect;
    draw_the_header(game, host, &port, &area);
    let heads_down = draw_the_column_heads(game, host, &port, &area);
    let header_box = Rect {
        left: HEADER_BOX_LEFT,
        top: heads_down.wrapping_sub(HEADER_BOX_ABOVE_THE_HEADS),
        right: rect_width_1058_bd2d(&area).wrapping_sub(HEADER_BOX_SHORT_OF_THE_RIGHT),
        bottom: HEADER_BOX_BOTTOM,
    };
    host.draw_raised_rect(&port, &header_box.offset_by(area.left, area.top));
    host.init_port(&mut panel, Some(&PANEL));
    paint_the_panel(game, host, &panel, &area);
    host.set_text_color(game.draw_color);
    draw_the_panels(host, &port, &panel, &area);
    grport_init_wh_1058_c064(host, &mut panel);
    msdo_all_tasks_1058_bc15(host);
    report_win_trade_route1(game, host, &port, &report.child.frame, PANELS_TOP);
    set_on_lclick_1058_bdb7(
        &mut report.child.window.table,
        REPORT_WIN_ON_TRADE_ROUTE_CLICK,
    );
    msdo_all_tasks_1058_bc15(host);
    host.dispose_port(&mut panel);
}

/// The route's name and its kind, each after its label; the values in a column right of
/// the name's label, whatever the kind's label's width.
fn draw_the_header(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    area: &Rect,
) {
    let font = &game.fonts.small;
    let labels_across = area.left.wrapping_add(HEADER_ACROSS);
    let name_label = labelled(game, ROUTE_NAME_LABEL);
    let mut down = area.top.wrapping_add(HEADER_DOWN);
    host.set_text_color(LABEL_COLOR);
    host.draw_text(port, font, &name_label, labels_across, down, LEFT_ALIGNED);
    let values_across = msget_text_length_1058_be29(host, font, &name_label)
        .wrapping_add(VALUE_GAP)
        .wrapping_add(area.left);
    host.set_text_color(VALUE_COLOR);
    let name = current_route_name(game);
    host.draw_text(port, font, &name, values_across, down, LEFT_ALIGNED);
    down = below_a_header_line(font, down);
    host.set_text_color(LABEL_COLOR);
    let kind_label = labelled(game, ROUTE_KIND_LABEL);
    host.draw_text(port, font, &kind_label, labels_across, down, LEFT_ALIGNED);
    host.set_text_color(VALUE_COLOR);
    let kind = route_label(game, route_kind_label(game));
    host.draw_text(port, font, kind, values_across, down, LEFT_ALIGNED);
}

/// Draws the heads of the columns of stops just above the panels, and gives how far down
/// the report their line is.
fn draw_the_column_heads(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    area: &Rect,
) -> i16 {
    let font = &game.fonts.small;
    let heads_down =
        PANELS_TOP.wrapping_sub(font_height_1058_be4f(font).wrapping_add(GAP_ABOVE_THE_PANELS));
    let destination_across =
        msget_text_length_1058_be29(host, font, WIDEST_STOP_NUMBER).wrapping_add(VALUE_GAP);
    let down = area
        .top
        .wrapping_add(heads_down)
        .wrapping_add(COLUMN_HEADS_LOWERED);
    host.set_text_color(COLUMN_HEAD_COLOR);
    for (label, across) in [
        (DESTINATION_LABEL, destination_across),
        (UNLOAD_CARGO_LABEL, UNLOAD_CARGO_ACROSS),
        (LOAD_CARGO_LABEL, LOAD_CARGO_ACROSS),
    ] {
        let head = route_label(game, label);
        host.draw_text(
            port,
            font,
            head,
            area.left.wrapping_add(across),
            down,
            LEFT_ALIGNED,
        );
    }
    heads_down
}

/// Paints the panel picture over the panel port, in as many columns and rows as whole
/// background tiles fit in the report.
// BUG(1995) B145: the count of copies is taken from the background tile's size, while the
// copies are of the panel picture and stepped by its size.
fn paint_the_panel(game: &Game, host: &mut impl Drawing, panel: &Port, area: &Rect) {
    let tile = &game.background_tile;
    let picture = &game.route_panel_sprite;
    let columns = whole_tiles(rect_width_1058_bd2d(area), sprite_width_1058_c203(tile));
    for column in 0..columns {
        let rows = whole_tiles(rect_height_1058_bd4c(area), sprite_height_1058_c24c(tile));
        for row in 0..rows {
            host.draw_sprite(
                picture,
                panel,
                sprite_width_1058_c203(picture).wrapping_mul(column),
                sprite_height_1058_c24c(picture).wrapping_mul(row),
            );
        }
    }
}

/// Copies the panel into each of the five rows of three panels, each framed first.
fn draw_the_panels(host: &mut impl Drawing, port: &Port, panel: &Port, area: &Rect) {
    let last_right = rect_width_1058_bd2d(area).wrapping_sub(LAST_PANEL_SHORT_OF_THE_RIGHT);
    let [first_left, second_left, third_left] = PANEL_LEFTS;
    let edges = [
        (first_left, second_left),
        (second_left, third_left),
        (third_left, last_right),
    ];
    for row in 0..PANEL_ROWS {
        let top = row.wrapping_mul(PANEL.bottom).wrapping_add(PANELS_TOP);
        for (left, right) in edges {
            let place = Rect {
                left,
                top,
                right,
                bottom: top.wrapping_add(PANEL.bottom),
            }
            .offset_by(area.left, area.top);
            host.frame_info_rect(
                port,
                &place,
                PANEL_FRAME_DEPTH,
                PANEL_FRAME_LIGHT,
                PANEL_FRAME_DARK,
            );
            host.copy_to_port(panel, port, &PANEL, &place);
        }
    }
}

fn below_a_header_line(font: &Font, down: i16) -> i16 {
    down.wrapping_add(font_height_1058_be4f(font))
        .wrapping_add(GAP_BELOW_A_HEADER_LINE)
}

/// A route label followed by a space, as the original builds it in a line of its own.
fn labelled(game: &Game, label: usize) -> Vec<u8> {
    let mut line = [0u8; LINE_BYTES];
    say_string(
        &mut line,
        &game.text_pool,
        game.data_words.route_labels[label],
    );
    space_string(&mut line);
    terminated_text(&line, 0, ROUTINE).to_vec()
}

fn route_label(game: &Game, label: usize) -> &[u8] {
    strings(&game.text_pool, game.data_words.route_labels[label])
}

fn current_route_name(game: &Game) -> Vec<u8> {
    let start = i32::from(game.current.route_record_position);
    table_text(&game.routes, start, ROUTINE)
}

fn route_kind_label(game: &Game) -> usize {
    let position = game
        .current
        .route_record_position
        .wrapping_add(BY_SEA_OFFSET);
    if table_byte(&game.routes, i32::from(position), ROUTINE) != 0 {
        BY_SEA_LABEL
    } else {
        BY_LAND_LABEL
    }
}

/// How many whole tiles `tile` long fit in `length`, as the original's 16-bit division
/// counts them.
///
/// Panics where that division would fault: by nought, or of the most negative length by
/// minus one.
fn whole_tiles(length: i16, tile: i16) -> i16 {
    length
        .checked_div(tile)
        .unwrap_or_else(|| panic!("{ROUTINE} divides {length} by a tile {tile} long"))
}

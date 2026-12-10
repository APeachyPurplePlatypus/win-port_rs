//! The reports of the advisers that the report window shows for a European power.

use crate::current::set_europe;
use crate::drawing::{port_width_1058_be8e, sprite_width_1058_c203, Port};
use crate::drawn_icons::{draw_icon_row, icon};
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::icon_row::IconRowPlace;
use crate::market::GOODS_KIND_COUNT;
use crate::nation::{Nation, CROSSES_NEEDED_OFFSET, CROSSES_OFFSET};
use crate::record::{field_position, table_byte, table_i16};
use crate::route::{
    dest_name, get_num_orders, get_order, set_route, StopOrders, STOP_COUNT_OFFSET,
};
use crate::screen_area::{rect_width_1058_bd2d, Rect};
use crate::text::{append_text, period_string, say_number, strings, terminated_text};
use crate::window_object::ChildWindow;

const MISC_RELIGIOUS_ADVISOR_REPORT: usize = 30;
const MISC_ECONOMIC_ADVISOR_REPORT: usize = 50;

const TITLE_COLOR: u8 = 10;
const TITLE_ACROSS: i16 = 320;
const TITLE_DOWN: i16 = 15;
const TITLE_CENTRED: i16 = 16;
const CROSS_PICTURE: i16 = 0x39;
const CROSSES_ACROSS: i16 = 20;
const CROSSES_DOWN: i16 = 50;
const CROSSES_RIGHT_MARGIN: i16 = 10;
const CROSSES_ROW_STYLE: i16 = 1;
const CHEAT_COUNT_COLOR: u8 = 15;
const CHEAT_COUNT_ALIGNMENT: i16 = 5;

/// The original's `ReportWin_ReportsReligious`: makes the power current and shows its
/// religious adviser's report: a row of crosses as long as the power needs for its next
/// immigrant, with those it has made marked out, and, while the cheat menu is shown, the
/// two counts in figures.
pub fn report_win_reports_religious(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    frame: &ChildWindow,
    nation: i16,
) {
    const ROUTINE: &str = "ReportWin_ReportsReligious";

    set_europe(game, nation);
    host.set_text_color(TITLE_COLOR);
    host.draw_text(
        port,
        &game.fonts.report,
        strings(
            &game.text_pool,
            game.misc_words[MISC_RELIGIOUS_ADVISOR_REPORT],
        ),
        frame.rect.left.wrapping_add(TITLE_ACROSS),
        frame.rect.top.wrapping_add(TITLE_DOWN),
        TITLE_CENTRED,
    );

    let crosses = current_nation_i16(game, CROSSES_OFFSET, ROUTINE);
    let crosses_needed = current_nation_i16(game, CROSSES_NEEDED_OFFSET, ROUTINE);
    let across = frame.rect.left.wrapping_add(CROSSES_ACROSS);
    let down = frame.rect.top.wrapping_add(CROSSES_DOWN);
    let span = rect_width_1058_bd2d(&frame.rect)
        .wrapping_sub(CROSSES_ACROSS)
        .wrapping_sub(CROSSES_RIGHT_MARGIN);
    let place = IconRowPlace {
        span,
        wider_span: 0,
        style: CROSSES_ROW_STYLE,
    };
    game.draw_labels = 1;
    draw_icon_row(
        game,
        host,
        port,
        CROSS_PICTURE,
        crosses_needed,
        crosses,
        (across, down),
        place,
        0,
    );

    if game.header.is_cheat_menu_shown() {
        let counts = format!("({crosses} of {crosses_needed})");
        host.set_text_color(CHEAT_COUNT_COLOR);
        host.draw_text(
            port,
            &game.fonts.report_small,
            counts.as_bytes(),
            across,
            down,
            CHEAT_COUNT_ALIGNMENT,
        );
    }
}

fn current_nation_i16(game: &Game, offset: usize, routine: &str) -> i16 {
    let position = field_position::<Nation>(game.current.nation, offset);
    table_i16(&game.nations, position, routine)
}

const STOP_LINE_BYTES: usize = 0x50;
const STOP_NAME_COLOR: u8 = 0xf9;
const STOP_NAME_ACROSS: i16 = 10;
const STOP_NAME_DOWN: i16 = 37;
const STOP_NAME_ALIGNMENT: i16 = 1;
const LOADED_GOODS_ACROSS: i16 = 231;
const UNLOADED_GOODS_ACROSS: i16 = 431;
const GOODS_DOWN: i16 = 27;
const GOODS_GAP: i16 = 6;
const STOP_ROW_HEIGHT: i16 = 75;
/// Where a stop's orders to unload start among its orders, after those to load.
const FIRST_UNLOAD_ORDER: i16 = 6;
const ICON_GOODS: i16 = 23;

/// The original's `ReportWin_TradeRoute1`: lists the stops of the current trade route, a
/// row each from `first_row_down`: the stop's number and name, the goods loaded there and
/// the goods unloaded there. The last stop listed becomes the current one.
pub fn report_win_trade_route1(
    game: &mut Game,
    drawing: &mut impl Drawing,
    port: &Port,
    frame: &ChildWindow,
    first_row_down: i16,
) {
    const ROUTINE: &str = "ReportWin_TradeRoute1";

    let stop_count = current_route_stop_count(game, ROUTINE);
    let mut row_down = first_row_down;
    for stop in 0..i16::from(stop_count) {
        set_route(game, stop);
        let mut line = [0u8; STOP_LINE_BYTES];
        say_number(&mut line, stop.wrapping_add(1));
        period_string(&mut line);
        append_text(&mut line, dest_name(game, stop), ROUTINE);
        drawing.set_text_color(STOP_NAME_COLOR);
        drawing.draw_text(
            port,
            &game.fonts.small,
            terminated_text(&line, 0, ROUTINE),
            frame.rect.left.wrapping_add(STOP_NAME_ACROSS),
            frame
                .rect
                .top
                .wrapping_add(row_down)
                .wrapping_add(STOP_NAME_DOWN),
            STOP_NAME_ALIGNMENT,
        );
        let goods_down = frame
            .rect
            .top
            .wrapping_add(row_down)
            .wrapping_add(GOODS_DOWN);
        let loaded = (StopOrders::LowHalf, 0, LOADED_GOODS_ACROSS);
        let unloaded = (
            StopOrders::HighHalf,
            FIRST_UNLOAD_ORDER,
            UNLOADED_GOODS_ACROSS,
        );
        for (orders, first_order, across) in [loaded, unloaded] {
            let goods_row = (across, goods_down);
            draw_ordered_goods(game, drawing, port, frame, orders, first_order, goods_row);
        }
        row_down = row_down.wrapping_add(STOP_ROW_HEIGHT);
    }
}

fn current_route_stop_count(game: &Game, routine: &str) -> u8 {
    let position = game
        .current
        .route_record_position
        .wrapping_add(STOP_COUNT_OFFSET);
    table_byte(&game.routes, i32::from(position), routine)
}

/// Draws the goods of one of the current stop's lists of orders side by side, each with
/// a gap on either side, starting `start` from the frame's left.
fn draw_ordered_goods(
    game: &Game,
    drawing: &mut impl Drawing,
    port: &Port,
    frame: &ChildWindow,
    orders: StopOrders,
    first_order: i16,
    (start, down): (i16, i16),
) {
    let mut across = start;
    for order in 0..get_num_orders(game, orders) {
        let goods = get_order(game, order.wrapping_add(first_order));
        if goods < 0 {
            continue;
        }
        let picture = icon(
            game,
            ICON_GOODS.wrapping_add(goods),
            "ReportWin_TradeRoute1",
        );
        let half_room = (sprite_width_1058_c203(picture) / 2).wrapping_add(GOODS_GAP);
        across = across.wrapping_add(half_room);
        drawing.draw_sprite(picture, port, frame.rect.left.wrapping_add(across), down);
        across = across.wrapping_add(half_room);
    }
}

const ECONOMY_COLOR: u8 = 0xf9;
const ECONOMY_TITLE_DOWN: i16 = 18;
const FIRST_GOODS_COLUMN_ACROSS: i16 = 150;
const GOODS_COLUMN_WIDTH: i16 = 30;
/// How far left of each column its rule is drawn.
const COLUMN_RULE_INSET: i16 = 3;
const COLUMN_RULE_TOP: i16 = 40;
const COLUMN_RULE_BOTTOM: i16 = 412;
const GOODS_PICTURE_INDENT: i16 = 13;
const GOODS_PICTURE_DOWN: i16 = 40;
const GOODS_PICTURE_SCALE: (i16, i16) = (7, 8);
const FULL_SCALE: (i16, i16) = (1, 1);
const ROW_RULES: i16 = 18;
const FIRST_ROW_RULE_DOWN: i16 = 72;
const ROW_HEIGHT: i16 = 20;
const ROW_RULE_LEFT: i16 = 2;
const ROW_RULE_RIGHT: i16 = 630;

/// The original's `ReportWin_EconReport3`: makes the power current and draws the grid of
/// the economic adviser's report: its title, a column for each kind of goods headed by
/// the goods' picture, and the rules between its rows.
pub fn report_win_econ_report3(
    game: &mut Game,
    drawing: &mut impl Drawing,
    port: &Port,
    frame: &ChildWindow,
    nation: i16,
) {
    set_europe(game, nation);
    drawing.set_text_color(ECONOMY_COLOR);
    drawing.draw_text(
        port,
        &game.fonts.report,
        strings(
            &game.text_pool,
            game.misc_words[MISC_ECONOMIC_ADVISOR_REPORT],
        ),
        port_width_1058_be8e(port) / 2,
        frame.rect.top.wrapping_add(ECONOMY_TITLE_DOWN),
        TITLE_CENTRED,
    );
    drawing.set_text_color(ECONOMY_COLOR);
    let mut column_across = FIRST_GOODS_COLUMN_ACROSS;
    draw_column_rule(drawing, port, frame, column_across);
    drawing.set_sprite_scale(GOODS_PICTURE_SCALE.0, GOODS_PICTURE_SCALE.1);
    for goods in 0..GOODS_KIND_COUNT as i16 {
        let picture = icon(
            game,
            ICON_GOODS.wrapping_add(goods),
            "ReportWin_EconReport3",
        );
        drawing.draw_sprite(
            picture,
            port,
            frame
                .rect
                .left
                .wrapping_add(column_across)
                .wrapping_add(GOODS_PICTURE_INDENT),
            frame.rect.top.wrapping_add(GOODS_PICTURE_DOWN),
        );
        column_across = column_across.wrapping_add(GOODS_COLUMN_WIDTH);
        draw_column_rule(drawing, port, frame, column_across);
    }
    drawing.set_sprite_scale(FULL_SCALE.0, FULL_SCALE.1);
    for row in 0..ROW_RULES {
        let down = frame
            .rect
            .top
            .wrapping_add(row.wrapping_mul(ROW_HEIGHT))
            .wrapping_add(FIRST_ROW_RULE_DOWN);
        let rule = Rect {
            left: frame.rect.left.wrapping_add(ROW_RULE_LEFT),
            top: down,
            right: frame.rect.left.wrapping_add(ROW_RULE_RIGHT),
            bottom: down,
        };
        drawing.draw_line(port, &rule);
    }
}

fn draw_column_rule(
    drawing: &mut impl Drawing,
    port: &Port,
    frame: &ChildWindow,
    column_across: i16,
) {
    let across = frame
        .rect
        .left
        .wrapping_add(column_across)
        .wrapping_sub(COLUMN_RULE_INSET);
    let rule = Rect {
        left: across,
        top: frame.rect.top.wrapping_add(COLUMN_RULE_TOP),
        right: across,
        bottom: frame.rect.top.wrapping_add(COLUMN_RULE_BOTTOM),
    };
    drawing.draw_line(port, &rule);
}

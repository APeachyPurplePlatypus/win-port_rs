//! The colony screen's panel of what the colony is building: the hammers put in, the
//! item's name, and the tools it needs.

use crate::arithmetic::min_int_1010_e5d0;
use crate::colony::{Colony, CONSTRUCTION_ITEM_OFFSET, HAMMERS_OFFSET, STOCK_OFFSET};
use crate::colony_facts::{get_production_cost, get_production_name};
use crate::current::set_colony;
use crate::drawing::{sprite_height_1010_e681, sprite_width_1010_e60f, Port};
use crate::drawn_icons::draw_icon_row;
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::icon_row::IconRowPlace;
use crate::record::{field_position, table_byte, table_i16};
use crate::screen_area::Rect;
use crate::screen_windows::ColonyWindow;
use crate::text::{
    append_text, close_string, open_string, say_number, say_string, space_string, terminated_text,
    TERMINATOR,
};

const ROUTINE: &str = "ColonyWin_DrawProduction";

const HAMMERS_PICTURE: i16 = 0x37;
/// The room across the panel that a row of hammers is fitted to.
const HAMMER_ROOM: i16 = 0xb9;
const MOST_HAMMER_ROWS: i16 = 4;
const HAMMER_ROWS_ACROSS: i16 = 0x1ad;
const FIRST_HAMMER_ROW_DOWN: i16 = 0x134;
const HAMMER_ROW_SPAN: i16 = 0xae;
const HAMMER_ROW_STYLE: i16 = 1;

const NAME_COLOR: u8 = 0x39;
const WORDS_ACROSS: i16 = 0x1fb;
const NAME_DOWN: i16 = 0x11a;
const TOOLS_DOWN: i16 = 0x175;
const LEFT_ALIGNED: i16 = 0;

const MISC_REQUIRES: usize = 43;
const TOOLS: usize = 14;
const STOCK_BYTES: usize = 2;
const LINE_BYTES: usize = 0x50;

/// How the hammers an item costs are laid out in rows.
struct HammerRows {
    rows: i16,
    per_row: i16,
    /// How far down each row is from the one above, half a hammer's height so that the
    /// rows overlap.
    row_step: i16,
}

/// The hammers fill as many rows as fit across the panel, at most four; an item that
/// would need more has its hammers spread over four rows instead.
///
/// Panics where the hammer's picture is so wide, or of so negative a width, that the
/// original divides by nought (or past 16 bits) and stops.
fn lay_out_hammer_rows(game: &Game, cost: i16) -> HammerRows {
    let hammer = &game.icon_sprites[HAMMERS_PICTURE as usize];
    let hammer_width = sprite_width_1010_e60f(hammer);
    let hammer_height = sprite_height_1010_e681(hammer);
    let fitting = divide(HAMMER_ROOM, hammer_width.wrapping_add(1), hammer_width);
    let last_hammer = cost.wrapping_sub(1);
    let mut rows = divide(last_hammer, fitting, hammer_width).wrapping_add(1);
    let mut per_row = fitting;
    if rows > MOST_HAMMER_ROWS {
        rows = MOST_HAMMER_ROWS;
        per_row = (last_hammer / rows).wrapping_add(1);
    }
    HammerRows {
        rows,
        per_row,
        row_step: hammer_height >> 1,
    }
}

fn divide(dividend: i16, divisor: i16, hammer_width: i16) -> i16 {
    dividend.checked_div(divisor).unwrap_or_else(|| {
        panic!("{ROUTINE} divides {dividend} by {divisor} for a hammer {hammer_width} wide")
    })
}

fn draw_hammer_rows(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    frame: &Rect,
    layout: &HammerRows,
    hammers_put_in: i16,
) {
    let place = IconRowPlace {
        span: HAMMER_ROW_SPAN,
        wider_span: 0,
        style: HAMMER_ROW_STYLE,
    };
    let across = frame.left.wrapping_add(HAMMER_ROWS_ACROSS);
    let mut down = FIRST_HAMMER_ROW_DOWN;
    let mut hammers_left = hammers_put_in;
    for _ in 0..layout.rows {
        let filled = min_int_1010_e5d0(hammers_left, layout.per_row);
        let start = (across, frame.top.wrapping_add(down));
        draw_icon_row(
            game,
            host,
            port,
            HAMMERS_PICTURE,
            layout.per_row,
            filled,
            start,
            place,
            0,
        );
        hammers_left = hammers_left.wrapping_sub(filled);
        down = down.wrapping_add(layout.row_step);
    }
}

fn write_words(
    drawing: &mut impl Drawing,
    game: &Game,
    port: &Port,
    frame: &Rect,
    line: &[u8],
    down: i16,
) {
    drawing.draw_text(
        port,
        &game.fonts.report_small,
        terminated_text(line, 0, ROUTINE),
        frame.left.wrapping_add(WORDS_ACROSS),
        frame.top.wrapping_add(down),
        LEFT_ALIGNED,
    );
}

/// "(requires N tools)", in the highlight colour when the colony has fewer tools than
/// that.
fn write_tools_needed(
    drawing: &mut impl Drawing,
    game: &Game,
    port: &Port,
    frame: &Rect,
    colony: i16,
    tools: i16,
) {
    let mut line = [TERMINATOR; LINE_BYTES];
    open_string(&mut line);
    say_string(&mut line, &game.text_pool, game.misc_words[MISC_REQUIRES]);
    space_string(&mut line);
    say_number(&mut line, tools);
    space_string(&mut line);
    say_string(&mut line, &game.text_pool, game.goods_name_words[TOOLS]);
    close_string(&mut line);
    let tools_stock = field_position::<Colony>(colony, STOCK_OFFSET + TOOLS * STOCK_BYTES);
    let has_too_few_tools = table_i16(&game.colonies, tools_stock, ROUTINE) < tools;
    let color = if has_too_few_tools {
        game.text_color
    } else {
        game.draw_color
    };
    drawing.set_text_color(color);
    write_words(drawing, game, port, frame, &line, TOOLS_DOWN);
}

/// The original's `ColonyWin_DrawProduction`: draws the colony screen's panel of what the
/// screen's colony is building: rows of hammers with those put in filled, the item's name,
/// and the tools it needs if any. The screen's colony becomes the current one.
pub fn colony_win_draw_production(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    frame: &Rect,
    window: &ColonyWindow,
) {
    set_colony(game, window.colony);
    let colony = window.colony;
    let item_position = field_position::<Colony>(colony, CONSTRUCTION_ITEM_OFFSET);
    let item = i16::from(table_byte(&game.colonies, item_position, ROUTINE) as i8);
    let cost = get_production_cost(game, item);
    let layout = lay_out_hammer_rows(game, cost.hammers);
    let hammers_position = field_position::<Colony>(colony, HAMMERS_OFFSET);
    let hammers_put_in = table_i16(&game.colonies, hammers_position, ROUTINE);
    draw_hammer_rows(game, host, port, frame, &layout, hammers_put_in);
    host.reset_clip(port);

    let mut line = [TERMINATOR; LINE_BYTES];
    append_text(&mut line, get_production_name(game, item), ROUTINE);
    host.set_text_color(NAME_COLOR);
    write_words(host, game, port, frame, &line, NAME_DOWN);
    if cost.tools != 0 {
        write_tools_needed(host, game, port, frame, colony, cost.tools);
    }
}

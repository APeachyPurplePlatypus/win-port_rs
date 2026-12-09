//! The colony screen's three rows of what the colony makes this turn.

use crate::arithmetic::max_int_1010_e632;
use crate::cash_flow::TALLIED_GOODS_COUNT;
use crate::current::set_colony;
use crate::drawing::Port;
use crate::drawn_icons::draw_multi_icon_row;
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::production_row::{add_multi_icon, reset_multi_icon};
use crate::screen_area::Rect;
use crate::screen_windows::ColonyWindow;

const ROWS_ACROSS: i16 = 0x1b0;
const FIRST_ROW_DOWN: i16 = 0x114;
const ROW_STEP: i16 = 0x20;
const ROW_WIDTH: i16 = 0xb0;
const GOODS_ROW_GAP: i16 = 2;
const BUILDING_ROW_GAP: i16 = 4;

const FIRST_GOODS_PICTURE: i16 = 0x17;
const LUMBER_PICTURE: i16 = 0x1c;
const HAMMERS_PICTURE: i16 = 0x37;
/// Added to a picture for a stack of what the colony is short of.
const SHORT_OF: i16 = i16::MIN;

const FOOD: usize = 0;
const LUMBER: usize = 5;
const FIRST_MADE_GOODS: usize = 8;
const GOODS_KIND_COUNT: usize = 16;
const HAMMERS: usize = 16;

fn goods_picture(goods: usize) -> i16 {
    FIRST_GOODS_PICTURE + goods as i16
}

/// The goods the land gives, but for food and lumber: what is made and what comes out of
/// the stock together, the part out of the stock marked.
fn fill_row_of_raw_goods(game: &mut Game) {
    reset_multi_icon(&mut game.production_row);
    for goods in (FOOD..FIRST_MADE_GOODS).filter(|goods| *goods != FOOD && *goods != LUMBER) {
        let made = game.cash_flow.production[goods];
        if made == 0 {
            continue;
        }
        let from_stock = game.cash_flow.deficit[goods];
        add_multi_icon(
            &mut game.production_row,
            goods_picture(goods),
            made.wrapping_add(from_stock),
            from_stock,
        );
    }
}

/// How much of what a kind of goods is made from goes unmet.
fn shortfall_of_input(game: &Game, goods: usize) -> i16 {
    let input = game.goods_input[goods];
    if input < 0 {
        return 0;
    }
    assert!(
        (input as usize) < TALLIED_GOODS_COUNT,
        "ColonyWin_DrawMakeList reads the shortfall of goods {input}, past the {TALLIED_GOODS_COUNT} tallied"
    );
    game.cash_flow.shortfall[input as usize]
}

/// The goods made in buildings, each with what its building could not make for want of
/// what it is made from marked.
fn fill_row_of_made_goods(game: &mut Game) {
    reset_multi_icon(&mut game.production_row);
    for goods in FIRST_MADE_GOODS..GOODS_KIND_COUNT {
        let made = game.cash_flow.production[goods];
        let unmet = shortfall_of_input(game, goods);
        if made != 0 || unmet != 0 {
            add_multi_icon(
                &mut game.production_row,
                goods_picture(goods),
                max_int_1010_e632(made, unmet),
                unmet,
            );
        }
    }
}

/// The lumber cut, the part of it the carpenters use first, and the hammers they make
/// with it; then the hammers they could not make for want of lumber.
fn fill_row_of_lumber_and_hammers(game: &mut Game) {
    let lumber_cut = game.cash_flow.production[LUMBER];
    let lumber_used = game.cash_flow.consumption[LUMBER];
    let lumber_from_stock = game.cash_flow.deficit[LUMBER];
    let hammers_unmade = game.cash_flow.shortfall[LUMBER];
    let hammers_made = game.cash_flow.production[HAMMERS].wrapping_sub(hammers_unmade);
    let row = &mut game.production_row;

    reset_multi_icon(row);
    if lumber_cut as u16 > lumber_used as u16 {
        if lumber_used != 0 {
            add_multi_icon(row, LUMBER_PICTURE, lumber_used, 0);
        }
        add_multi_icon(row, LUMBER_PICTURE, lumber_cut.wrapping_sub(lumber_used), 0);
    } else {
        if lumber_cut != 0 {
            add_multi_icon(row, LUMBER_PICTURE, lumber_cut, 0);
        }
        if lumber_from_stock != 0 {
            add_multi_icon(row, LUMBER_PICTURE | SHORT_OF, lumber_from_stock, 0);
        }
    }
    if hammers_made != 0 {
        add_multi_icon(row, HAMMERS_PICTURE, hammers_made, 0);
    }
    if hammers_unmade != 0 {
        add_multi_icon(row, HAMMERS_PICTURE | SHORT_OF, hammers_unmade, 0);
    }
}

/// The original's `ColonyWin_DrawMakeList`: draws the colony screen's three rows of what
/// the colony makes this turn, from the tallies of its turn: the goods its land gives,
/// the goods its buildings make, and its lumber and hammers. The screen's colony becomes
/// the current one. Counts are written over the stacks where the player asked for them.
///
/// Panics where a kind of goods is made from one past the kinds that are tallied, whose
/// shortfall the original reads from what follows the tally.
pub fn colony_win_draw_make_list(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    frame: &Rect,
    window: &ColonyWindow,
) {
    set_colony(game, window.colony);
    game.draw_labels = i16::from(game.show_icon_counts);
    let across = frame.left.wrapping_add(ROWS_ACROSS);
    let row_down = |row: i16| frame.top.wrapping_add(FIRST_ROW_DOWN + row * ROW_STEP);

    fill_row_of_raw_goods(game);
    draw_multi_icon_row(
        game,
        host,
        port,
        across,
        row_down(0),
        ROW_WIDTH,
        GOODS_ROW_GAP,
    );
    fill_row_of_made_goods(game);
    draw_multi_icon_row(
        game,
        host,
        port,
        across,
        row_down(1),
        ROW_WIDTH,
        GOODS_ROW_GAP,
    );
    fill_row_of_lumber_and_hammers(game);
    draw_multi_icon_row(
        game,
        host,
        port,
        across,
        row_down(2),
        ROW_WIDTH,
        BUILDING_ROW_GAP,
    );
    game.draw_labels = 0;
}

//! The label the Europe screen shows over the market's goods the mouse points at: their name
//! and what Europe pays and asks for them, or that they are boycotted.

use crate::arithmetic::minimax;
use crate::control_chain::Controls;
use crate::current::boycott;
use crate::desktop_backdrop::GAME_PALETTE_AT;
use crate::drawing::{port_height_1048_d7c5, port_width_1048_d4f6};
use crate::europe_ships::EuropeView;
use crate::event_table::{set_on_keydown_1048_dceb, Handler};
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::market::{europe_ask_price, europe_bid_price};
use crate::screen_area::ScreenBox;
use crate::screen_labels::europe_remove_label;
use crate::text::{
    close_string, comma_string, open_string, say_number, say_string, space_string, terminated_text,
};
use crate::window_making::{game_win_init, GameWindowParts};
use crate::window_making_copies::game_win_ctor_1048_dc74;
use crate::window_object::WindowMaking;
use crate::window_ref::{Screen, WindowRef};
use crate::window_system::{
    copy_all_to_screen_1048_dd24, msget_text_length_1048_dc4e, show_window_1048_dd42,
};

const ROUTINE: &str = "europe_label_cargo";

/// Where the port keeps the label's window object, which the original makes with `new` on
/// its heap: a segment far above those of the original's own data.
pub const EUROPE_LABEL_OBJECT: WindowRef = WindowRef(0x8500_0000);

/// The original's `LabelKeyProc`, which the label hands the keys pressed over it.
pub const LABEL_KEY_PROC: Handler = Handler(0x1048_3d21);

/// The colony option that turns off the labels on cargo and terrain.
const NO_CARGO_AND_TERRAIN_LABELS: i16 = 0x0001;

const MISC_ASKING: usize = 124;
const MISC_BIDDING: usize = 125;
const MISC_BOYCOTT: usize = 131;

const LABEL_TEXT_BYTES: usize = 0x50;

/// The market's columns, one for each kind of goods, and the middle of the first.
const MARKET_COLUMN_WIDTH: i16 = 0x26;
const FIRST_COLUMN_MIDDLE: i16 = 0x14;
/// The label is this much wider than its text, which the original measures one short.
const LABEL_MARGIN: i16 = 2;
const TEXT_MEASURED_SHORT: i16 = 1;
const LABEL_HEIGHT: i16 = 0x12;
const LABEL_ABOVE_THE_BOTTOM: i16 = 0x14;
/// Where the label's right edge may reach, from the left of the Europe screen.
const LABELS_RIGHT_LIMIT: i16 = 0x262;
const LABEL_STYLE: i16 = 0x201;
const LABEL_BACKGROUND: i16 = 0;
const LABEL_TEXT_COLOR: u8 = 0xff;
const TEXT_CENTRED: i16 = 0;

/// The original's `europe_label_cargo`: takes down the Europe screen's label, then, unless
/// the colony options turn such labels off, shows one over the market's column for the
/// goods, naming them and the prices Europe pays and asks for them, or that the current
/// power boycotts them.
pub fn europe_label_cargo(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    controls: &Controls,
    europe: &EuropeView,
    europe_screen: &Screen,
    goods: i16,
) {
    europe_remove_label(game, host);
    if game.header.colony_options() & NO_CARGO_AND_TERRAIN_LABELS != 0 {
        return;
    }
    game.europe_labelled = goods;
    let line = label_line(game, goods);
    let text = terminated_text(&line, 0, ROUTINE);
    let place = label_place(game, host, europe, text, goods);
    let mut label = GameWindowParts::default();
    game_win_ctor_1048_dc74(&mut label);
    let making = WindowMaking {
        title: b"",
        style: LABEL_STYLE,
        place,
    };
    game_win_init(
        host,
        &mut label,
        EUROPE_LABEL_OBJECT,
        &making,
        GAME_PALETTE_AT,
        &game.game_palette,
        europe_screen,
    );
    draw_label(game, host, &mut label, text);
    show_window_1048_dd42(host, controls, &label.screen, &label.dialog);
    game.europe_label = Some(label);
}

/// "Name (Bidding 3, Asking 5)", or "Name (Boycott)" for goods the current power boycotts.
fn label_line(game: &Game, goods: i16) -> [u8; LABEL_TEXT_BYTES] {
    let pool = &game.text_pool;
    let words = &game.misc_words;
    let mut line = [0; LABEL_TEXT_BYTES];
    say_string(&mut line, pool, goods_name_word(game, goods));
    space_string(&mut line);
    open_string(&mut line);
    if boycott(game, goods) {
        say_string(&mut line, pool, words[MISC_BOYCOTT]);
    } else {
        say_string(&mut line, pool, words[MISC_BIDDING]);
        space_string(&mut line);
        say_number(&mut line, europe_bid_price(game, goods));
        comma_string(&mut line);
        say_string(&mut line, pool, words[MISC_ASKING]);
        space_string(&mut line);
        say_number(&mut line, europe_ask_price(game, goods));
    }
    close_string(&mut line);
    line
}

fn goods_name_word(game: &Game, goods: i16) -> i16 {
    usize::try_from(goods)
        .ok()
        .and_then(|kind| game.goods_name_words.get(kind).copied())
        .unwrap_or_else(|| panic!("{ROUTINE} is given goods {goods}, which have no name"))
}

/// Centred over the goods' column of the market and kept within the screen's width, a
/// little above the bottom of the Europe screen.
fn label_place(
    game: &Game,
    system: &mut impl WindowSystem,
    europe: &EuropeView,
    text: &[u8],
    goods: i16,
) -> ScreenBox {
    let column_middle = goods
        .wrapping_mul(MARKET_COLUMN_WIDTH)
        .wrapping_add(FIRST_COLUMN_MIDDLE);
    let text_width = msget_text_length_1048_dc4e(system, &game.fonts.number, text)
        .wrapping_sub(TEXT_MEASURED_SHORT);
    let width = text_width.wrapping_add(LABEL_MARGIN);
    let left_in_screen = column_middle.wrapping_sub(width >> 1);
    let top = port_height_1048_d7c5(europe.port).wrapping_sub(LABEL_ABOVE_THE_BOTTOM);
    let rightmost_left = LABELS_RIGHT_LIMIT.wrapping_sub(width);
    let left = minimax(left_in_screen, 0, rightmost_left).wrapping_add(europe.frame.left);
    ScreenBox {
        x: left,
        y: top,
        width,
        height: LABEL_HEIGHT,
    }
}

/// The text in the middle of the label, on black, in the game's colours; keys pressed over
/// the label go to the Europe screen.
fn draw_label(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    label: &mut GameWindowParts,
    text: &[u8],
) {
    host.sync_port_colors(&mut label.port, GAME_PALETTE_AT);
    host.fill_port(&label.port, LABEL_BACKGROUND);
    set_on_keydown_1048_dceb(&mut label.table, LABEL_KEY_PROC);
    host.set_text_color(LABEL_TEXT_COLOR);
    host.draw_text(
        &label.port,
        &game.fonts.number,
        text,
        port_width_1048_d4f6(&label.port) / 2,
        port_height_1048_d7c5(&label.port) / 2,
        TEXT_CENTRED,
    );
    copy_all_to_screen_1048_dd24(host, &label.port, &label.screen);
}

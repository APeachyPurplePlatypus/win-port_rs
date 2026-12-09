//! The goods the windows draw: Europe's market with its prices, and a line of the
//! encyclopedia about one kind of goods.

use crate::colonist::{Specialty, EXPERT_NAME_OFFSET};
use crate::current::{boycott, set_europe};
use crate::drawing::{Port, Sprite};
use crate::game::{Game, GOODS_NAME_WORD_COUNT};
use crate::host::{Drawing, WindowSystem};
use crate::market::{europe_ask_price, europe_bid_price, GOODS_KIND_COUNT};
use crate::record::{field_position, table_i16};
use crate::screen_area::Rect;
use crate::screen_windows::{europe_win_update_europe, EuropeWindow, ScreenPicture};
use crate::text::{
    append_text, close_string, open_string, say_string, space_string, terminated_text,
    write_decimal, LONGEST_NUMBER_BYTES, TERMINATOR,
};
use crate::window_object::ChildWindow;
use crate::window_ref::Screen;
use crate::window_system::copy_rect_to_screen;

const ICON_GOODS: i16 = 23;
const ICON_BOYCOTT: usize = 56;
const ICON_FISH: i16 = 58;
const ICON_EXPERT: i16 = 82;

const CIGARS: i16 = 10;
const MUSKETS: i16 = 15;

const LEFT_ALIGNED: i16 = 0;
const BLACK: u8 = 0;
const WHITE: u8 = 0xff;
const LINE_BYTES: usize = 0x50;

fn icon<'a>(game: &'a Game, picture: i16, routine: &str) -> &'a Sprite {
    usize::try_from(picture)
        .ok()
        .and_then(|picture| game.icon_sprites.get(picture))
        .unwrap_or_else(|| panic!("{routine} draws picture {picture} of the row pictures"))
}

const MARKET_STRIP_TOP: i16 = 0x196;
const MARKET_STRIP_BOTTOM: i16 = 0x1c9;
const MARKET_WIDTH: i16 = 0x262;
const MARKET_PICTURE_TOP: i16 = 0x198;
const MARKET_PICTURE_HEIGHT: i16 = 0x31;
const MARKET_FIRST_GOODS_ACROSS: i16 = 0x14;
const MARKET_GOODS_DOWN: i16 = 0x199;
const MARKET_GOODS_APART: i16 = 0x26;
const MARKET_PRICES_BELOW: i16 = 0x24;
const UNSCALED_GOODS_RAISED: i16 = 2;
const MARKET_SCALE: (i16, i16) = (7, 8);
const FULL_SIZE: (i16, i16) = (1, 1);

/// Room for two prices and the stroke between them.
const PRICES_BYTES: usize = 0x50;

/// The original's `EuropeWin_DrawMarket`: draws the strip of the Europe screen that shows
/// each kind of goods over the prices Europe pays and asks for it, with a mark on the
/// kinds the screen's power boycotts, and shows the strip at once where that is asked for.
/// The screen's power becomes the current one.
///
/// The pictures of cigars and muskets are drawn at their full size, a little higher; the
/// others at seven eighths.
pub fn europe_win_draw_market(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    europe_screen: &ScreenPicture,
    screen: &Screen,
    window: &EuropeWindow,
    is_shown_at_once: bool,
) {
    const ROUTINE: &str = "EuropeWin_DrawMarket";

    set_europe(game, window.nation);
    europe_win_update_europe(
        host,
        europe_screen,
        0,
        MARKET_PICTURE_TOP,
        MARKET_WIDTH,
        MARKET_PICTURE_HEIGHT,
    );
    let port = europe_screen.window_port;
    let frame = europe_screen.shown_at;
    let down = frame.top.wrapping_add(MARKET_GOODS_DOWN);
    let mut across = frame.left.wrapping_add(MARKET_FIRST_GOODS_ACROSS);
    host.set_sprite_scale(MARKET_SCALE.0, MARKET_SCALE.1);
    for goods in 0..GOODS_KIND_COUNT as i16 {
        let picture = icon(game, ICON_GOODS + goods, ROUTINE);
        if goods == CIGARS || goods == MUSKETS {
            host.set_sprite_scale(FULL_SIZE.0, FULL_SIZE.1);
            host.draw_sprite(
                picture,
                port,
                across,
                down.wrapping_sub(UNSCALED_GOODS_RAISED),
            );
            host.set_sprite_scale(MARKET_SCALE.0, MARKET_SCALE.1);
        } else {
            host.draw_sprite(picture, port, across, down);
        }

        let mut prices = [TERMINATOR; PRICES_BYTES];
        let mut number_bytes = [0; LONGEST_NUMBER_BYTES];
        let paid = write_decimal(i32::from(europe_bid_price(game, goods)), &mut number_bytes);
        append_text(&mut prices, paid, ROUTINE);
        append_text(&mut prices, b"/", ROUTINE);
        let asked = write_decimal(i32::from(europe_ask_price(game, goods)), &mut number_bytes);
        append_text(&mut prices, asked, ROUTINE);
        host.set_text_color(BLACK);
        host.draw_text(
            port,
            &game.fonts.tiny,
            terminated_text(&prices, 0, ROUTINE),
            across,
            down.wrapping_add(MARKET_PRICES_BELOW),
            LEFT_ALIGNED,
        );

        if boycott(game, goods) {
            host.draw_sprite(&game.icon_sprites[ICON_BOYCOTT], port, across, down);
        }
        across = across.wrapping_add(MARKET_GOODS_APART);
    }
    if is_shown_at_once {
        let strip = Rect {
            left: frame.left,
            top: frame.top.wrapping_add(MARKET_STRIP_TOP),
            right: frame.left.wrapping_add(MARKET_WIDTH),
            bottom: frame.top.wrapping_add(MARKET_STRIP_BOTTOM),
        };
        copy_rect_to_screen(host, port, screen, Some(&strip));
    }
    host.set_sprite_scale(FULL_SIZE.0, FULL_SIZE.1);
}

const MISC_FISH: usize = 177;
const MISC_WITH: usize = 178;
const FISHERMAN: i16 = 8;

const CARGO_LINE_SCALE: (i16, i16) = (3, 4);
const CARGO_LINE_INSET: i16 = 10;
const CARGO_PICTURES_RAISED: i16 = 5;
const CARGO_PICTURE_APART: i16 = 0x20;
const CARGO_STACK_SIZE: i16 = 6;
const CARGO_STACK_APART: i16 = 4;
const CARGO_NAME_AFTER_STACK: i16 = 0xc;
const CARGO_NAME_LOWERED: i16 = 4;
const CARGO_NAME_ALIGNMENT: i16 = 1;

/// The stored text that names a kind of goods. A number below nought is the line about
/// fish, which are no kind of goods.
fn cargo_line_name(game: &Game, goods: i16) -> i16 {
    if goods < 0 {
        return game.misc_words[MISC_FISH];
    }
    match game.goods_name_words.get(goods as usize) {
        Some(&name) => name,
        None => panic!(
            "PediaWin_CargoLine is asked for goods {goods} of the {GOODS_NAME_WORD_COUNT} \
             that have names"
        ),
    }
}

/// The original's `PediaWin_CargoLine`: draws one line of the encyclopedia's entry on
/// cargo, `down` from the top of the window's frame: the expert who makes the goods, if
/// one is given, the goods once and then in a stack, and after them the goods' name with
/// the expert's name in parentheses.
///
/// A number of goods below nought asks for the line about fish, whose expert is always
/// the fisherman.
pub fn pedia_win_cargo_line(
    game: &Game,
    drawing: &mut impl Drawing,
    port: &Port,
    frame: &ChildWindow,
    goods: i16,
    specialty: i16,
    down: i16,
) {
    const ROUTINE: &str = "PediaWin_CargoLine";

    let is_about_fish = goods < 0;
    let name = cargo_line_name(game, goods);
    let (goods_picture, specialty) = if is_about_fish {
        (ICON_FISH, FISHERMAN)
    } else {
        (ICON_GOODS.wrapping_add(goods), specialty)
    };
    let has_expert = specialty >= 0;
    let pictures_down = frame
        .rect
        .top
        .wrapping_add(down)
        .wrapping_sub(CARGO_PICTURES_RAISED);
    let mut across = CARGO_LINE_INSET;

    drawing.set_sprite_scale(CARGO_LINE_SCALE.0, CARGO_LINE_SCALE.1);
    if has_expert {
        drawing.draw_sprite(
            icon(game, ICON_EXPERT.wrapping_add(specialty), ROUTINE),
            port,
            frame.rect.left.wrapping_add(across),
            pictures_down,
        );
        across += CARGO_PICTURE_APART;
    }
    let goods_sprite = icon(game, goods_picture, ROUTINE);
    drawing.draw_sprite(
        goods_sprite,
        port,
        frame.rect.left.wrapping_add(across),
        pictures_down,
    );
    across += CARGO_PICTURE_APART;
    for _ in 0..CARGO_STACK_SIZE {
        drawing.draw_sprite(
            goods_sprite,
            port,
            frame.rect.left.wrapping_add(across),
            pictures_down,
        );
        across += CARGO_STACK_APART;
    }
    across += CARGO_NAME_AFTER_STACK;

    let mut line = [TERMINATOR; LINE_BYTES];
    say_string(&mut line, &game.text_pool, name);
    if has_expert {
        let expert_name_position = field_position::<Specialty>(specialty, EXPERT_NAME_OFFSET);
        let expert_name = table_i16(&game.specialties, expert_name_position, ROUTINE);
        space_string(&mut line);
        open_string(&mut line);
        say_string(&mut line, &game.text_pool, game.misc_words[MISC_WITH]);
        space_string(&mut line);
        say_string(&mut line, &game.text_pool, expert_name);
        close_string(&mut line);
    }
    drawing.set_text_color(WHITE);
    drawing.draw_text(
        port,
        &game.fonts.heading,
        terminated_text(&line, 0, ROUTINE),
        frame.rect.left.wrapping_add(across),
        frame
            .rect
            .top
            .wrapping_add(down)
            .wrapping_add(CARGO_NAME_LOWERED),
        CARGO_NAME_ALIGNMENT,
    );
    drawing.set_sprite_scale(1, 1);
}

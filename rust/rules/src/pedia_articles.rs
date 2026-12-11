//! The encyclopedia's articles: the chosen entry's heading, and its article's text below it.

use crate::control_look::{set_wrap_font, HEADING_FONT_AT, NUMBER_FONT_AT};
use crate::drawing::{font_height_1060_695e, port_width_1060_6886, Port};
use crate::drawn_goods::pedia_win_cargo_line;
use crate::fancy_text::draw_text_resource;
use crate::far_pointer::FarPointer;
use crate::fathers::{self, Father};
use crate::game::{Game, GOODS_NAME_WORD_COUNT};
use crate::host::{Drawing, Resources, WindowSystem};
use crate::pedia_entries::{pedia_win_current_entry, PediaEntries};
use crate::record::{field_position, table_i16};
use crate::screen_area::Rect;
use crate::text::{
    append_text, close_string, colon_string, open_string, say_number, say_string, terminated_text,
};
use crate::text_reader::text_search;
use crate::window_object::ChildWindow;

/// The scale pictures are drawn at, before and after an article: their own size.
const FULL_SIZE: (i16, i16) = (1, 1);
const LINE_BYTES: usize = 0x50;
const HEADING_TOP: i16 = 10;
const HEADING_COLOR: u8 = 12;
const HEADING_ALIGNMENT: i16 = 0;
const GAP_BELOW_THE_HEADING: i16 = 2;
/// How far inside the window's left and right edges the article's text stays.
const ARTICLE_MARGIN_ACROSS: i16 = 10;
/// The text of the encyclopedia's words, and the lines of it that say what kind of entry
/// an article is about.
const PEDIA_WORDS: &[u8] = b"PEDIA";
const CARGO_LINE: i16 = 0;
const FOUNDING_FATHER_LINE: i16 = 5;

const FATHER_GAP_ABOVE_THE_ARTICLE: i16 = 12;
const FATHER_ARTICLE_MARGIN_BELOW: i16 = 5;
/// The name of each father's article is this and the father's number.
const FATHER_ARTICLE_PREFIX: &[u8] = b"FATHER";

const CARGO_GAP_ABOVE_THE_LINES: i16 = 12;
const CARGO_LINE_HEIGHT: i16 = 23;
const CARGO_GAP_BELOW_THE_LINES: i16 = 10;
const CARGO_ARTICLE_MARGIN_BELOW: i16 = 20;
/// The name of each kind of goods' article is this and the goods' number.
const CARGO_ARTICLE_PREFIX: &[u8] = b"CARGO";

const FOOD: i16 = 0;
const ORE: i16 = 6;
const SILVER: i16 = 7;
const HORSES: i16 = 8;
const TRADE_GOODS: i16 = 13;
const TOOLS: i16 = 14;
const MUSKETS: i16 = 15;
/// The raw goods are numbered below this, and each is made into the goods this much
/// above it.
const MADE_FROM_RAW: i16 = 8;
/// What a line of the cargo article names for its goods or its expert where it has none.
const NOTHING: i16 = -1;

/// The original's `PediaWin_DoFathersArticle`: for the chosen entry, a founding father,
/// writes the father's name and what the encyclopedia's words call a founding father, in
/// parentheses, from the middle of the window's top, and the father's article below it.
/// Nothing is written where no entry is chosen.
///
/// Panics for an entry past the table of fathers, and for a heading or an article's name
/// that does not fit the 80 bytes the original writes it in.
pub fn pedia_win_do_fathers_article(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + Resources),
    port: &Port,
    frame: &ChildWindow,
    entries: &mut PediaEntries,
) {
    const ROUTINE: &str = "PediaWin_DoFathersArticle";
    let (numerator, denominator) = FULL_SIZE;
    host.set_sprite_scale(numerator, denominator);
    let Some(chosen) = pedia_win_current_entry(entries) else {
        return;
    };
    let father = entries.entry(chosen).index;
    let name = table_i16(
        &game.fathers,
        field_position::<Father>(father, fathers::NAME_OFFSET),
        ROUTINE,
    );
    let heading_bottom =
        write_heading(game, host, port, frame, name, FOUNDING_FATHER_LINE, ROUTINE);
    let article = Article {
        name_prefix: FATHER_ARTICLE_PREFIX,
        number: father,
        top: heading_bottom.wrapping_add(FATHER_GAP_ABOVE_THE_ARTICLE),
        margin_below: FATHER_ARTICLE_MARGIN_BELOW,
        font: HEADING_FONT_AT,
    };
    write_article(game, host, port, frame, &article, ROUTINE);
    host.set_sprite_scale(numerator, denominator);
}

/// The original's `PediaWin_DoCargoArticle`: for the chosen entry, a kind of goods, writes
/// the goods' name and what the encyclopedia's words call cargo, in parentheses, from the
/// middle of the window's top; below it a line for each goods the chosen goods is made
/// from or into, with its expert; and the goods' article below those. Nothing is written
/// where no entry is chosen.
///
/// Panics for goods without a name, and for a heading or an article's name that does not
/// fit the 80 bytes the original writes it in.
pub fn pedia_win_do_cargo_article(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + Resources),
    port: &Port,
    frame: &ChildWindow,
    entries: &mut PediaEntries,
) {
    const ROUTINE: &str = "PediaWin_DoCargoArticle";
    let Some(chosen) = pedia_win_current_entry(entries) else {
        return;
    };
    let goods = entries.entry(chosen).index;
    host.set_text_color(HEADING_COLOR);
    let name = goods_name_word(game, goods, ROUTINE);
    let heading_bottom = write_heading(game, host, port, frame, name, CARGO_LINE, ROUTINE);
    let mut line_top = heading_bottom.wrapping_add(CARGO_GAP_ABOVE_THE_LINES);
    for (line_goods, specialty) in cargo_lines(goods) {
        pedia_win_cargo_line(game, host, port, frame, line_goods, specialty, line_top);
        line_top = line_top.wrapping_add(CARGO_LINE_HEIGHT);
    }
    let article = Article {
        name_prefix: CARGO_ARTICLE_PREFIX,
        number: goods,
        top: line_top.wrapping_add(CARGO_GAP_BELOW_THE_LINES),
        margin_below: CARGO_ARTICLE_MARGIN_BELOW,
        font: NUMBER_FONT_AT,
    };
    write_article(game, host, port, frame, &article, ROUTINE);
    let (numerator, denominator) = FULL_SIZE;
    host.set_sprite_scale(numerator, denominator);
}

/// The goods and the expert of each line of the cargo article about `goods`: the chain of
/// goods it belongs to, each made by its own expert, apart from food, which also has the
/// line about fish, and horses and trade goods, which no expert makes.
fn cargo_lines(goods: i16) -> Vec<(i16, i16)> {
    match goods {
        FOOD => vec![(FOOD, FOOD), (NOTHING, NOTHING)],
        HORSES | TRADE_GOODS => vec![(goods, NOTHING)],
        SILVER => vec![(SILVER, SILVER)],
        ORE | TOOLS | MUSKETS => vec![(ORE, ORE), (TOOLS, TOOLS), (MUSKETS, MUSKETS)],
        raw if raw < MADE_FROM_RAW => {
            let made = raw.wrapping_add(MADE_FROM_RAW);
            vec![(raw, raw), (made, made)]
        }
        made => {
            let raw = made.wrapping_sub(MADE_FROM_RAW);
            vec![(raw, raw), (made, made)]
        }
    }
}

/// The stored text that names `goods`.
fn goods_name_word(game: &Game, goods: i16, routine: &str) -> i16 {
    match usize::try_from(goods)
        .ok()
        .and_then(|number| game.goods_name_words.get(number))
    {
        Some(&name) => name,
        None => panic!(
            "{routine} is asked for goods {goods} of the {GOODS_NAME_WORD_COUNT} that have names"
        ),
    }
}

/// Writes the stored text `name`, a colon and line `pedia_line` of the encyclopedia's
/// words, in parentheses, in the heading's colour and font from the middle of the window's
/// top. Returns how far below the frame's top the heading ends.
fn write_heading(
    game: &mut Game,
    host: &mut (impl Drawing + Resources),
    port: &Port,
    frame: &ChildWindow,
    name: i16,
    pedia_line: i16,
    routine: &str,
) -> i16 {
    let mut heading = [0u8; LINE_BYTES];
    open_string(&mut heading);
    say_string(&mut heading, &game.text_pool, name);
    colon_string(&mut heading);
    text_search(&mut game.text_reader, host, Some(PEDIA_WORDS), pedia_line);
    let kind_of_entry = terminated_text(&game.text_reader.line, 0, routine);
    append_text(&mut heading, kind_of_entry, routine);
    close_string(&mut heading);
    host.set_text_color(HEADING_COLOR);
    let heading_font = game.fonts.heading;
    host.draw_text(
        port,
        &heading_font,
        terminated_text(&heading, 0, routine),
        port_width_1060_6886(port) / 2,
        frame.rect.top.wrapping_add(HEADING_TOP),
        HEADING_ALIGNMENT,
    );
    HEADING_TOP
        .wrapping_add(font_height_1060_695e(&heading_font))
        .wrapping_add(GAP_BELOW_THE_HEADING)
}

/// Where and in which font an article's text is written, and the name of the text.
struct Article {
    name_prefix: &'static [u8],
    number: i16,
    /// How far below the frame's top the text starts.
    top: i16,
    /// How far above the frame's bottom the text stays.
    margin_below: i16,
    font: FarPointer,
}

/// Writes the text named by the article's prefix and number across the window, from the
/// article's top down.
fn write_article(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + Resources),
    port: &Port,
    frame: &ChildWindow,
    article: &Article,
    routine: &str,
) {
    let mut name = [0u8; LINE_BYTES];
    append_text(&mut name, article.name_prefix, routine);
    say_number(&mut name, article.number);
    let area = Rect {
        left: frame.rect.left.wrapping_add(ARTICLE_MARGIN_ACROSS),
        top: frame.rect.top.wrapping_add(article.top),
        right: frame.rect.right.wrapping_sub(ARTICLE_MARGIN_ACROSS),
        bottom: frame.rect.bottom.wrapping_sub(article.margin_below),
    };
    set_wrap_font(game, article.font);
    draw_text_resource(game, host, port, terminated_text(&name, 0, routine), &area);
}

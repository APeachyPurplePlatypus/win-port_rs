//! The encyclopedia's articles: the chosen entry's heading, and its article's text below it.

use crate::control_look::{set_wrap_font, HEADING_FONT_AT};
use crate::drawing::{font_height_1060_695e, port_width_1060_6886, Port};
use crate::fancy_text::draw_text_resource;
use crate::fathers::{self, Father};
use crate::game::Game;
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
const GAP_BELOW_THE_HEADING: i16 = 2 + 12;
/// How far inside the window's left and right edges, and above its bottom, the article's
/// text stays.
const ARTICLE_MARGIN_ACROSS: i16 = 10;
const ARTICLE_MARGIN_BELOW: i16 = 5;
/// The text of the encyclopedia's words, and the line of it that says what a founding
/// father is.
const PEDIA_WORDS: &[u8] = b"PEDIA";
const FOUNDING_FATHER_LINE: i16 = 5;
/// The name of each father's article is this and the father's number.
const FATHER_ARTICLE_PREFIX: &[u8] = b"FATHER";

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
    let mut heading = [0u8; LINE_BYTES];
    open_string(&mut heading);
    say_string(&mut heading, &game.text_pool, name);
    colon_string(&mut heading);
    text_search(
        &mut game.text_reader,
        host,
        Some(PEDIA_WORDS),
        FOUNDING_FATHER_LINE,
    );
    let founding_father = terminated_text(&game.text_reader.line, 0, ROUTINE);
    append_text(&mut heading, founding_father, ROUTINE);
    close_string(&mut heading);
    host.set_text_color(HEADING_COLOR);
    let heading_font = game.fonts.heading;
    host.draw_text(
        port,
        &heading_font,
        terminated_text(&heading, 0, ROUTINE),
        port_width_1060_6886(port) / 2,
        frame.rect.top.wrapping_add(HEADING_TOP),
        HEADING_ALIGNMENT,
    );
    let article_top = HEADING_TOP
        .wrapping_add(font_height_1060_695e(&heading_font))
        .wrapping_add(GAP_BELOW_THE_HEADING);
    let mut article_name = [0u8; LINE_BYTES];
    append_text(&mut article_name, FATHER_ARTICLE_PREFIX, ROUTINE);
    say_number(&mut article_name, father);
    let article_area = Rect {
        left: frame.rect.left.wrapping_add(ARTICLE_MARGIN_ACROSS),
        top: frame.rect.top.wrapping_add(article_top),
        right: frame.rect.right.wrapping_sub(ARTICLE_MARGIN_ACROSS),
        bottom: frame.rect.bottom.wrapping_sub(ARTICLE_MARGIN_BELOW),
    };
    set_wrap_font(game, HEADING_FONT_AT);
    draw_text_resource(
        game,
        host,
        port,
        terminated_text(&article_name, 0, ROUTINE),
        &article_area,
    );
    host.set_sprite_scale(numerator, denominator);
}

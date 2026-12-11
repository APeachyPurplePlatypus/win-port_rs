//! The encyclopedia's articles: the chosen entry's heading, and its article's text below it.

use crate::building::{self, Building};
use crate::colonist::{self, Specialty};
use crate::colony_facts::building_of_job;
use crate::control_look::{set_wrap_font, HEADING_FONT_AT, NUMBER_FONT_AT};
use crate::drawing::{
    font_height_1060_695e, port_width_1060_6886, sprite_height_1060_69bc, sprite_width_1060_60c4,
    Font, Port, Sprite,
};
use crate::drawn_goods::pedia_win_cargo_line;
use crate::fancy_text::draw_text_resource;
use crate::far_pointer::FarPointer;
use crate::fathers::{self, Father};
use crate::game::{Game, GOODS_NAME_WORD_COUNT};
use crate::host::{Drawing, Resources, WindowSystem};
use crate::pedia_entries::{pedia_win_current_entry, PediaEntries};
use crate::record::{field_position, table_byte, table_i16};
use crate::screen_area::Rect;
use crate::text::{
    append_text, close_string, colon_string, open_string, say_number, say_string, terminated_text,
};
use crate::text_reader::text_search;
use crate::window_object::ChildWindow;
use crate::window_system::msget_text_length_1060_6977;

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
const JOBS_LINE: i16 = 3;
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

const JOB_GAP_ABOVE_THE_LINES: i16 = 5;
/// How much further down the lines start for a job done in no building.
const JOB_GAP_WITHOUT_BUILDINGS: i16 = 11;
const EXPERT_LEFT: i16 = 20;
const EXPERT_PICTURE_INSET: i16 = 10;
const EXPERT_PICTURE_RAISED: i16 = 22;
const EXPERT_NAME_INSET: i16 = 3;
const NAME_LOWERED: i16 = 6;
const PRODUCE_PICTURE_RAISED: i16 = 6;
const PRODUCE_NAME_LOWERED: i16 = 8;
/// How far below the middle of a picture a line of text beside it starts.
const TEXT_ABOVE_THE_MIDDLE: i16 = 7;
const PICTURE_WIDTH: i16 = 0x20;
const GAP_AFTER_A_NAME: i16 = 0x20;
const GAP_AFTER_A_BUILDING: i16 = 4;
const GAP_BELOW_A_BUILDING: i16 = 4;
/// How far above its line the tobacconist's first building is drawn, a tall picture.
const TOBACCONIST_BUILDING_RAISED: i16 = 0x14;
/// How far the article moves up after a job's buildings, and down below a job without.
const ARTICLE_RAISED_AFTER_BUILDINGS: i16 = 0x14 - 4;
const ARTICLE_LOWERED_WITHOUT_BUILDINGS: i16 = 0x14;
const JOB_ARTICLE_MARGIN_BELOW: i16 = 5;
/// The name of each job's article is this and the job's number.
const JOB_ARTICLE_PREFIX: &[u8] = b"JOB";

const FISHERMAN: i16 = 8;
const TOBACCONIST: i16 = 10;
const CARPENTER: i16 = 13;
const PREACHER: i16 = 16;
const STATESMAN: i16 = 17;
const CONVERT: i16 = 27;
/// The jobs numbered below this make something, shown on the job's article.
const JOBS_THAT_MAKE_SOMETHING: i16 = 0x13;
const HAMMERS: i16 = 16;
const CROSSES: i16 = 17;
const BELLS: i16 = 18;

const EXPERT_PICTURES: i16 = 0x52;
const CONVERT_PICTURE: i16 = 0x43;
const GOODS_PICTURES: i16 = 0x17;
const FISH_PICTURE: i16 = 0x3a;
const HAMMERS_PICTURE: i16 = 0x37;
const CROSSES_PICTURE: i16 = 0x39;
const BELLS_PICTURE: i16 = 0x3f;
const FIRST_BUILDING_PICTURE: i16 = 0x15f;
const MISC_FISH: usize = 177;
/// The size the job's expert and what the job makes are drawn at.
const EXPERT_SIZE: (i16, i16) = (8, 7);
const WHITE: u8 = 0xff;
const LEFT_ALIGNED: i16 = 1;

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

/// The original's `PediaWin_DoJobArticle`: for the chosen entry, a job, writes the job's
/// name and what the encyclopedia's words call jobs, in parentheses, from the middle of the
/// window's top; below it the job's expert, the buildings the job is done in, each with its
/// name, and what the job makes; and the job's article below those. Nothing is written
/// where no entry is chosen.
///
/// Panics for a job past the table of specialties or below nought, and for a heading or an
/// article's name that does not fit the 80 bytes the original writes it in.
pub fn pedia_win_do_job_article(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + Resources),
    port: &Port,
    frame: &ChildWindow,
    entries: &mut PediaEntries,
) {
    let mut building_picture = Sprite::EMPTY;
    write_job_article(game, host, port, frame, entries, &mut building_picture);
    host.dispose_sprite(&mut building_picture);
}

fn write_job_article(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + Resources),
    port: &Port,
    frame: &ChildWindow,
    entries: &mut PediaEntries,
    building_picture: &mut Sprite,
) {
    const ROUTINE: &str = "PediaWin_DoJobArticle";
    let (numerator, denominator) = FULL_SIZE;
    host.set_sprite_scale(numerator, denominator);
    let Some(chosen) = pedia_win_current_entry(entries) else {
        return;
    };
    let job = entries.entry(chosen).index;
    let name = specialty_word(game, job, colonist::NAME_OFFSET, ROUTINE);
    let heading_bottom = write_heading(game, host, port, frame, name, JOBS_LINE, ROUTINE);
    let first_building = building_of_job(&game.building_of_job, job);
    let has_buildings = first_building >= 0;
    let mut line_top = heading_bottom.wrapping_add(JOB_GAP_ABOVE_THE_LINES);
    if !has_buildings {
        line_top = line_top.wrapping_add(JOB_GAP_WITHOUT_BUILDINGS);
    }
    // BUG(1995) B89: the expert is placed by the height of the row picture numbered as the
    // job's first building, not by the building's own picture.
    let mut text_lowered = if has_buildings {
        text_beside(icon(game, first_building, ROUTINE))
    } else {
        0
    };
    let buildings_left = write_expert(game, host, port, frame, job, line_top, text_lowered);
    let lines_top = line_top;
    let mut produce_left = if has_buildings {
        NOT_PLACED
    } else {
        buildings_left
    };
    let mut building = first_building;
    while building >= 0 {
        host.set_sprite_scale(numerator, denominator);
        host.init_sprite(
            building_picture,
            building.wrapping_add(FIRST_BUILDING_PICTURE),
        );
        let picture_height = sprite_height_1060_69bc(building_picture);
        text_lowered = text_beside(building_picture);
        let picture_top = if job == TOBACCONIST && line_top == lines_top {
            line_top.wrapping_sub(TOBACCONIST_BUILDING_RAISED)
        } else {
            line_top
        };
        host.draw_sprite(
            building_picture,
            port,
            frame.rect.left.wrapping_add(buildings_left),
            frame.rect.top.wrapping_add(picture_top),
        );
        let name_left = buildings_left
            .wrapping_add(sprite_width_1060_60c4(building_picture))
            .wrapping_add(GAP_AFTER_A_BUILDING);
        let name = building_name(game, building, ROUTINE);
        let info_font = game.fonts.info_large;
        let name_width = write_measured_name(
            game,
            host,
            port,
            &info_font,
            name,
            frame.rect.left.wrapping_add(name_left),
            frame
                .rect
                .top
                .wrapping_add(line_top)
                .wrapping_add(text_lowered)
                .wrapping_add(NAME_LOWERED),
        );
        if produce_left < 0 {
            produce_left = name_left
                .wrapping_add(name_width)
                .wrapping_add(GAP_AFTER_A_NAME);
        }
        line_top = line_top
            .wrapping_add(picture_height)
            .wrapping_add(GAP_BELOW_A_BUILDING);
        building = greater_building(game, building, ROUTINE);
    }
    host.set_sprite_scale(EXPERT_SIZE.0, EXPERT_SIZE.1);
    if job < JOBS_THAT_MAKE_SOMETHING {
        let top = frame
            .rect
            .top
            .wrapping_add(lines_top)
            .wrapping_add(text_lowered);
        write_what_the_job_makes(game, host, port, frame, job, produce_left, top);
    }
    let article_top = if has_buildings {
        line_top.wrapping_sub(ARTICLE_RAISED_AFTER_BUILDINGS)
    } else {
        line_top.wrapping_add(ARTICLE_LOWERED_WITHOUT_BUILDINGS)
    };
    let article = Article {
        name_prefix: JOB_ARTICLE_PREFIX,
        number: job,
        top: article_top,
        margin_below: JOB_ARTICLE_MARGIN_BELOW,
        font: NUMBER_FONT_AT,
    };
    write_article(game, host, port, frame, &article, ROUTINE);
    host.set_sprite_scale(numerator, denominator);
}

/// Where the line of what a job makes goes before a building has placed it.
const NOT_PLACED: i16 = -1;

/// Draws the job's expert at its size from the left of the window, with the expert's name
/// beside it. Returns how far from the window's left the buildings' line starts.
fn write_expert(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    frame: &ChildWindow,
    job: i16,
    line_top: i16,
    text_lowered: i16,
) -> i16 {
    const ROUTINE: &str = "PediaWin_DoJobArticle";
    let picture = if job == CONVERT {
        CONVERT_PICTURE
    } else {
        job.wrapping_add(EXPERT_PICTURES)
    };
    host.set_sprite_scale(EXPERT_SIZE.0, EXPERT_SIZE.1);
    let text_top = frame
        .rect
        .top
        .wrapping_add(line_top)
        .wrapping_add(text_lowered);
    host.draw_sprite(
        icon(game, picture, ROUTINE),
        port,
        frame
            .rect
            .left
            .wrapping_add(EXPERT_LEFT)
            .wrapping_add(EXPERT_PICTURE_INSET),
        text_top.wrapping_sub(EXPERT_PICTURE_RAISED),
    );
    let name_left = EXPERT_LEFT.wrapping_add(PICTURE_WIDTH);
    let name = specialty_word(game, job, colonist::EXPERT_NAME_OFFSET, ROUTINE);
    let heading_font = game.fonts.heading;
    let name_width = write_measured_name(
        game,
        host,
        port,
        &heading_font,
        name,
        frame
            .rect
            .left
            .wrapping_add(name_left)
            .wrapping_add(EXPERT_NAME_INSET),
        text_top.wrapping_add(NAME_LOWERED),
    );
    name_left
        .wrapping_add(name_width)
        .wrapping_add(GAP_AFTER_A_NAME)
}

/// Draws the picture of what the job makes, `left` from the window's left, with its name
/// beside it.
fn write_what_the_job_makes(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    frame: &ChildWindow,
    job: i16,
    left: i16,
    text_top: i16,
) {
    const ROUTINE: &str = "PediaWin_DoJobArticle";
    let (picture, made) = match job {
        FISHERMAN => (FISH_PICTURE, FOOD),
        CARPENTER => (HAMMERS_PICTURE, HAMMERS),
        PREACHER => (CROSSES_PICTURE, CROSSES),
        STATESMAN => (BELLS_PICTURE, BELLS),
        goods => (goods.wrapping_add(GOODS_PICTURES), goods),
    };
    host.draw_sprite(
        icon(game, picture, ROUTINE),
        port,
        frame.rect.left.wrapping_add(left),
        text_top.wrapping_sub(PRODUCE_PICTURE_RAISED),
    );
    let name = if job == FISHERMAN {
        game.misc_words[MISC_FISH]
    } else {
        goods_name_word(game, made, ROUTINE)
    };
    let number_font = game.fonts.number;
    write_name(
        game,
        host,
        port,
        &number_font,
        name,
        frame
            .rect
            .left
            .wrapping_add(left)
            .wrapping_add(PICTURE_WIDTH),
        text_top.wrapping_add(PRODUCE_NAME_LOWERED),
    );
}

/// Writes the stored text `name` in white at a place, left-aligned.
fn write_name(
    game: &Game,
    host: &mut impl Drawing,
    port: &Port,
    font: &Font,
    name: i16,
    left: i16,
    top: i16,
) -> [u8; LINE_BYTES] {
    let mut line = [0u8; LINE_BYTES];
    say_string(&mut line, &game.text_pool, name);
    host.set_text_color(WHITE);
    host.draw_text(port, font, terminated(&line), left, top, LEFT_ALIGNED);
    line
}

/// Writes the stored text `name` as [`write_name`] does. Returns how wide it is.
fn write_measured_name(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    font: &Font,
    name: i16,
    left: i16,
    top: i16,
) -> i16 {
    let line = write_name(game, host, port, font, name, left, top);
    msget_text_length_1060_6977(host, font, terminated(&line))
}

fn terminated(line: &[u8]) -> &[u8] {
    terminated_text(line, 0, "PediaWin_DoJobArticle")
}

/// How far below a line's top the text beside a picture goes: from a little above the
/// picture's middle.
fn text_beside(picture: &Sprite) -> i16 {
    (sprite_height_1060_69bc(picture) >> 1).wrapping_sub(TEXT_ABOVE_THE_MIDDLE)
}

fn icon<'a>(game: &'a Game, picture: i16, routine: &str) -> &'a Sprite {
    usize::try_from(picture)
        .ok()
        .and_then(|picture| game.icon_sprites.get(picture))
        .unwrap_or_else(|| panic!("{routine} draws picture {picture} of the row pictures"))
}

/// The stored text of a specialty's field: its name, or its expert's.
fn specialty_word(game: &Game, job: i16, offset: usize, routine: &str) -> i16 {
    table_i16(
        &game.specialties,
        field_position::<Specialty>(job, offset),
        routine,
    )
}

fn building_name(game: &Game, building: i16, routine: &str) -> i16 {
    table_i16(
        &game.buildings,
        field_position::<Building>(building, building::NAME_OFFSET),
        routine,
    )
}

/// The building a building is built up into, negative for the last of its line.
fn greater_building(game: &Game, building: i16, routine: &str) -> i16 {
    let position = field_position::<Building>(building, building::GREATER_BUILDING_OFFSET);
    i16::from(table_byte(&game.buildings, position, routine) as i8)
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

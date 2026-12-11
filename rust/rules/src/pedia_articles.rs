//! The encyclopedia's articles: the chosen entry's heading, and its article's text below it.

use crate::arithmetic::max_int_1060_63f4;
use crate::building::{self, Building};
use crate::colonist::{self, Specialty};
use crate::colony_facts::{building_of_job, job_of_building};
use crate::control_look::{set_wrap_font, HEADING_FONT_AT, INFO_LARGE_FONT_AT, NUMBER_FONT_AT};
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
use crate::screen_area::{Point, Rect};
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
const BUILDINGS_LINE: i16 = 4;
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

const BUILDING_PICTURE_LEFT: i16 = 10;
/// The buildings drawn without a picture, and the height of the room left for one.
const BUILDINGS_WITHOUT_A_PICTURE: [i16; 2] = [0x10, 0x1f];
const ROOM_FOR_NO_PICTURE: i16 = 0x18;
const GAP_AFTER_THE_PICTURE: i16 = 10;
const GAP_AFTER_A_ROW_NAME: i16 = 0x18;
const ROW_PICTURES_RAISED: i16 = 10;
const GAP_BELOW_THE_ROW: i16 = 0x12;
const PREREQUISITE_LINE_HEIGHT: i16 = 0x14;
/// The buildings whose article is written in the larger font, from further up.
const BUILDINGS_WITH_LARGE_TEXT: [i16; 3] = [12, 13, 14];
const LARGE_TEXT_RAISED: i16 = 0xf;
const BUILDING_ARTICLE_MARGIN_BELOW: i16 = 5;
/// The name of each building's article is this and the building's number.
const BUILDING_ARTICLE_PREFIX: &[u8] = b"BUILDING";
/// The jobs worked in a building whose expert its article does not show.
const JOBS_NOT_SHOWN_IN_BUILDINGS: [i16; 2] = [18, 21];
const MISC_PREREQUISITE: usize = 188;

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

/// The window an article is written in, and the routine writing it.
struct Page<'a> {
    port: &'a Port,
    frame: &'a ChildWindow,
    routine: &'static str,
}

impl Page<'_> {
    /// The place `across` from the frame's left and `down` from its top.
    fn at(&self, across: i16, down: i16) -> Point {
        Point {
            x: self.frame.rect.left.wrapping_add(across),
            y: self.frame.rect.top.wrapping_add(down),
        }
    }

    fn draw_picture(&self, host: &mut impl Drawing, picture: &Sprite, place: Point) {
        host.draw_sprite(picture, self.port, place.x, place.y);
    }

    /// Writes a text in white at a place, left-aligned.
    fn write_white(&self, host: &mut impl Drawing, font: &Font, text: &[u8], place: Point) {
        host.set_text_color(WHITE);
        host.draw_text(self.port, font, text, place.x, place.y, LEFT_ALIGNED);
    }

    /// Writes the stored text `name` in white at a place, left-aligned.
    fn write_name(
        &self,
        game: &Game,
        host: &mut impl Drawing,
        font: &Font,
        name: i16,
        place: Point,
    ) {
        let line = said(game, name);
        self.write_white(host, font, self.terminated(&line), place);
    }

    /// Writes the stored text `name` as [`Page::write_name`] does. Returns how wide it is.
    fn write_measured_name(
        &self,
        game: &Game,
        host: &mut (impl Drawing + WindowSystem),
        font: &Font,
        name: i16,
        place: Point,
    ) -> i16 {
        let line = said(game, name);
        let text = self.terminated(&line);
        self.write_white(host, font, text, place);
        msget_text_length_1060_6977(host, font, text)
    }

    fn terminated<'line>(&self, line: &'line [u8]) -> &'line [u8] {
        terminated_text(line, 0, self.routine)
    }
}

/// A stored text, said into a line of its own.
fn said(game: &Game, name: i16) -> [u8; LINE_BYTES] {
    let mut line = [0u8; LINE_BYTES];
    say_string(&mut line, &game.text_pool, name);
    line
}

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
    let page = Page {
        port,
        frame,
        routine: "PediaWin_DoFathersArticle",
    };
    let (numerator, denominator) = FULL_SIZE;
    host.set_sprite_scale(numerator, denominator);
    let Some(chosen) = pedia_win_current_entry(entries) else {
        return;
    };
    let father = entries.entry(chosen).index;
    let name = table_i16(
        &game.fathers,
        field_position::<Father>(father, fathers::NAME_OFFSET),
        page.routine,
    );
    let heading_bottom = write_heading(game, host, &page, name, FOUNDING_FATHER_LINE);
    let article = Article {
        name_prefix: FATHER_ARTICLE_PREFIX,
        number: father,
        top: heading_bottom.wrapping_add(FATHER_GAP_ABOVE_THE_ARTICLE),
        margin_below: FATHER_ARTICLE_MARGIN_BELOW,
        font: HEADING_FONT_AT,
    };
    write_article(game, host, &page, &article);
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
    let page = Page {
        port,
        frame,
        routine: "PediaWin_DoCargoArticle",
    };
    let Some(chosen) = pedia_win_current_entry(entries) else {
        return;
    };
    let goods = entries.entry(chosen).index;
    host.set_text_color(HEADING_COLOR);
    let name = goods_name_word(game, goods, page.routine);
    let heading_bottom = write_heading(game, host, &page, name, CARGO_LINE);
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
    write_article(game, host, &page, &article);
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
    let page = Page {
        port,
        frame,
        routine: "PediaWin_DoJobArticle",
    };
    let mut building_picture = Sprite::EMPTY;
    write_job_article(game, host, &page, entries, &mut building_picture);
    host.dispose_sprite(&mut building_picture);
}

fn write_job_article(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + Resources),
    page: &Page,
    entries: &mut PediaEntries,
    building_picture: &mut Sprite,
) {
    let (numerator, denominator) = FULL_SIZE;
    host.set_sprite_scale(numerator, denominator);
    let Some(chosen) = pedia_win_current_entry(entries) else {
        return;
    };
    let job = entries.entry(chosen).index;
    let name = specialty_word(game, job, colonist::NAME_OFFSET, page.routine);
    let heading_bottom = write_heading(game, host, page, name, JOBS_LINE);
    let first_building = building_of_job(&game.building_of_job, job);
    let has_buildings = first_building >= 0;
    let mut line_top = heading_bottom.wrapping_add(JOB_GAP_ABOVE_THE_LINES);
    if !has_buildings {
        line_top = line_top.wrapping_add(JOB_GAP_WITHOUT_BUILDINGS);
    }
    // BUG(1995) B89: the expert is placed by the height of the row picture numbered as the
    // job's first building, not by the building's own picture.
    let mut text_lowered = if has_buildings {
        text_beside(sprite_height_1060_69bc(icon(
            game,
            first_building,
            page.routine,
        )))
    } else {
        0
    };
    let text_top = line_top.wrapping_add(text_lowered);
    let buildings_left = write_expert(game, host, page, job, text_top);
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
        text_lowered = text_beside(picture_height);
        let picture_top = if job == TOBACCONIST && line_top == lines_top {
            line_top.wrapping_sub(TOBACCONIST_BUILDING_RAISED)
        } else {
            line_top
        };
        page.draw_picture(host, building_picture, page.at(buildings_left, picture_top));
        let name_left = buildings_left
            .wrapping_add(sprite_width_1060_60c4(building_picture))
            .wrapping_add(GAP_AFTER_A_BUILDING);
        let name = building_name(game, building, page.routine);
        let name_top = line_top
            .wrapping_add(text_lowered)
            .wrapping_add(NAME_LOWERED);
        let info_font = game.fonts.info_large;
        let name_width =
            page.write_measured_name(game, host, &info_font, name, page.at(name_left, name_top));
        if produce_left < 0 {
            produce_left = name_left
                .wrapping_add(name_width)
                .wrapping_add(GAP_AFTER_A_NAME);
        }
        line_top = line_top
            .wrapping_add(picture_height)
            .wrapping_add(GAP_BELOW_A_BUILDING);
        building = greater_building(game, building, page.routine);
    }
    host.set_sprite_scale(EXPERT_SIZE.0, EXPERT_SIZE.1);
    if job < JOBS_THAT_MAKE_SOMETHING {
        let text_top = lines_top.wrapping_add(text_lowered);
        write_what_the_job_makes(game, host, page, job, page.at(produce_left, text_top));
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
    write_article(game, host, page, &article);
    host.set_sprite_scale(numerator, denominator);
}

/// The original's `PediaWin_DoBuildingsArticle`: for the chosen entry, a building, writes
/// the building's name and what the encyclopedia's words call buildings, in parentheses,
/// from the middle of the window's top; below it the building's picture and name, the
/// expert who works in it and what the expert makes; the building it is built up from, if
/// any; and the building's article below those. Nothing is written where no entry is
/// chosen.
///
/// Panics for a building past the table of buildings or below nought, and for a heading
/// or an article's name that does not fit the 80 bytes the original writes it in.
pub fn pedia_win_do_buildings_article(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + Resources),
    port: &Port,
    frame: &ChildWindow,
    entries: &mut PediaEntries,
) {
    let page = Page {
        port,
        frame,
        routine: "PediaWin_DoBuildingsArticle",
    };
    let mut building_picture = Sprite::EMPTY;
    write_buildings_article(game, host, &page, entries, &mut building_picture);
    host.dispose_sprite(&mut building_picture);
}

fn write_buildings_article(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + Resources),
    page: &Page,
    entries: &mut PediaEntries,
    building_picture: &mut Sprite,
) {
    let (numerator, denominator) = FULL_SIZE;
    host.set_sprite_scale(numerator, denominator);
    let Some(chosen) = pedia_win_current_entry(entries) else {
        return;
    };
    let building = entries.entry(chosen).index;
    let name = building_name(game, building, page.routine);
    let heading_bottom = write_heading(game, host, page, name, BUILDINGS_LINE);
    let (picture_width, picture_height) = if BUILDINGS_WITHOUT_A_PICTURE.contains(&building) {
        (0, ROOM_FOR_NO_PICTURE)
    } else {
        host.init_sprite(
            building_picture,
            building.wrapping_add(FIRST_BUILDING_PICTURE),
        );
        let width = sprite_width_1060_60c4(building_picture);
        let height = sprite_height_1060_69bc(building_picture);
        let place = page.at(BUILDING_PICTURE_LEFT, heading_bottom);
        page.draw_picture(host, building_picture, place);
        (width.wrapping_add(GAP_AFTER_THE_PICTURE), height)
    };
    let text_top = heading_bottom.wrapping_add(max_int_1060_63f4(0, text_beside(picture_height)));
    let name_left = BUILDING_PICTURE_LEFT.wrapping_add(picture_width);
    write_who_works_in_the_building(
        game,
        host,
        page,
        building,
        Point {
            x: name_left,
            y: text_top,
        },
    );
    let mut line_top = heading_bottom
        .wrapping_add(picture_height)
        .wrapping_add(GAP_BELOW_THE_ROW);
    let lesser = lesser_building(game, building, page.routine);
    if lesser >= 0 {
        write_prerequisite(game, host, page, lesser, line_top);
        line_top = line_top.wrapping_add(PREREQUISITE_LINE_HEIGHT);
    }
    let (font, article_top) = if BUILDINGS_WITH_LARGE_TEXT.contains(&building) {
        (INFO_LARGE_FONT_AT, line_top.wrapping_sub(LARGE_TEXT_RAISED))
    } else {
        (NUMBER_FONT_AT, line_top)
    };
    let article = Article {
        name_prefix: BUILDING_ARTICLE_PREFIX,
        number: building,
        top: article_top,
        margin_below: BUILDING_ARTICLE_MARGIN_BELOW,
        font,
    };
    write_article(game, host, page, &article);
    set_wrap_font(game, NUMBER_FONT_AT);
    host.set_sprite_scale(numerator, denominator);
}

/// Writes the building's name, `row` from the frame's corner, and after it the expert who
/// works in the building and what the expert makes, each a picture and a name.
fn write_who_works_in_the_building(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    page: &Page,
    building: i16,
    row: Point,
) {
    let mut pen = RowPen {
        page,
        font: game.fonts.number,
        across: row.x,
        text_top: row.y,
    };
    pen.write_name(game, host, building_name(game, building, page.routine));
    let job = job_of_building(&game.job_of_building, building);
    if job < 0 || JOBS_NOT_SHOWN_IN_BUILDINGS.contains(&job) {
        return;
    }
    pen.draw_picture(
        host,
        icon(game, job.wrapping_add(EXPERT_PICTURES), page.routine),
    );
    let expert_name = specialty_word(game, job, colonist::EXPERT_NAME_OFFSET, page.routine);
    pen.write_name(game, host, expert_name);
    let (picture, made) = made_by(job);
    pen.draw_picture(host, icon(game, picture, page.routine));
    pen.write_name(game, host, goods_name_word(game, made, page.routine));
}

/// Writes a building's row of pictures and names from left to right.
struct RowPen<'a> {
    page: &'a Page<'a>,
    font: Font,
    /// How far from the frame's left the next picture or name goes.
    across: i16,
    /// How far below the frame's top the row's text starts.
    text_top: i16,
}

impl RowPen<'_> {
    fn draw_picture(&mut self, host: &mut impl Drawing, picture: &Sprite) {
        let top = self.text_top.wrapping_sub(ROW_PICTURES_RAISED);
        self.page
            .draw_picture(host, picture, self.page.at(self.across, top));
        self.across = self.across.wrapping_add(PICTURE_WIDTH);
    }

    fn write_name(&mut self, game: &Game, host: &mut (impl Drawing + WindowSystem), name: i16) {
        let place = self
            .page
            .at(self.across, self.text_top.wrapping_add(NAME_LOWERED));
        let width = self
            .page
            .write_measured_name(game, host, &self.font, name, place);
        self.across = self
            .across
            .wrapping_add(width)
            .wrapping_add(GAP_AFTER_A_ROW_NAME);
    }
}

/// Writes what the encyclopedia calls a prerequisite and the building `lesser`, `top`
/// below the frame's top.
fn write_prerequisite(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    page: &Page,
    lesser: i16,
    top: i16,
) {
    let mut line = said(game, game.misc_words[MISC_PREREQUISITE]);
    colon_string(&mut line);
    say_string(
        &mut line,
        &game.text_pool,
        building_name(game, lesser, page.routine),
    );
    let text = page.terminated(&line);
    let heading_font = game.fonts.heading;
    page.write_white(
        host,
        &heading_font,
        text,
        page.at(BUILDING_PICTURE_LEFT, top),
    );
    // The original measures the line, and nothing reads the width.
    msget_text_length_1060_6977(host, &heading_font, text);
}

/// The building a building is built up from, negative for the first of its line.
fn lesser_building(game: &Game, building: i16, routine: &str) -> i16 {
    let position = field_position::<Building>(building, building::LESSER_BUILDING_OFFSET);
    i16::from(table_byte(&game.buildings, position, routine) as i8)
}

/// Where the line of what a job makes goes before a building has placed it.
const NOT_PLACED: i16 = -1;

/// Draws the job's expert at its size from the left of the window, with the expert's name
/// beside it, `text_top` from the frame's top. Returns how far from the window's left the
/// buildings' line starts.
fn write_expert(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    page: &Page,
    job: i16,
    text_top: i16,
) -> i16 {
    let picture = if job == CONVERT {
        CONVERT_PICTURE
    } else {
        job.wrapping_add(EXPERT_PICTURES)
    };
    host.set_sprite_scale(EXPERT_SIZE.0, EXPERT_SIZE.1);
    let picture_place = page.at(
        EXPERT_LEFT.wrapping_add(EXPERT_PICTURE_INSET),
        text_top.wrapping_sub(EXPERT_PICTURE_RAISED),
    );
    page.draw_picture(host, icon(game, picture, page.routine), picture_place);
    let name_left = EXPERT_LEFT.wrapping_add(PICTURE_WIDTH);
    let name = specialty_word(game, job, colonist::EXPERT_NAME_OFFSET, page.routine);
    let name_place = page.at(
        name_left.wrapping_add(EXPERT_NAME_INSET),
        text_top.wrapping_add(NAME_LOWERED),
    );
    let heading_font = game.fonts.heading;
    let name_width = page.write_measured_name(game, host, &heading_font, name, name_place);
    name_left
        .wrapping_add(name_width)
        .wrapping_add(GAP_AFTER_A_NAME)
}

/// Draws the picture of what the job makes with its name beside it, from `place`, the
/// top of the text beside the pictures.
fn write_what_the_job_makes(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    page: &Page,
    job: i16,
    place: Point,
) {
    let (picture, made) = if job == FISHERMAN {
        (FISH_PICTURE, FOOD)
    } else {
        made_by(job)
    };
    let picture_place = Point {
        y: place.y.wrapping_sub(PRODUCE_PICTURE_RAISED),
        ..place
    };
    page.draw_picture(host, icon(game, picture, page.routine), picture_place);
    let name = if job == FISHERMAN {
        game.misc_words[MISC_FISH]
    } else {
        goods_name_word(game, made, page.routine)
    };
    let name_place = Point {
        x: place.x.wrapping_add(PICTURE_WIDTH),
        y: place.y.wrapping_add(PRODUCE_NAME_LOWERED),
    };
    let number_font = game.fonts.number;
    page.write_name(game, host, &number_font, name, name_place);
}

/// The row picture of what a job makes, and the goods it makes.
fn made_by(job: i16) -> (i16, i16) {
    match job {
        CARPENTER => (HAMMERS_PICTURE, HAMMERS),
        PREACHER => (CROSSES_PICTURE, CROSSES),
        STATESMAN => (BELLS_PICTURE, BELLS),
        goods => (goods.wrapping_add(GOODS_PICTURES), goods),
    }
}

/// How far below a line's top the text beside a picture `height` high goes: from a little
/// above the picture's middle.
fn text_beside(height: i16) -> i16 {
    (height >> 1).wrapping_sub(TEXT_ABOVE_THE_MIDDLE)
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
    page: &Page,
    name: i16,
    pedia_line: i16,
) -> i16 {
    let mut heading = [0u8; LINE_BYTES];
    open_string(&mut heading);
    say_string(&mut heading, &game.text_pool, name);
    colon_string(&mut heading);
    text_search(&mut game.text_reader, host, Some(PEDIA_WORDS), pedia_line);
    let kind_of_entry = page.terminated(&game.text_reader.line);
    append_text(&mut heading, kind_of_entry, page.routine);
    close_string(&mut heading);
    host.set_text_color(HEADING_COLOR);
    let heading_font = game.fonts.heading;
    host.draw_text(
        page.port,
        &heading_font,
        page.terminated(&heading),
        port_width_1060_6886(page.port) / 2,
        page.frame.rect.top.wrapping_add(HEADING_TOP),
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
    page: &Page,
    article: &Article,
) {
    let mut name = [0u8; LINE_BYTES];
    append_text(&mut name, article.name_prefix, page.routine);
    say_number(&mut name, article.number);
    let frame = &page.frame.rect;
    let area = Rect {
        left: frame.left.wrapping_add(ARTICLE_MARGIN_ACROSS),
        top: frame.top.wrapping_add(article.top),
        right: frame.right.wrapping_sub(ARTICLE_MARGIN_ACROSS),
        bottom: frame.bottom.wrapping_sub(article.margin_below),
    };
    set_wrap_font(game, article.font);
    draw_text_resource(game, host, page.port, page.terminated(&name), &area);
}

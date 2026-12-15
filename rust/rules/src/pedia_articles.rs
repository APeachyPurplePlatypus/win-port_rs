//! The encyclopedia's articles: the chosen entry's heading, and its article's text below it.

use crate::arithmetic::max_int_1060_63f4;
use crate::building::{self, Building};
use crate::colonist::{self, Specialty};
use crate::colony_facts::{building_of_job, job_of_building};
use crate::control_chain::Controls;
use crate::control_look::{set_wrap_font, HEADING_FONT_AT, INFO_LARGE_FONT_AT, NUMBER_FONT_AT};
use crate::drawing::{
    font_height_1060_695e, port_height_1060_699d, port_width_1060_6886, sprite_height_1060_69bc,
    sprite_width_1060_60c4, Font, Port, Sprite,
};
use crate::drawn_goods::pedia_win_cargo_line;
use crate::fancy_text::draw_text_resource;
use crate::far_pointer::FarPointer;
use crate::fathers::{self, Father};
use crate::game::{Game, GOODS_NAME_WORD_COUNT};
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::pedia_entries::{pedia_win_current_entry, PediaEntries};
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_byte, table_i16};
use crate::resources::resource_bonus;
use crate::screen_area::{Point, Rect};
use crate::stack_placing::{make_fake_unit_2, Square};
use crate::terrain::{self, TerrainFacts};
use crate::text::{
    append_text, close_string, colon_string, minus_string, open_string, percent_string,
    plus_string, say_number, say_string, space_string, spacer, terminated_text, times_string,
};
use crate::text_reader::text_search;
use crate::unit::{Orders, Specialty as UnitSpecialty, UnitKind, DAMAGED_FLAG};
use crate::unit_facts::job_of_unit;
use crate::unit_piece::piece_draw;
use crate::unit_removal::delete_unit;
use crate::unit_type::{self, kind_name, unit_type_byte};
use crate::window_classes::ReportWindowParts;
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
const TERRAIN_LINE: i16 = 2;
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

const TERRAIN_NAME_BYTES: usize = 0x28;
const FIRST_FOREST: i16 = 8;
/// The forests from this one on are named without the word for forest after them.
const FIRST_UNNAMED_FOREST: i16 = 0x10;
const FIRST_UNFORESTED_PAST_FORESTS: i16 = 0x18;
/// The kind of terrain whose forest is a ground picture of its own, drawn in place of a
/// forest over the ground, and that ground.
const KIND_WITH_FOREST_GROUND: i16 = 1;
const FOREST_GROUND: i16 = 0x11;
const ARCTIC: i16 = 24;
const OCEAN: i16 = 25;
const SEA_LANE: i16 = 26;
const MOUNTAINS: i16 = 27;
const HILLS: i16 = 28;
const HILLS_GROUND: i16 = 3;
/// The kinds of terrain below this share a ground with the one eight below or above them.
const KIND_WITHIN_BAND: i16 = 7;
const FEATURE_FOREST: usize = 0;
const NO_BONUS: i16 = -1;

/// The terrain's picture: a box of three squares by three, framed, from the left.
const PICTURE_BOX_LEFT: i16 = 7;
const PICTURE_BOX_SIZE: i16 = 0x63;
const PICTURE_BOX_FRAME_REACH: i16 = 3;
const PICTURE_BOX_FRAME_DEPTH: i16 = 3;
const PICTURE_BOX_FRAME_LIGHT: i16 = 7;
const PICTURE_BOX_FRAME_DARK: i16 = 0xf8;
const PICTURE_SQUARES_ACROSS: i16 = 3;
const PICTURE_SQUARE_SIZE: i16 = 0x20;
const PICTURE_SQUARES_INSET: i16 = 2;
const MIDDLE_SQUARE: i16 = 1;
const LAST_SQUARE: i16 = 2;

const FOREST_SPRITES: i16 = 65;
const HILL_SPRITES: i16 = 49;
const MOUNTAIN_SPRITES: i16 = 33;
const BONUS_SPRITES: i16 = 90;
/// What a terrain without forest, hills or water has drawn on its bottom middle square.
const BOTTOM_MIDDLE_PICTURE: i16 = 150;
/// What land has drawn on the lower two squares of its left edge, and on the upper two of
/// its right edge, two pictures to a square.
const LEFT_EDGE_PICTURES: [i16; 2] = [23, 27];
const RIGHT_EDGE_PICTURES: [[i16; 2]; 2] = [[83, 86], [82, 85]];

/// The yields beside the picture: a line for each job the terrain yields something to.
const YIELDS_LEFT: i16 = PICTURE_BOX_LEFT + 0x82;
const YIELD_LINE_HEIGHT: i16 = 0x21;
const YIELD_TEXT_LOWERED: i16 = 0xc;
const BONUS_PICTURE_RAISED: i16 = 4;
const TERRAIN_JOBS: i16 = 9;
const FARMER: i16 = 0;
const FUR_TRAPPER: i16 = 4;
const LUMBERJACK: i16 = 5;
/// The last job whose yield plowing raises; those below the fisherman are raised by a
/// road, and the fisherman by the coast.
const LAST_PLOWED_JOB: i16 = 3;
const GAP_BEFORE_A_BONUS: i16 = 1;
const GAP_BEFORE_A_NOTE: i16 = 4;
const EXPERT_ADDS: i16 = 3;
const DOUBLED: i16 = 2;
/// How much more the jobs whose yield the original shows one up yield, or the lumberjack
/// twice as much.
const SHOWN_ONE_MORE: i16 = 1;
const PRIME_RESOURCE: i16 = 4;
const DEFENCE_PERCENT_PER_POINT: i16 = 0x19;
const SLASH: &[u8] = b"/";
const MISC_EXPERT: usize = 4;
const MISC_PLOW: usize = 183;
const MISC_RIVER: usize = 184;
const MISC_COAST: usize = 185;
const MISC_MOVE_COST: usize = 186;
const MISC_DEFENSE_OR_AMBUSH_BONUS: usize = 187;
const MISC_PRIME: usize = 200;
const MISC_ROAD: usize = 31;
/// How far above the middle of the window the terrain's article starts.
const TERRAIN_ARTICLE_ABOVE_THE_MIDDLE: i16 = 0x14;
const TERRAIN_ARTICLE_MARGIN_BELOW: i16 = 5;
/// The name of each terrain's article is this and the terrain's number.
const TERRAIN_ARTICLE_PREFIX: &[u8] = b"TERRAIN";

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

const UNITS_LINE: i16 = 1;
/// The unit made to draw a kind's pictures: colonists, off the map, for the player.
const COLONISTS_MADE: i16 = 0;
const PICTURED_UNIT_SQUARE: Square = Square { x: -6, y: -6 };
const UNIT_GAP_ABOVE_THE_PICTURES: i16 = 0xc;
const UNIT_PICTURES_LEFT: i16 = 0x14;
const UNIT_PICTURE_RAISED: i16 = 5;
/// How far apart the pictures are, across and down.
const UNIT_PICTURE_STEP: i16 = 0x20;
/// Draws the unit itself, not the first ship on its square.
const PIECE_FLAGS: i16 = 1;
const PIECE_WITH_DAMAGE_MARK: i16 = 0x64;
/// The specialty that draws a colonist with no skill, and those drawn after it.
const PLAIN_COLONIST_PICTURE: i16 = 0x1c;
const UNSKILLED_SPECIALTIES: [i16; 3] = [0x19, 0x1a, 0x1b];
const LAST_EXPERT_PICTURED: i16 = 0x16;
const JOBS_NOT_PICTURED: [i16; 2] = [0x12, 0x13];
const COLONISTS_PER_ROW: i16 = 0x11;
/// The kinds that are a colonist with a speciality, named with the expert they are.
const KINDS_NAMED_WITH_THEIR_EXPERT: [UnitKind; 5] = [
    UnitKind::SOLDIERS,
    UnitKind::DRAGOONS,
    UnitKind::PIONEERS,
    UnitKind::SCOUTS,
    UnitKind::MISSIONARIES,
];
const KINDS_WITH_VETERANS: [UnitKind; 2] = [UnitKind::SOLDIERS, UnitKind::DRAGOONS];
const NAMES_ACROSS_FROM_THE_PICTURES: i16 = 0xf;
const NAMES_LOWERED: i16 = 0xa;
const GAP_BELOW_THE_UNIT_NAMES: i16 = 0x24;
const CLOSING_PARENTHESIS: &[u8] = b")";
const FIGURE_SPACING: i16 = 3;
const DAMAGED_ARTILLERY_LOSS: i16 = 2;
const THIRDS_IN_A_MOVE: i16 = 3;
const MISC_VETERAN: usize = 65;
const MISC_AND: usize = 106;
const MISC_COMBAT: usize = 179;
const MISC_ATTACK: usize = 180;
const MISC_CARGO_HOLDS: usize = 181;
const MISC_MOVES: usize = 182;
const MISC_DAMAGED: usize = 201;
const UNIT_ARTICLE_MARGIN_BELOW: i16 = 5;
/// The name of each unit kind's article is this and the kind's number.
const UNIT_ARTICLE_PREFIX: &[u8] = b"UNIT";
/// The scale the original sets after the article, before setting it back to whole size.
const UNIT_ARTICLE_SCALE_AFTER: (i16, i16) = (3, 4);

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

/// The original's `PediaWin_DoTerrainArticle`: for the chosen entry, a kind of terrain,
/// writes the terrain's name and what the encyclopedia's words call terrain, in
/// parentheses, from the middle of the window's top; below it a framed picture of the
/// terrain, three squares by three, with what the terrain yields to each job beside it,
/// and what moving onto it costs and how it helps defence; and the terrain's article from
/// a little above the window's middle. Nothing is written where no entry is chosen.
///
/// Panics for a terrain past the table of terrains or below nought, for a picture the
/// tables do not hold, and for a line that does not fit the bytes the original writes it
/// in.
pub fn pedia_win_do_terrain_article(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + Resources),
    port: &Port,
    frame: &ChildWindow,
    entries: &mut PediaEntries,
) {
    let page = Page {
        port,
        frame,
        routine: "PediaWin_DoTerrainArticle",
    };
    let (numerator, denominator) = FULL_SIZE;
    host.set_sprite_scale(numerator, denominator);
    let Some(chosen) = pedia_win_current_entry(entries) else {
        return;
    };
    let terrain = entries.entry(chosen).index;
    let name = terrain_name(game, terrain, page.routine);
    let heading_bottom =
        write_heading_text(game, host, &page, page.terminated(&name), TERRAIN_LINE);
    let look = TerrainLook::of(game, terrain, page.routine);
    draw_terrain_picture(game, host, &page, &look, heading_bottom);
    write_yields(game, host, &page, terrain, look.bonus, heading_bottom);
    let article = Article {
        name_prefix: TERRAIN_ARTICLE_PREFIX,
        number: terrain,
        top: (port_height_1060_699d(port) / 2).wrapping_sub(TERRAIN_ARTICLE_ABOVE_THE_MIDDLE),
        margin_below: TERRAIN_ARTICLE_MARGIN_BELOW,
        font: NUMBER_FONT_AT,
    };
    write_article(game, host, &page, &article);
    host.set_sprite_scale(numerator, denominator);
}

/// The terrain's name, with the word for forest after it for a forest.
fn terrain_name(game: &Game, terrain: i16, routine: &str) -> [u8; TERRAIN_NAME_BYTES] {
    let mut name = [0u8; TERRAIN_NAME_BYTES];
    say_string(
        &mut name,
        &game.text_pool,
        terrain_fact_word(game, terrain, routine),
    );
    if is_named_as_forest(terrain) {
        space_string(&mut name);
        say_string(
            &mut name,
            &game.text_pool,
            game.feature_words[FEATURE_FOREST],
        );
    }
    name
}

/// The forests numbered from 8, whose name the encyclopedia follows with the word for
/// forest.
fn is_named_as_forest(terrain: i16) -> bool {
    (FIRST_FOREST..FIRST_UNNAMED_FOREST).contains(&terrain)
}

fn is_forest(terrain: i16) -> bool {
    (FIRST_FOREST..FIRST_UNFORESTED_PAST_FORESTS).contains(&terrain)
}

/// What the terrain's picture is made of.
struct TerrainLook {
    terrain: i16,
    ground: i16,
    is_hilly: bool,
    is_water: bool,
    is_arctic: bool,
    /// Whether a forest is drawn over the ground.
    has_forest_drawn: bool,
    /// Whether the terrain has no forest, hills, water or ice, and so has woods drawn in
    /// its corners.
    is_plain: bool,
    bonus: i16,
}

impl TerrainLook {
    fn of(game: &Game, terrain: i16, routine: &str) -> TerrainLook {
        let is_hilly = terrain == MOUNTAINS || terrain == HILLS;
        let is_water = terrain == OCEAN || terrain == SEA_LANE;
        let is_arctic = terrain == ARCTIC;
        let is_forest = is_forest(terrain);
        let band_ground = if is_hilly {
            HILLS_GROUND
        } else if terrain >= FIRST_UNFORESTED_PAST_FORESTS {
            terrain
        } else {
            terrain & KIND_WITHIN_BAND
        };
        let has_its_own_ground = is_forest && band_ground == KIND_WITH_FOREST_GROUND;
        let bonus = match usize::try_from(terrain)
            .ok()
            .and_then(|kind| game.terrain_bonuses.get(kind))
        {
            Some(&bonus) => bonus,
            None => panic!("{routine} reads the bonus of terrain {terrain}"),
        };
        TerrainLook {
            terrain,
            ground: if has_its_own_ground {
                FOREST_GROUND
            } else {
                band_ground
            },
            is_hilly,
            is_water,
            is_arctic,
            has_forest_drawn: is_forest && !has_its_own_ground,
            is_plain: !is_hilly && !is_water && !is_forest && !is_arctic,
            bonus,
        }
    }

    /// The pictures drawn on one square of the terrain's picture, in the order drawn.
    fn pictures_on(&self, game: &Game, row: i16, column: i16) -> Vec<TerrainPicture> {
        let pattern =
            i16::from(game.forest_pattern[(row * PICTURE_SQUARES_ACROSS + column) as usize]);
        let mut pictures = vec![TerrainPicture::Ground(self.ground)];
        if self.has_forest_drawn {
            pictures.push(TerrainPicture::Over(FOREST_SPRITES.wrapping_add(pattern)));
        }
        if self.terrain == HILLS {
            pictures.push(TerrainPicture::Over(HILL_SPRITES.wrapping_add(pattern)));
        }
        if self.terrain == MOUNTAINS {
            pictures.push(TerrainPicture::Over(MOUNTAIN_SPRITES.wrapping_add(pattern)));
        }
        if self.is_plain {
            if column != MIDDLE_SQUARE && row != MIDDLE_SQUARE {
                pictures.push(if self.terrain == KIND_WITH_FOREST_GROUND {
                    TerrainPicture::Ground(FOREST_GROUND)
                } else {
                    TerrainPicture::Over(FOREST_SPRITES)
                });
            }
            if column == MIDDLE_SQUARE && row == LAST_SQUARE {
                pictures.push(TerrainPicture::Over(BOTTOM_MIDDLE_PICTURE));
            }
        }
        let has_left_edge = !self.is_hilly && !self.is_water && !self.is_arctic;
        if has_left_edge && column == 0 && row != 0 {
            pictures.push(TerrainPicture::Over(LEFT_EDGE_PICTURES[(row - 1) as usize]));
        }
        if !self.is_water && column == LAST_SQUARE && row != LAST_SQUARE {
            for picture in RIGHT_EDGE_PICTURES[row as usize] {
                pictures.push(TerrainPicture::Over(picture));
            }
        }
        if column == MIDDLE_SQUARE && row == MIDDLE_SQUARE && self.bonus != NO_BONUS {
            pictures.push(TerrainPicture::Over(BONUS_SPRITES.wrapping_add(self.bonus)));
        }
        pictures
    }
}

/// One picture of a terrain's square: a ground, or a picture drawn over the ground.
enum TerrainPicture {
    Ground(i16),
    Over(i16),
}

/// Draws the framed picture of the terrain, three squares by three, `top` below the
/// frame's top.
fn draw_terrain_picture(
    game: &Game,
    host: &mut impl Drawing,
    page: &Page,
    look: &TerrainLook,
    top: i16,
) {
    let corner = page.at(PICTURE_BOX_LEFT, top);
    let inside = Rect {
        left: corner.x.wrapping_add(1),
        top: corner.y.wrapping_add(1),
        right: corner.x.wrapping_add(PICTURE_BOX_SIZE).wrapping_sub(1),
        bottom: corner.y.wrapping_add(PICTURE_BOX_SIZE).wrapping_sub(1),
    };
    host.frame_info_rect(
        page.port,
        &inside.grown_by(PICTURE_BOX_FRAME_REACH),
        PICTURE_BOX_FRAME_DEPTH,
        PICTURE_BOX_FRAME_LIGHT,
        PICTURE_BOX_FRAME_DARK,
    );
    for row in 0..PICTURE_SQUARES_ACROSS {
        let square_top = (row * PICTURE_SQUARE_SIZE)
            .wrapping_add(top)
            .wrapping_add(PICTURE_SQUARES_INSET);
        for column in 0..PICTURE_SQUARES_ACROSS {
            let square_left =
                column * PICTURE_SQUARE_SIZE + PICTURE_BOX_LEFT + PICTURE_SQUARES_INSET;
            let place = page.at(square_left, square_top);
            for picture in look.pictures_on(game, row, column) {
                let sprite = match picture {
                    TerrainPicture::Ground(ground) => {
                        sprite_of(&game.map_art.bases, ground, "grounds", page.routine)
                    }
                    TerrainPicture::Over(over) => sprite_of(
                        &game.map_art.terrain,
                        over,
                        "terrain pictures",
                        page.routine,
                    ),
                };
                page.draw_picture(host, sprite, place);
            }
        }
    }
}

fn sprite_of<'a>(sprites: &'a [Sprite], picture: i16, table: &str, routine: &str) -> &'a Sprite {
    usize::try_from(picture)
        .ok()
        .and_then(|picture| sprites.get(picture))
        .unwrap_or_else(|| panic!("{routine} draws picture {picture} of the {table}"))
}

/// Writes, `top` below the frame's top, a line for each job the terrain yields something
/// to, then what moving onto the terrain costs and how much it adds to defence.
fn write_yields(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    page: &Page,
    terrain: i16,
    bonus: i16,
    top: i16,
) {
    let mut line_top = top;
    for job in 0..TERRAIN_JOBS {
        let yielded = terrain_fact(
            game,
            terrain,
            terrain::YIELDS_OFFSET + job as usize,
            page.routine,
        );
        if yielded == 0 {
            continue;
        }
        write_yield_line(game, host, page, job, yielded, bonus, line_top);
        line_top = line_top.wrapping_add(YIELD_LINE_HEIGHT);
    }
    let mut line = said(game, game.misc_words[MISC_MOVE_COST]);
    colon_string(&mut line);
    say_number(
        &mut line,
        terrain_fact(game, terrain, terrain::MOVEMENT_OFFSET, page.routine),
    );
    spacer(&mut line, GAP_BEFORE_A_NOTE);
    say_string(
        &mut line,
        &game.text_pool,
        game.misc_words[MISC_DEFENSE_OR_AMBUSH_BONUS],
    );
    colon_string(&mut line);
    plus_string(&mut line);
    let defence = terrain_fact(game, terrain, terrain::DEFENCE_OFFSET, page.routine);
    say_number(&mut line, defence.wrapping_mul(DEFENCE_PERCENT_PER_POINT));
    percent_string(&mut line);
    let info_font = game.fonts.info_large;
    let place = page.at(
        YIELDS_LEFT.wrapping_add(PICTURE_WIDTH),
        line_top.wrapping_add(YIELD_TEXT_LOWERED),
    );
    page.write_white(host, &info_font, page.terminated(&line), place);
}

/// Writes one job's line of yields: the job's expert and what the job yields, what
/// plowing, a road or the coast and a river add, what the terrain's bonus resource adds,
/// and what an expert adds.
fn write_yield_line(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    page: &Page,
    job: i16,
    yielded: i16,
    bonus: i16,
    top: i16,
) {
    let expert = icon(game, job.wrapping_add(EXPERT_PICTURES), page.routine);
    page.draw_picture(host, expert, page.at(YIELDS_LEFT, top));
    let mut pen = TextPen {
        page,
        font: game.fonts.info_large,
        across: YIELDS_LEFT.wrapping_add(PICTURE_WIDTH),
        top,
    };
    let mut line = said(
        game,
        specialty_word(game, job, colonist::NAME_OFFSET, page.routine),
    );
    colon_string(&mut line);
    say_number(&mut line, shown_yield(job, yielded));
    pen.write(host, &line);

    let mut line = [0u8; LINE_BYTES];
    spacer(&mut line, GAP_BEFORE_A_NOTE);
    let improvement = if job <= LAST_PLOWED_JOB {
        MISC_PLOW
    } else if job < FISHERMAN {
        MISC_ROAD
    } else {
        MISC_COAST
    };
    say_string(&mut line, &game.text_pool, game.misc_words[improvement]);
    append_text(&mut line, SLASH, page.routine);
    say_string(&mut line, &game.text_pool, game.misc_words[MISC_RIVER]);
    colon_string(&mut line);
    plus_string(&mut line);
    say_number(&mut line, improvement_adds(job));
    pen.write(host, &line);

    let bonus_adds = resource_bonus(bonus, job);
    if bonus_adds != 0 {
        write_bonus(game, host, &mut pen, job, bonus, bonus_adds);
    }

    let mut line = [0u8; LINE_BYTES];
    spacer(&mut line, GAP_BEFORE_A_NOTE);
    say_string(&mut line, &game.text_pool, game.misc_words[MISC_EXPERT]);
    colon_string(&mut line);
    if job == FARMER || job == FISHERMAN {
        plus_string(&mut line);
        say_number(&mut line, EXPERT_ADDS);
    } else {
        times_string(&mut line);
        say_number(&mut line, DOUBLED);
    }
    pen.write(host, &line);
}

/// Writes what the terrain's bonus resource adds to a job: its picture, its name, and
/// the yield it adds or that it doubles the yield.
fn write_bonus(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    pen: &mut TextPen,
    job: i16,
    bonus: i16,
    bonus_adds: i16,
) {
    let routine = pen.page.routine;
    let mut line = [0u8; LINE_BYTES];
    spacer(&mut line, GAP_BEFORE_A_BONUS);
    pen.write(host, &line);
    let picture = sprite_of(
        &game.map_art.terrain,
        BONUS_SPRITES.wrapping_add(bonus),
        "terrain pictures",
        routine,
    );
    let picture_top = pen.top.wrapping_sub(BONUS_PICTURE_RAISED);
    pen.page
        .draw_picture(host, picture, pen.page.at(pen.across, picture_top));
    pen.across = pen.across.wrapping_add(PICTURE_WIDTH);
    let name = if bonus == PRIME_RESOURCE {
        game.misc_words[MISC_PRIME]
    } else {
        resource_name(game, bonus, routine)
    };
    let mut line = said(game, name);
    colon_string(&mut line);
    if bonus_adds < 0 {
        times_string(&mut line);
        say_number(&mut line, DOUBLED);
    } else {
        let adds = if job == LUMBERJACK {
            bonus_adds.wrapping_mul(DOUBLED)
        } else {
            bonus_adds
        };
        plus_string(&mut line);
        say_number(&mut line, adds);
        if job == FISHERMAN || job == FARMER {
            append_text(&mut line, SLASH, routine);
            say_number(&mut line, adds.wrapping_mul(DOUBLED));
        }
    }
    pen.write(host, &line);
}

/// What the encyclopedia shows a job yields: one more for the farmer and the fisherman,
/// twice as much for the lumberjack.
fn shown_yield(job: i16, yielded: i16) -> i16 {
    match job {
        FARMER | FISHERMAN => yielded.wrapping_add(SHOWN_ONE_MORE),
        LUMBERJACK => yielded.wrapping_mul(DOUBLED),
        _ => yielded,
    }
}

/// What plowing, a road or the coast and a river add to a job's yield.
fn improvement_adds(job: i16) -> i16 {
    i16::from(job == LUMBERJACK) + i16::from(job == FUR_TRAPPER) + 1
}

/// Writes texts one after another along a line of yields.
struct TextPen<'a> {
    page: &'a Page<'a>,
    font: Font,
    /// How far from the frame's left the next text goes.
    across: i16,
    /// How far below the frame's top the line starts.
    top: i16,
}

impl TextPen<'_> {
    fn write(&mut self, host: &mut (impl Drawing + WindowSystem), line: &[u8]) {
        let text = self.page.terminated(line);
        let place = self
            .page
            .at(self.across, self.top.wrapping_add(YIELD_TEXT_LOWERED));
        self.page.write_white(host, &self.font, text, place);
        let width = msget_text_length_1060_6977(host, &self.font, text);
        self.across = self.across.wrapping_add(width);
    }
}

/// A byte of the terrain's facts.
fn terrain_fact(game: &Game, terrain: i16, offset: usize, routine: &str) -> i16 {
    i16::from(table_byte(
        &game.terrain_facts,
        field_position::<TerrainFacts>(terrain, offset),
        routine,
    ))
}

fn terrain_fact_word(game: &Game, terrain: i16, routine: &str) -> i16 {
    table_i16(
        &game.terrain_facts,
        field_position::<TerrainFacts>(terrain, terrain::NAME_OFFSET),
        routine,
    )
}

fn resource_name(game: &Game, bonus: i16, routine: &str) -> i16 {
    match usize::try_from(bonus)
        .ok()
        .and_then(|resource| game.resource_names.get(resource))
    {
        Some(&name) => name,
        None => panic!("{routine} reads the name of resource {bonus}"),
    }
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
    let name = said(game, name);
    write_heading_text(game, host, page, page.terminated(&name), pedia_line)
}

/// Writes a heading as [`write_heading`] does, with `name` in place of a stored text.
fn write_heading_text(
    game: &mut Game,
    host: &mut (impl Drawing + Resources),
    page: &Page,
    name: &[u8],
    pedia_line: i16,
) -> i16 {
    let mut heading = [0u8; LINE_BYTES];
    open_string(&mut heading);
    append_text(&mut heading, name, page.routine);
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

/// The original's `PediaWin_DoUnitArticle`: for the chosen entry, a kind of unit, writes the
/// kind's name and what the encyclopedia's words call units, in parentheses, from the middle
/// of the window's top; below it pictures of the kind, drawn from a colonist made for the
/// purpose and taken away again after; their names; a line of the kind's figures; and the
/// kind's article below those. Nothing is written where no entry is chosen.
///
/// Panics for a kind past the table of unit kinds, and for a heading, a line or an
/// article's name that does not fit the 80 bytes the original writes it in.
#[allow(clippy::too_many_arguments)]
pub fn pedia_win_do_unit_article(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    port: &Port,
    frame: &ChildWindow,
    entries: &mut PediaEntries,
    fonts: PopupFonts,
) {
    let page = Page {
        port,
        frame,
        routine: "PediaWin_DoUnitArticle",
    };
    let (numerator, denominator) = FULL_SIZE;
    host.set_sprite_scale(numerator, denominator);
    let Some(chosen) = pedia_win_current_entry(entries) else {
        return;
    };
    let number = entries.entry(chosen).index;
    let owner = game.header.player_nation();
    let unit = make_fake_unit_2(
        game,
        host,
        controls,
        report,
        COLONISTS_MADE,
        PICTURED_UNIT_SQUARE,
        owner,
        fonts,
    );
    let kind = UnitKind(number as u8);
    let record = &mut game.units.records[unit as usize];
    record.set_orders(Orders::NONE);
    record.set_kind(kind);
    record.set_specialty(UnitSpecialty(colonist::COLONIST as i8));
    let kind_name = kind_name(&game.unit_types, kind, page.routine);
    let heading_bottom = write_heading(game, host, &page, kind_name, UNITS_LINE);

    let mut pen = UnitPen {
        page: &page,
        unit,
        across: UNIT_PICTURES_LEFT,
        down: heading_bottom.wrapping_add(UNIT_GAP_ABOVE_THE_PICTURES),
    };
    let expert = draw_unit_pictures(game, host, &mut pen, kind);
    let names = unit_names_line(game, kind, expert, page.routine);
    write_unit_names(game, host, &mut pen, &names);
    let figures = unit_figures_line(game, kind, page.routine);
    pen.write_line(game, host, &figures);

    let article = Article {
        name_prefix: UNIT_ARTICLE_PREFIX,
        number,
        top: pen.down,
        margin_below: UNIT_ARTICLE_MARGIN_BELOW,
        font: NUMBER_FONT_AT,
    };
    write_article(game, host, &page, &article);
    delete_unit(game, game.header.unit_count().wrapping_sub(1));
    let (numerator_after, denominator_after) = UNIT_ARTICLE_SCALE_AFTER;
    host.set_sprite_scale(numerator_after, denominator_after);
    host.set_sprite_scale(numerator, denominator);
}

/// Where the next of the unit article's pictures and lines goes, and the unit drawn.
struct UnitPen<'a> {
    page: &'a Page<'a>,
    unit: i16,
    across: i16,
    down: i16,
}

impl UnitPen<'_> {
    /// Draws the unit as it now is, without moving on.
    fn draw_unit(&self, game: &mut Game, host: &mut impl Drawing) {
        let place = self
            .page
            .at(self.across, self.down.wrapping_sub(UNIT_PICTURE_RAISED));
        piece_draw(
            game,
            host,
            self.page.port,
            self.unit,
            PIECE_FLAGS,
            place.x,
            place.y,
            PIECE_WITH_DAMAGE_MARK,
        );
    }

    /// Draws the unit and moves on to the next picture's place.
    fn draw_unit_and_move_on(&mut self, game: &mut Game, host: &mut impl Drawing) {
        self.draw_unit(game, host);
        self.across = self.across.wrapping_add(UNIT_PICTURE_STEP);
    }

    fn set_specialty(&self, game: &mut Game, specialty: i16) {
        game.units.records[self.unit as usize].set_specialty(UnitSpecialty(specialty as i8));
    }

    /// Writes a line in white from the start of the row, in the heading's font, and moves
    /// below it.
    fn write_line(&mut self, game: &Game, host: &mut impl Drawing, line: &[u8]) {
        let heading_font = game.fonts.heading;
        let place = self.page.at(self.across, self.down);
        self.page
            .write_white(host, &heading_font, self.page.terminated(line), place);
        self.down = self.move_below_a_line(&heading_font);
    }

    fn move_below_a_line(&self, font: &Font) -> i16 {
        self.down
            .wrapping_add(font_height_1060_695e(font))
            .wrapping_add(GAP_BELOW_THE_HEADING)
    }
}

/// Draws the pictures of a kind of unit. Gives the job of the expert a colonist of the kind
/// is, where its names line names one.
fn draw_unit_pictures(
    game: &mut Game,
    host: &mut impl Drawing,
    pen: &mut UnitPen,
    kind: UnitKind,
) -> Option<i16> {
    if kind == UnitKind::COLONISTS {
        draw_every_colonist(game, host, pen);
        return None;
    }
    if is_named_with_its_expert(kind) {
        let expert = job_of_unit(game, pen.unit);
        pen.set_specialty(game, colonist::COLONIST);
        pen.draw_unit_and_move_on(game, host);
        // A dragoon is drawn as a soldier.
        let shown = if expert == colonist::DRAGOON {
            colonist::SOLDIER
        } else {
            expert
        };
        pen.set_specialty(game, shown);
        pen.draw_unit_and_move_on(game, host);
        return Some(expert);
    }
    pen.draw_unit_and_move_on(game, host);
    if kind == UnitKind::ARTILLERY {
        set_damaged(game, pen.unit, true);
        pen.draw_unit_and_move_on(game, host);
        set_damaged(game, pen.unit, false);
    }
    None
}

/// Draws a colonist of every specialty, sixteen to a row after the first.
fn draw_every_colonist(game: &mut Game, host: &mut impl Drawing, pen: &mut UnitPen) {
    pen.set_specialty(game, PLAIN_COLONIST_PICTURE);
    pen.draw_unit_and_move_on(game, host);
    let mut column = 1;
    for specialty in UNSKILLED_SPECIALTIES {
        pen.set_specialty(game, specialty);
        // BUG(1995) B20: these three are drawn without moving on, each over the last.
        pen.draw_unit(game, host);
        column += 1;
    }
    let experts = (0..=LAST_EXPERT_PICTURED).filter(|job| !JOBS_NOT_PICTURED.contains(job));
    for specialty in experts {
        pen.set_specialty(game, specialty);
        pen.draw_unit_and_move_on(game, host);
        column += 1;
        if column >= COLONISTS_PER_ROW {
            column = 0;
            pen.across = UNIT_PICTURES_LEFT;
            pen.down = pen.down.wrapping_add(UNIT_PICTURE_STEP);
        }
    }
}

fn set_damaged(game: &mut Game, unit: i16, is_damaged: bool) {
    let record = &mut game.units.records[unit as usize];
    let flags = record.condition_flags();
    record.set_condition_flags(if is_damaged {
        flags | DAMAGED_FLAG
    } else {
        flags & !DAMAGED_FLAG
    });
}

fn is_named_with_its_expert(kind: UnitKind) -> bool {
    KINDS_NAMED_WITH_THEIR_EXPERT.contains(&kind)
}

/// The kind's name, and in parentheses the expert it is with or its damaged form.
fn unit_names_line(
    game: &Game,
    kind: UnitKind,
    expert: Option<i16>,
    routine: &str,
) -> [u8; LINE_BYTES] {
    let mut line = said(game, kind_name(&game.unit_types, kind, routine));
    if let Some(expert) = expert {
        space_string(&mut line);
        open_string(&mut line);
        say_misc_word(game, &mut line, MISC_AND);
        space_string(&mut line);
        let expert_name = specialty_word(game, expert, colonist::EXPERT_NAME_OFFSET, routine);
        say_string(&mut line, &game.text_pool, expert_name);
        close_string(&mut line);
    }
    if kind == UnitKind::ARTILLERY {
        space_string(&mut line);
        open_string(&mut line);
        say_misc_word(game, &mut line, MISC_AND);
        space_string(&mut line);
        say_misc_word(game, &mut line, MISC_DAMAGED);
        space_string(&mut line);
        say_string(
            &mut line,
            &game.text_pool,
            kind_name(&game.unit_types, kind, routine),
        );
        append_text(&mut line, CLOSING_PARENTHESIS, routine);
    }
    line
}

/// Writes the names line beside the pictures, then moves below the pictures, back to the
/// start of the row.
fn write_unit_names(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    pen: &mut UnitPen,
    names: &[u8],
) {
    let heading_font = game.fonts.heading;
    let text = pen.page.terminated(names);
    let place = pen.page.at(
        pen.across.wrapping_add(NAMES_ACROSS_FROM_THE_PICTURES),
        pen.down.wrapping_add(NAMES_LOWERED),
    );
    pen.page.write_white(host, &heading_font, text, place);
    pen.down = pen.move_below_a_line(&heading_font);
    msget_text_length_1060_6977(host, &heading_font, text);
    pen.down = pen.down.wrapping_add(GAP_BELOW_THE_UNIT_NAMES);
    pen.across = UNIT_PICTURES_LEFT;
}

/// The kind's strength in combat, with its attack and damage for artillery or its veteran
/// strength for soldiers, its moves, and the cargo it holds if any.
fn unit_figures_line(game: &Game, kind: UnitKind, routine: &str) -> [u8; LINE_BYTES] {
    let figure = |offset| i16::from(unit_type_byte(&game.unit_types, kind, offset, routine));
    let defence = figure(unit_type::DEFENCE_OFFSET);
    let attack = figure(unit_type::ATTACK_OFFSET);
    let mut line = [0u8; LINE_BYTES];
    say_misc_word(game, &mut line, MISC_COMBAT);
    colon_string(&mut line);
    say_number(&mut line, defence);
    if kind == UnitKind::ARTILLERY {
        spacer(&mut line, FIGURE_SPACING);
        open_string(&mut line);
        say_misc_word(game, &mut line, MISC_ATTACK);
        colon_string(&mut line);
        plus_string(&mut line);
        say_number(&mut line, attack.wrapping_sub(defence));
        space_string(&mut line);
        say_misc_word(game, &mut line, MISC_DAMAGED);
        colon_string(&mut line);
        minus_string(&mut line);
        say_number(&mut line, DAMAGED_ARTILLERY_LOSS);
        close_string(&mut line);
    } else if KINDS_WITH_VETERANS.contains(&kind) {
        spacer(&mut line, FIGURE_SPACING);
        open_string(&mut line);
        say_misc_word(game, &mut line, MISC_VETERAN);
        colon_string(&mut line);
        say_number(&mut line, attack.wrapping_mul(3) >> 1);
        close_string(&mut line);
    }
    spacer(&mut line, FIGURE_SPACING);
    say_misc_word(game, &mut line, MISC_MOVES);
    colon_string(&mut line);
    say_number(
        &mut line,
        figure(unit_type::MOVES_OFFSET) / THIRDS_IN_A_MOVE,
    );
    let holds = figure(unit_type::HOLDS_OFFSET);
    if holds > 0 {
        spacer(&mut line, FIGURE_SPACING);
        open_string(&mut line);
        say_misc_word(game, &mut line, MISC_CARGO_HOLDS);
        colon_string(&mut line);
        say_number(&mut line, holds);
        close_string(&mut line);
    }
    line
}

fn say_misc_word(game: &Game, line: &mut [u8], word: usize) {
    say_string(line, &game.text_pool, game.misc_words[word]);
}

//! A colony's picture on the map: its fortification with its flag, and its population and
//! name written over and under it.

use crate::colony::{
    Colony, BUILDINGS_SEEN_OFFSET, NAME_OFFSET, NATION_OFFSET, POPULATION_OFFSET,
    POPULATION_SEEN_OFFSET, STATUS_OFFSET,
};
use crate::colony_facts::colony_has_building;
use crate::drawing::{Font, Port, Sprite};
use crate::game::{Game, ICON_SPRITE_COUNT};
use crate::host::Drawing;
use crate::record::{field_position, table_byte, table_byte_mut};
use crate::text::{terminated_text, write_decimal, LONGEST_NUMBER_BYTES};

const ROUTINE: &str = "FortDraw";

/// The picture is put together on a square of this size, filled with this colour.
const PICTURE_SIZE: i16 = 0x20;
const PICTURE_BACKGROUND: u8 = 0x31;

/// The fortifications, each of which raises the colony's picture one level.
const FORTIFICATIONS: [i16; 3] = [0, 1, 2];
const FIRST_COLONY_PICTURE: i16 = 1;
/// Where the flag goes on the colony's picture, across and down, at each level.
const FLAG_PLACES: [(i16, i16); 4] = [(7, 0), (8, 3), (8, 5), (8, 7)];
const FIRST_NATION_FLAG: i16 = 0x77;
const REBEL_FLAG: i16 = 0x83;

/// A zoom from this many eighths on draws the picture without moving it.
const UNMOVED_ZOOM: i16 = 100;
/// How far left the picture is moved on a map zoomed all the way in; each step out halves it.
const LEFT_SHIFT: i16 = 2;
/// The processor shifts by the count's low five bits alone.
const SHIFT_COUNT_MASK: i16 = 0x1f;

const EIGHTHS: i16 = 8;
const WHOLE_SIZE: (i16, i16) = (1, 1);

const REBEL_MAJORITY: u8 = 0x04;
const REBEL_UNANIMITY: u8 = 0x02;
const REBEL_MAJORITY_COLOR: u8 = 0x0c;
const REBEL_UNANIMITY_COLOR: u8 = 0xfa;

/// Text is centred on the place it is written at.
const CENTRED: i16 = 0x10;
/// The zooms, in eighths, that write text: each range in its own size of font.
const SMALL_TEXT_ZOOMS: std::ops::Range<i16> = 4..6;
const MIDDLE_TEXT_ZOOMS: std::ops::Range<i16> = 6..10;
const LARGE_TEXT_ZOOMS: std::ops::Range<i16> = 10..13;

/// The original's `FortDraw`: draws a colony's picture on a drawing port at `zoom` eighths
/// of its size, with its population and its name on the map's port where they are asked
/// for. A nation that does not own the colony sees the population it saw last, at least
/// one, unless the whole map is shown.
#[allow(clippy::too_many_arguments)]
pub fn fort_draw(
    game: &mut Game,
    drawing: &mut impl Drawing,
    port: &Port,
    colony: i16,
    x: i16,
    y: i16,
    zoom: i16,
    is_population_shown: bool,
    is_name_shown: bool,
) {
    let mut picture = Sprite::EMPTY;
    drawing.init_sprite_sized(&mut picture, PICTURE_SIZE, PICTURE_SIZE, PICTURE_BACKGROUND);
    let owner = colony_byte(game, colony, NATION_OFFSET);
    let level = fortification_level(game, colony);
    drawing.copy_sprite_onto(
        icon_sprite(game, FIRST_COLONY_PICTURE + level as i16),
        &mut picture,
    );
    let population = population_seen(game, colony, owner);

    let across = if zoom < UNMOVED_ZOOM {
        x.wrapping_sub(left_shift(game.map_zoom))
    } else {
        x
    };
    let (flag_across, flag_down) = FLAG_PLACES[level];
    let flag = icon_sprite(game, flag_picture(game, owner));
    drawing.copy_sprite_onto_at(flag, &mut picture, flag_across, flag_down);
    drawing.set_sprite_scale(zoom, EIGHTHS);
    drawing.draw_sprite(&picture, port, across, y);

    drawing.set_text_color(population_color(game, colony));
    if is_population_shown {
        write_population(game, drawing, population, zoom, across, y);
    }
    if is_name_shown {
        drawing.set_text_color(game.text_color);
        write_name(game, drawing, colony, zoom, across, y);
    }
    drawing.set_sprite_scale(WHOLE_SIZE.0, WHOLE_SIZE.1);
    drawing.dispose_sprite(&mut picture);
}

fn colony_byte(game: &Game, colony: i16, offset: usize) -> u8 {
    table_byte(
        &game.colonies,
        field_position::<Colony>(colony, offset),
        ROUTINE,
    )
}

/// Where a nation's entry of a field kept for each nation is in the colony table.
fn nation_entry_position(colony: i16, field_offset: usize, nation: i16) -> i32 {
    field_position::<Colony>(colony, field_offset) + i32::from(nation)
}

fn fortification_level(game: &Game, colony: i16) -> usize {
    FORTIFICATIONS
        .into_iter()
        .filter(|fortification| colony_has_building(game, colony, *fortification) != 0)
        .count()
}

fn icon_sprite(game: &Game, number: i16) -> &Sprite {
    let picture = usize::try_from(number).ok();
    picture
        .and_then(|picture| game.icon_sprites.get(picture))
        .unwrap_or_else(|| {
            panic!("{ROUTINE} draws picture {number} of the {ICON_SPRITE_COUNT} icons")
        })
}

/// The population the viewing nation knows the colony to have, noting one as seen where
/// it has seen none.
fn population_seen(game: &mut Game, colony: i16, owner: u8) -> i16 {
    let viewer = game.header.view_nation();
    let population = i16::from(colony_byte(game, colony, POPULATION_OFFSET) as i8);
    if viewer == i16::from(owner) || game.header.is_whole_map_shown() {
        return population;
    }
    // The original reads the level the viewer saw too, after the picture's level is chosen,
    // and never uses it.
    let level_seen_position = nation_entry_position(colony, BUILDINGS_SEEN_OFFSET, viewer);
    let _ = table_byte(&game.colonies, level_seen_position, ROUTINE);
    let seen_position = nation_entry_position(colony, POPULATION_SEEN_OFFSET, viewer);
    let seen = table_byte_mut(&mut game.colonies, seen_position, ROUTINE);
    if *seen == 0 {
        *seen = 1;
    }
    i16::from(*seen)
}

/// The picture of the flag a colony flies: its owner's, but during the revolution the
/// crown's colonies fly the player's flag and the player's colonies the rebels'.
fn flag_picture(game: &Game, owner: u8) -> i16 {
    let owner = i16::from(owner);
    let header = &game.header;
    if !header.is_independence_declared() {
        return FIRST_NATION_FLAG.wrapping_add(owner);
    }
    if header.player_nation() == owner {
        return REBEL_FLAG;
    }
    let flown = if header.mother_country() == owner {
        header.player_nation()
    } else {
        owner
    };
    FIRST_NATION_FLAG.wrapping_add(flown)
}

fn left_shift(map_zoom: i16) -> i16 {
    let shift = map_zoom & SHIFT_COUNT_MASK;
    (i32::from(LEFT_SHIFT) >> shift) as i16
}

/// The colour of the population: the game's text colour, unless most of the colony are
/// rebels, and another where all of them are.
fn population_color(game: &Game, colony: i16) -> u8 {
    let status = colony_byte(game, colony, STATUS_OFFSET);
    if status & REBEL_MAJORITY == 0 {
        return game.text_color;
    }
    if status & REBEL_UNANIMITY == 0 {
        return REBEL_MAJORITY_COLOR;
    }
    REBEL_UNANIMITY_COLOR
}

fn write_population(
    game: &Game,
    drawing: &mut impl Drawing,
    population: i16,
    zoom: i16,
    across: i16,
    down: i16,
) {
    let fonts = &game.fonts;
    let Some(font) = font_for_zoom(zoom, [&fonts.info_small, &fonts.tiny, &fonts.report_small])
    else {
        return;
    };
    let mut number_bytes = [0; LONGEST_NUMBER_BYTES];
    let digits = write_decimal(i32::from(population), &mut number_bytes);
    let view = &game.view;
    let middle_across = (view.square_width >> 1).wrapping_add(across);
    let middle_down = (view.square_height >> 1).wrapping_add(down);
    let map_port = &game.map_drawing.port;
    drawing.draw_text(map_port, font, digits, middle_across, middle_down, CENTRED);
}

fn write_name(
    game: &Game,
    drawing: &mut impl Drawing,
    colony: i16,
    zoom: i16,
    across: i16,
    down: i16,
) {
    let fonts = &game.fonts;
    let Some(font) = font_for_zoom(zoom, [&fonts.tiny, &fonts.report_small, &fonts.title]) else {
        return;
    };
    let name = terminated_text(&game.colonies[colony as usize].0, NAME_OFFSET, ROUTINE);
    let view = &game.view;
    let middle_across = (view.square_width >> 1).wrapping_add(across);
    let below = view.square_height.wrapping_add(down);
    let map_port = &game.map_drawing.port;
    drawing.draw_text(map_port, font, name, middle_across, below, CENTRED);
}

/// The font of the zoom's range, smallest first, or none at a zoom that writes no text.
fn font_for_zoom(zoom: i16, by_size: [&Font; 3]) -> Option<&Font> {
    let [small, middle, large] = by_size;
    if SMALL_TEXT_ZOOMS.contains(&zoom) {
        return Some(small);
    }
    if MIDDLE_TEXT_ZOOMS.contains(&zoom) {
        return Some(middle);
    }
    if LARGE_TEXT_ZOOMS.contains(&zoom) {
        return Some(large);
    }
    None
}

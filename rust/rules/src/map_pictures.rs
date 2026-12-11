//! Drawing the pictures a map square is made of onto the map's drawing port.

use crate::drawing::{Port, Sprite};
use crate::drawn_square::tile_neighbor_clear;
use crate::game::Game;
use crate::host::Drawing;

pub const TERRAIN_SPRITE_COUNT: usize = 0xbe;
pub const EDGE_SPRITE_COUNT: usize = 0x10;
pub const BASE_SPRITE_COUNT: usize = 0x1b;
pub const OVERLAY_SPRITE_COUNT: usize = 0x2c;
/// How many overlays a square can have, one byte each in the seam block.
pub const OVERLAYS_PER_SQUARE: usize = 4;

/// The pictures the map is drawn from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapArt {
    /// The pictures drawn over the ground: forests, hills, mountains, rivers, roads, bonus
    /// resources and water.
    pub terrain: [Sprite; TERRAIN_SPRITE_COUNT],
    /// The edges of what the viewing nation has seen, by the sides left unseen.
    pub edges: [Sprite; EDGE_SPRITE_COUNT],
    /// The ground a square is drawn on before its overlays.
    pub bases: [Sprite; BASE_SPRITE_COUNT],
    pub overlays: [Sprite; OVERLAY_SPRITE_COUNT],
}

impl MapArt {
    /// The pictures before any are loaded.
    pub const EMPTY: MapArt = MapArt {
        terrain: [Sprite::EMPTY; TERRAIN_SPRITE_COUNT],
        edges: [Sprite::EMPTY; EDGE_SPRITE_COUNT],
        bases: [Sprite::EMPTY; BASE_SPRITE_COUNT],
        overlays: [Sprite::EMPTY; OVERLAY_SPRITE_COUNT],
    };
}

/// Where the map square being drawn goes on the map's drawing port.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MapDrawing {
    /// The picture of the map that the map window is drawn from.
    pub port: Port,
    /// How far the square's pictures are moved across and down within the square.
    pub picture_shift_across: u8,
    pub picture_shift_down: u8,
    /// Where the square is on the port.
    pub square_across: i16,
    pub square_down: i16,
    /// Which square of the map it is.
    pub square_column: i16,
    pub square_row: i16,
    /// Where the square's overlay numbers are in the seam block.
    pub overlay_position: usize,
}

impl MapDrawing {
    fn picture_across(&self) -> i16 {
        i16::from(self.picture_shift_across).wrapping_add(self.square_across)
    }

    fn picture_down(&self) -> i16 {
        i16::from(self.picture_shift_down).wrapping_add(self.square_down)
    }
}

fn picture_in<'art>(
    pictures: &'art [Sprite],
    number: usize,
    routine: &str,
    kind_of_picture: &str,
) -> &'art Sprite {
    pictures.get(number).unwrap_or_else(|| {
        panic!(
            "{routine} draws {kind_of_picture} picture {number} of {}",
            pictures.len()
        )
    })
}

/// Draws a picture where the map square being drawn goes on the map's drawing port.
fn draw_on_square(game: &Game, host: &mut impl Drawing, picture: &Sprite) {
    let drawing = &game.map_drawing;
    host.draw_sprite(
        picture,
        &drawing.port,
        drawing.picture_across(),
        drawing.picture_down(),
    );
}

/// Draws a picture of terrain where the map square being drawn goes, not moved within it.
pub(crate) fn draw_terrain_picture_unmoved(
    game: &Game,
    host: &mut impl Drawing,
    kind: usize,
    routine: &str,
) {
    let picture = picture_in(&game.map_art.terrain, kind, routine, "terrain");
    let drawing = &game.map_drawing;
    host.draw_sprite(
        picture,
        &drawing.port,
        drawing.square_across,
        drawing.square_down,
    );
}

/// The original's `GenerateTerrainSprite`: draws the picture of a kind of terrain on a port
/// at a place.
pub fn generate_terrain_sprite(
    game: &Game,
    host: &mut impl Drawing,
    port: &Port,
    kind: u8,
    across: i16,
    down: i16,
) {
    let picture = picture_in(
        &game.map_art.terrain,
        usize::from(kind),
        "GenerateTerrainSprite",
        "terrain",
    );
    host.draw_sprite(picture, port, across, down);
}

/// The original's `draw_terrain_sprite`: draws the picture of a kind of terrain on the map
/// square being drawn.
pub fn draw_terrain_sprite(game: &Game, host: &mut impl Drawing, kind: u8) {
    let picture = picture_in(
        &game.map_art.terrain,
        usize::from(kind),
        "draw_terrain_sprite",
        "terrain",
    );
    draw_on_square(game, host, picture);
}

/// The original's `draw_neighbor_sprite`: draws the edge of what the viewing nation has
/// seen on the map square being drawn, for the sides whose neighbour it has not seen, if any.
pub fn draw_neighbor_sprite(game: &Game, host: &mut impl Drawing) {
    let unseen_sides = tile_neighbor_clear(game);
    if unseen_sides == 0 {
        return;
    }
    let picture = picture_in(
        &game.map_art.edges,
        unseen_sides as usize,
        "draw_neighbor_sprite",
        "edge",
    );
    draw_on_square(game, host, picture);
}

/// The overlay numbers of the square whose start in the seam block is given.
fn overlays_at(game: &Game, start: usize, routine: &str) -> [i8; OVERLAYS_PER_SQUARE] {
    let seams = game
        .seam_block
        .as_deref()
        .unwrap_or_else(|| panic!("{routine} reads the seam block before there is one"));
    let bytes = seams
        .get(start..start + OVERLAYS_PER_SQUARE)
        .unwrap_or_else(|| {
            panic!(
                "{routine} reads bytes {start} to {} of a seam block of {}",
                start + OVERLAYS_PER_SQUARE - 1,
                seams.len()
            )
        });
    std::array::from_fn(|overlay| bytes[overlay] as i8)
}

fn draw_overlays(
    game: &Game,
    overlays: [i8; OVERLAYS_PER_SQUARE],
    routine: &str,
    mut draw: impl FnMut(&Sprite),
) {
    for overlay in overlays {
        let Ok(overlay) = usize::try_from(overlay) else {
            continue;
        };
        draw(picture_in(
            &game.map_art.overlays,
            overlay,
            routine,
            "overlay",
        ));
    }
}

/// The original's `draw_tile_with_overlays`: draws a ground on the map square being drawn,
/// then each of the square's overlays that the seam block names; a number below nought
/// names none.
pub fn draw_tile_with_overlays(game: &Game, host: &mut impl Drawing, kind: u8) {
    const ROUTINE: &str = "draw_tile_with_overlays";

    let ground = picture_in(&game.map_art.bases, usize::from(kind), ROUTINE, "ground");
    draw_on_square(game, host, ground);
    let overlays = overlays_at(game, game.map_drawing.overlay_position, ROUTINE);
    draw_overlays(game, overlays, ROUTINE, |picture| {
        draw_on_square(game, host, picture)
    });
}

/// The original's `GenerateTerrainTile`: draws a ground at a place in a port, then each of
/// the overlays the seam block names for a square of the map; a number below nought names
/// none.
#[allow(clippy::too_many_arguments)]
pub fn generate_terrain_tile(
    game: &Game,
    host: &mut impl Drawing,
    port: &Port,
    kind: u8,
    x: i16,
    y: i16,
    column: i16,
    row: i16,
) {
    const ROUTINE: &str = "GenerateTerrainTile";

    let ground = picture_in(&game.map_art.bases, usize::from(kind), ROUTINE, "ground");
    host.draw_sprite(ground, port, x, y);
    let overlays = overlays_at(game, square_seams_start(game, column, row), ROUTINE);
    draw_overlays(game, overlays, ROUTINE, |picture| {
        host.draw_sprite(picture, port, x, y);
    });
}

/// Where a square's overlay numbers start in the seam block. The original adds the column's
/// and the row's start to a pointer at 16 bits, so the place is whatever that sum wraps to.
fn square_seams_start(game: &Game, column: i16, row: i16) -> usize {
    let sides = OVERLAYS_PER_SQUARE as i16;
    let column_start = column.wrapping_mul(sides);
    let row_start = game.map_size.width.wrapping_mul(sides).wrapping_mul(row);
    usize::from((column_start as u16).wrapping_add(row_start as u16))
}

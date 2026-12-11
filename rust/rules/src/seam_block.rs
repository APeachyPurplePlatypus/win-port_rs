//! The seam block: for each side of each map square, which overlay softens the seam where
//! the square meets a square of another terrain.

use crate::directions::SIDE_COUNT;
use crate::drawn_square::scan_ocean;
use crate::game::Game;
use crate::map_planes::{map_get, ARCTIC, OCEAN, SEA_LANE};

const ROUTINE: &str = "SetupDitherMap";
const TERRAIN_KIND_MASK: u8 = 0x1f;
/// A side with no seam drawn on it.
const NO_SEAM: u8 = 0xff;
/// What the ocean scan answers for water with no land around it.
const NO_TERRAIN_DRAWN: i16 = -1;
/// Land of the same place in its band of eight terrains is drawn without a seam.
const TERRAINS_IN_A_BAND: i16 = 8;
/// The overlays of seams: one for each side of each place in a band, then of arctic, of
/// the ocean beside a sea lane and of a sea lane beside the ocean.
const SEAMS_OF_A_PLACE: i16 = SIDE_COUNT as i16;
const ARCTIC_SEAMS: u8 = 0x20;
const OCEAN_BESIDE_SEA_LANE_SEAMS: u8 = 0x24;
const SEA_LANE_BESIDE_OCEAN_SEAMS: u8 = 0x28;

/// The original's `SetupDitherMap`: makes the seam block for the map, the first time, and
/// notes in it the seam each side of each square shows, square by square along each row.
pub fn setup_dither_map(game: &mut Game) {
    let size = game.map_size;
    let side_count = i32::from(size.width) * i32::from(size.height) * SIDE_COUNT as i32;
    let side_count = usize::try_from(side_count)
        .unwrap_or_else(|_| panic!("{ROUTINE} asks for a seam block of {side_count} bytes"));
    let mut seams = game
        .seam_block
        .take()
        .unwrap_or_else(|| vec![0; side_count]);
    assert!(
        side_count <= seams.len(),
        "{ROUTINE} writes {side_count} bytes into a seam block of {}",
        seams.len()
    );
    let mut place = 0;
    for y in 0..size.height {
        for x in 0..size.width {
            for side in 0..SIDE_COUNT {
                seams[place] = seam_on_side(game, x, y, side);
                place += 1;
            }
        }
    }
    game.seam_block = Some(seams);
}

fn seam_on_side(game: &mut Game, x: i16, y: i16, side: usize) -> u8 {
    let ground = terrain_kind(game, x, y);
    let column = x.wrapping_add(i16::from(game.steps.side_column_steps[side]));
    let row = y.wrapping_add(i16::from(game.steps.side_row_steps[side]));
    let size = game.map_size;
    let is_on_map = column >= 0 && column < size.width && row >= 0 && row < size.height;
    if !is_on_map {
        return NO_SEAM;
    }
    let neighbour = terrain_kind(game, column, row);
    let side = side as u8;
    match neighbour {
        _ if neighbour == ground => NO_SEAM,
        ARCTIC => ARCTIC_SEAMS + side,
        OCEAN if ground < OCEAN => {
            let drawn_as = i16::from(scan_ocean(game, column, row));
            seam_of_drawn_terrain(drawn_as, ground, side)
        }
        OCEAN if ground == SEA_LANE => SEA_LANE_BESIDE_OCEAN_SEAMS + side,
        SEA_LANE if ground == OCEAN => OCEAN_BESIDE_SEA_LANE_SEAMS + side,
        _ if neighbour < ARCTIC => seam_of_land(i16::from(neighbour), ground, side),
        _ => NO_SEAM,
    }
}

fn terrain_kind(game: &Game, x: i16, y: i16) -> u8 {
    map_get(game, x, y) & TERRAIN_KIND_MASK
}

/// The seam beside land of another place in its band; the place of land the ocean scan
/// draws water as may be any number it answers.
fn seam_of_land(land: i16, ground: u8, side: u8) -> u8 {
    let place_in_band = land % TERRAINS_IN_A_BAND;
    if place_in_band == i16::from(ground) % TERRAINS_IN_A_BAND {
        return NO_SEAM;
    }
    (place_in_band * SEAMS_OF_A_PLACE + i16::from(side)) as u8
}

/// The seam beside water that the ocean scan draws as a terrain.
fn seam_of_drawn_terrain(drawn_as: i16, ground: u8, side: u8) -> u8 {
    let arctic = i16::from(ARCTIC);
    if drawn_as == NO_TERRAIN_DRAWN || drawn_as > arctic {
        return NO_SEAM;
    }
    if drawn_as == arctic {
        return ARCTIC_SEAMS + side;
    }
    seam_of_land(drawn_as, ground, side)
}

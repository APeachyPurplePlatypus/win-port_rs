//! The steps that make a new map give the same results as the original ones.

use colonization_rules::game::Game;
use colonization_rules::map::MapSize;
use colonization_rules::map_making::ocean;
use original_check::{assert_matches_original, pattern_byte};

/// Matches `oracle/groups/map_making.c`.
const PLANE_BYTES: usize = 4176;
const TERRAIN_PATTERN_SALT: usize = 89;
const OCEAN: u8 = 0x19;
const NOT_OCEAN: u8 = 0x18;
const CORNERS: [(i16, i16); 4] = [(-1, -1), (-1, 1), (1, -1), (1, 1)];

fn terrain_without_water() -> Vec<u8> {
    (0..PLANE_BYTES)
        .map(|position| pattern_byte(position, TERRAIN_PATTERN_SALT))
        .map(|byte| if byte == OCEAN { NOT_OCEAN } else { byte })
        .collect()
}

fn position_of(map_size: MapSize, x: i16, y: i16) -> usize {
    (i32::from(y) * i32::from(map_size.width) + i32::from(x)) as usize
}

/// Squares off the map on each side and at its border, squares just inside each border and
/// in the middle, on a map as large as the plane and a smaller one; for the squares on the
/// map, every pattern of water at the four corners.
///
/// Left out: water at a corner that is not a square of the plane's rows, which the case
/// cannot say; and the last square of the last row but one of the larger map, whose
/// south-east corner is one byte past the plane, which the port refuses, as the test
/// after this one shows.
#[test]
fn ocean_matches_the_original() {
    const MAP_SIZES: [MapSize; 2] = [
        MapSize {
            width: 58,
            height: 72,
        },
        MapSize {
            width: 40,
            height: 30,
        },
    ];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for map_size in MAP_SIZES {
        let columns = [
            -1,
            0,
            1,
            20,
            map_size.width - 2,
            map_size.width - 1,
            map_size.width,
        ];
        let rows = [
            -1,
            0,
            1,
            14,
            map_size.height - 2,
            map_size.height - 1,
            map_size.height,
        ];
        for x in columns {
            for y in rows {
                let is_on_map =
                    (1..map_size.width).contains(&x) && (1..map_size.height).contains(&y);
                let corner_patterns = if is_on_map { 0..16u8 } else { 0..1 };
                for water_corners in corner_patterns {
                    let is_water_at = |corner: usize| water_corners & (1 << corner) != 0;
                    let corner_rows_are_in_the_plane = y + 1 < 72;
                    if water_corners != 0 && !corner_rows_are_in_the_plane {
                        continue;
                    }
                    if is_on_map && position_of(map_size, x + 1, y + 1) >= PLANE_BYTES && y + 1 < 72
                    {
                        continue;
                    }
                    for number in [map_size.width, map_size.height, x, y] {
                        oracle_input.extend(number.to_le_bytes());
                    }
                    for corner in 0..CORNERS.len() {
                        oracle_input.extend(i16::from(is_water_at(corner)).to_le_bytes());
                    }

                    let mut game = Game::blank();
                    game.map_size = map_size;
                    game.map.terrain = terrain_without_water();
                    for (corner, (across, down)) in CORNERS.into_iter().enumerate() {
                        if is_water_at(corner) {
                            game.map.terrain[position_of(map_size, x + across, y + down)] = OCEAN;
                        }
                    }
                    ported_results.extend(ocean(&mut game, x, y).to_le_bytes());
                    ported_results.extend(&game.map.terrain);
                }
            }
        }
    }
    assert_matches_original("ocean", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "buffer_get reads byte 4176 of a map plane that holds 4176")]
fn a_corner_one_byte_past_the_plane_is_refused() {
    let mut game = Game::blank();
    game.map_size = MapSize {
        width: 58,
        height: 72,
    };
    game.map.terrain = terrain_without_water();
    ocean(&mut game, 57, 70);
}

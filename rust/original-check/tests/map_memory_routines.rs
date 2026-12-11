//! The routines that give the map's planes their memory, and lock and unlock it, give the
//! same results as the original ones.
//!
//! The oracle links stand-ins for the host's memory calls that always succeed, as the port's
//! planes always do. The port holds the planes itself and keeps no handle or lock: the
//! comparisons are of whether each plane has its block and is locked once given one, and of
//! the planes' bytes, which locking and unlocking leave as they are.

use colonization_rules::game::Game;
use colonization_rules::map::MapSize;
use colonization_rules::map_memory::*;
use colonization_rules::map_planes::MapPlanes;
use original_check::{assert_matches_original, pattern_byte};

/// Matches `oracle/groups/map_memory.c`.
const PLANE_BYTES: usize = 64;
const PLANE_PATTERN_SALT: usize = 517;

/// The original's map, maps of no squares and of one, maps whose count of squares nears
/// the most 16 bits hold, and a map of a negative width, each the big map and not.
///
/// Left out: counts of squares past what 16 bits hold, which wrap in the original and not
/// in the oracle's wider `int`; and a negative count on a map that is not the big one,
/// which the port refuses.
#[test]
fn allocate_map_memory_matches_the_original() {
    const SIZES: [(i16, i16); 5] = [(58, 72), (0, 0), (1, 1), (200, 163), (100, 100)];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let cases = SIZES
        .iter()
        .flat_map(|&(width, height)| [(width, height, 0), (width, height, 1)])
        .chain([(-58, 72, 1)]);
    for (width, height, big) in cases {
        for number in [width, height, big] {
            oracle_input.extend(number.to_le_bytes());
        }
        let mut game = Game::blank();
        game.map_size = MapSize { width, height };
        ported_results.extend(allocate_map_memory(&mut game, big).to_le_bytes());
        ported_results.extend(game.map_bytes.to_le_bytes());
        ported_results.extend(game.view_pixel_width.to_le_bytes());
        ported_results.extend(game.view_pixel_height.to_le_bytes());
        for plane in planes_of(&game.map) {
            let is_given = u8::from(plane.len() == game.map_bytes as usize);
            ported_results.extend([is_given, is_given]);
        }
    }
    assert_matches_original("allocate_map_memory", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "allocate_map_memory asks for map planes of 4294963120 bytes")]
fn a_negative_count_of_squares_stops_allocate_map_memory() {
    let mut game = Game::blank();
    game.map_size = MapSize {
        width: -58,
        height: 72,
    };
    allocate_map_memory(&mut game, 0);
}

fn planes_of(map: &MapPlanes) -> [&Vec<u8>; 4] {
    [&map.terrain, &map.features, &map.continents, &map.sites]
}

/// Every combination of planes locked and not, for each routine that locks or unlocks one.
#[test]
fn locking_and_unlocking_the_planes_matches_the_original() {
    let routines: [(&str, fn()); 8] = [
        ("map_plane0_lock", map_plane0_lock),
        ("map_plane1_lock", map_plane1_lock),
        ("map_plane2_lock", map_plane2_lock),
        ("map_plane3_lock", map_plane3_lock),
        ("map_plane3_unlock", map_plane3_unlock),
        ("map_free", map_free),
        ("feature_free", feature_free),
        ("continent_free", continent_free),
    ];
    for (name, lock_or_unlock) in routines {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for locked in 0..16u8 {
            oracle_input.extend((0..4).map(|plane| (locked >> plane) & 1));
            let mut game = Game::blank();
            game.map = patterned_planes();
            lock_or_unlock();
            for plane in planes_of(&game.map) {
                ported_results.extend(plane);
            }
        }
        assert_matches_original(name, &oracle_input, &ported_results);
    }
}

fn patterned_planes() -> MapPlanes {
    let pattern: Vec<u8> = (0..4 * PLANE_BYTES)
        .map(|position| pattern_byte(position, PLANE_PATTERN_SALT))
        .collect();
    let mut planes = MapPlanes::with_byte_count(PLANE_BYTES);
    for (plane, bytes) in [
        &mut planes.terrain,
        &mut planes.features,
        &mut planes.continents,
        &mut planes.sites,
    ]
    .into_iter()
    .zip(pattern.chunks(PLANE_BYTES))
    {
        plane.copy_from_slice(bytes);
    }
    planes
}

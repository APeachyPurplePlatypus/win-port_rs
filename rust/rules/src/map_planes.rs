//! The map itself: four planes of one byte for each square.
//!
//! The original keeps each plane in a block of memory it locks on first use; here the planes
//! are always at hand, and locking is left to whoever holds the memory.

use crate::colony::{self, Colony};
use crate::game::Game;
use crate::map::{map_check, map_index_in_range, on_map, MapSize};
use crate::nation::{Nation, EUROPEAN_NATION_COUNT, TREATIES_OFFSET};
use crate::record::{field_position, table_byte};
use crate::terrain::terrain_type;
use crate::unit::{self, Unit};

/// The four planes, each holding one byte for every square, row after row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapPlanes {
    /// What kind of terrain each square is.
    pub terrain: Vec<u8>,
    /// What has been found or built on each square, one bit each.
    pub features: Vec<u8>,
    /// Which body of land or water each square belongs to, in the low four bits.
    pub continents: Vec<u8>,
    pub sites: Vec<u8>,
}

impl MapPlanes {
    /// No map: every plane is empty, as before the original allocates them.
    pub fn empty() -> MapPlanes {
        MapPlanes::with_byte_count(0)
    }

    /// Four zeroed planes of `byte_count` bytes each.
    pub fn with_byte_count(byte_count: usize) -> MapPlanes {
        MapPlanes {
            terrain: vec![0; byte_count],
            features: vec![0; byte_count],
            continents: vec![0; byte_count],
            sites: vec![0; byte_count],
        }
    }
}

/// The original stops looking at this row whatever the map's height is.
const ROWS_FEATURE_GET_ALLOWS: i16 = 72;
const REGION_MASK: u8 = 0x0f;

/// The feature bit of a square that has a unit on it.
pub const UNIT_FEATURE: u8 = 0x01;
/// The feature bit of a square that has a colony or a native settlement on it.
pub const SETTLEMENT_FEATURE: u8 = 0x02;
pub const ROAD_FEATURE: u8 = 0x08;
const PLOWED_FEATURE: u8 = 0x40;
const OWNER_SHIFT: u32 = 4;
const OWNER_FOR_NOBODY: u8 = 15;
const NOBODY: i8 = -1;
const NO_REGION: i16 = -1;

const TERRAIN_KIND_MASK: u8 = 0x1f;
pub const FIRST_FOREST: u8 = 8;
pub const ARCTIC: u8 = 24;
pub const OCEAN: u8 = 25;
pub const SEA_LANE: u8 = 26;

/// Where a square's byte is in a plane. The original adds the column and the row's start to
/// a 16-bit pointer without checking either, so the place is whatever those sums wrap to.
pub(crate) fn position_of_square(map_size: MapSize, x: i16, y: i16) -> u16 {
    let row_start = y.wrapping_mul(map_size.width);
    (x as u16).wrapping_add(row_start as u16)
}

fn square_byte(plane: &[u8], map_size: MapSize, x: i16, y: i16, routine: &str) -> u8 {
    let position = usize::from(position_of_square(map_size, x, y));
    assert!(
        position < plane.len(),
        "{routine} reads byte {position} of a map plane that holds {}",
        plane.len()
    );
    plane[position]
}

fn square_byte_mut<'plane>(
    plane: &'plane mut [u8],
    map_size: MapSize,
    x: i16,
    y: i16,
    routine: &str,
) -> &'plane mut u8 {
    let position = usize::from(position_of_square(map_size, x, y));
    assert!(
        position < plane.len(),
        "{routine} points at byte {position} of a map plane that holds {}",
        plane.len()
    );
    &mut plane[position]
}

/// The original's `map_get`: a square's terrain byte, or zero for a square off the map.
pub fn map_get(game: &Game, x: i16, y: i16) -> u8 {
    if !map_index_in_range(game.map_size, x, y) {
        return 0;
    }
    square_byte(&game.map.terrain, game.map_size, x, y, "map_get")
}

/// The original's `map_loc`: a square's terrain byte, to be changed. The square is not
/// checked.
pub fn map_loc(game: &mut Game, x: i16, y: i16) -> &mut u8 {
    square_byte_mut(&mut game.map.terrain, game.map_size, x, y, "map_loc")
}

/// The original's `feature_get`: a square's feature byte, or zero for a row before the
/// first or past the seventy-second. The column and the map's own height are not checked.
pub fn feature_get(game: &Game, x: i16, y: i16) -> u8 {
    if !(0..ROWS_FEATURE_GET_ALLOWS).contains(&y) {
        return 0;
    }
    square_byte(&game.map.features, game.map_size, x, y, "feature_get")
}

/// The original's `feature_loc`: a square's feature byte, to be changed. The square is not
/// checked.
pub fn feature_loc(game: &mut Game, x: i16, y: i16) -> &mut u8 {
    square_byte_mut(&mut game.map.features, game.map_size, x, y, "feature_loc")
}

/// The original's `feature_set`: sets the given bits of a square's feature byte, or clears
/// them. A square off the map is left alone.
pub fn feature_set(game: &mut Game, x: i16, y: i16, bits: i16, is_set: bool) {
    if !map_index_in_range(game.map_size, x, y) {
        return;
    }
    let features = feature_loc(game, x, y);
    if is_set {
        *features |= bits as u8;
    } else {
        *features &= !(bits as u8);
    }
}

/// The original's `map_plane1_test_bits`: whether a square inside the map's border has any
/// of the given bits of its feature byte set.
pub fn map_plane1_test_bits(game: &Game, x: i16, y: i16, bits: u8) -> bool {
    on_map(game.map_size, x, y) && feature_get(game, x, y) & bits != 0
}

/// The original's `continent_get`: a square's continent byte, or zero for a square off the
/// map.
pub fn continent_get(game: &Game, x: i16, y: i16) -> u8 {
    if !map_index_in_range(game.map_size, x, y) {
        return 0;
    }
    square_byte(&game.map.continents, game.map_size, x, y, "continent_get")
}

/// The original's `continent_loc`: a square's continent byte, to be changed. The square is
/// not checked.
pub fn continent_loc(game: &mut Game, x: i16, y: i16) -> &mut u8 {
    square_byte_mut(
        &mut game.map.continents,
        game.map_size,
        x,
        y,
        "continent_loc",
    )
}

/// The original's `continent_at`: the number of the body of land or water a square belongs
/// to, zero for a square off the map.
pub fn continent_at(game: &Game, x: i16, y: i16) -> u8 {
    continent_get(game, x, y) & REGION_MASK
}

/// The original's `square_region_set`: records which body of land or water a square
/// belongs to, keeping the rest of its continent byte. A square off the map is left alone.
pub fn square_region_set(game: &mut Game, x: i16, y: i16, region: i16) {
    if !map_index_in_range(game.map_size, x, y) {
        return;
    }
    let continent = continent_loc(game, x, y);
    *continent = (*continent & !REGION_MASK) | (region as u8 & REGION_MASK);
}

/// The original's `site_get`: a square's site byte, or zero for a square off the map.
pub fn site_get(game: &Game, x: i16, y: i16) -> u8 {
    if !map_index_in_range(game.map_size, x, y) {
        return 0;
    }
    square_byte(&game.map.sites, game.map_size, x, y, "site_get")
}

/// The original's `site_loc`: a square's site byte, to be changed. The square is not
/// checked.
pub fn site_loc(game: &mut Game, x: i16, y: i16) -> &mut u8 {
    square_byte_mut(&mut game.map.sites, game.map_size, x, y, "site_loc")
}

/// The original's `site_routine`: does nothing. The 1995 program keeps it only as an entry
/// of its cheat menu.
pub fn site_routine() {}

/// The original's `terrain_is_ocean`: whether a square inside the map's border is open
/// water, ocean or sea lane.
pub fn terrain_is_ocean(game: &Game, x: i16, y: i16) -> bool {
    if !on_map(game.map_size, x, y) {
        return false;
    }
    let terrain_kind = map_get(game, x, y) & TERRAIN_KIND_MASK;
    terrain_kind == OCEAN || terrain_kind == SEA_LANE
}

/// The original's `land_region_at`: the number of the body of land a square belongs to, or
/// -1 for water, for the map's border and for a square off the map.
pub fn land_region_at(game: &Game, x: i16, y: i16) -> i16 {
    let is_land_inside_border = on_map(game.map_size, x, y) && !terrain_is_ocean(game, x, y);
    if !is_land_inside_border {
        return NO_REGION;
    }
    i16::from(continent_at(game, x, y))
}

/// The original's `terrain_at`: the kind of terrain on a square, with hills and mountains
/// given their own numbers. The map's border and everything off the map count as ocean.
pub fn terrain_at(game: &Game, x: i16, y: i16) -> i16 {
    if !on_map(game.map_size, x, y) {
        return i16::from(OCEAN);
    }
    terrain_type(i16::from(map_get(game, x, y)))
}

/// The original's `owner_of`: the nation that holds a square, or -1 when nobody does. A
/// square off the map is held by the first nation, because its continent byte reads as zero.
pub fn owner_of(game: &Game, x: i16, y: i16) -> i8 {
    let owner = continent_get(game, x, y) >> OWNER_SHIFT;
    if owner == OWNER_FOR_NOBODY {
        return NOBODY;
    }
    owner as i8
}

/// The original's `owner_set`: records which nation holds a square inside the map's border,
/// keeping the rest of its continent byte. Only the nation's low four bits are kept.
pub fn owner_set(game: &mut Game, x: i16, y: i16, nation: i16) {
    if !on_map(game.map_size, x, y) {
        return;
    }
    let continent = continent_loc(game, x, y);
    *continent = (*continent & REGION_MASK) | ((nation as u8 & REGION_MASK) << OWNER_SHIFT);
}

/// The nation that holds a square inside the map's border when the square has any of the
/// given features, and nobody otherwise.
fn owner_where_featured(game: &Game, x: i16, y: i16, features: u8) -> i16 {
    let is_featured = on_map(game.map_size, x, y) && feature_get(game, x, y) & features != 0;
    if !is_featured {
        return i16::from(NOBODY);
    }
    i16::from(owner_of(game, x, y))
}

fn is_european(nation: i16) -> bool {
    (0..i16::from(EUROPEAN_NATION_COUNT)).contains(&nation)
}

/// The original's `is_city`: the nation whose colony or native settlement is on a square,
/// or -1 when there is none.
pub fn is_city(game: &Game, x: i16, y: i16) -> i16 {
    owner_where_featured(game, x, y, SETTLEMENT_FEATURE)
}

/// The original's `is_colony`: the European power whose colony is on a square, or -1 when
/// there is none.
pub fn is_colony(game: &Game, x: i16, y: i16) -> i16 {
    let owner = is_city(game, x, y);
    if owner >= i16::from(EUROPEAN_NATION_COUNT) {
        return i16::from(NOBODY);
    }
    owner
}

/// The original's `is_village`: the tribe's nation whose settlement is on a square, or -1
/// when there is none.
pub fn is_village(game: &Game, x: i16, y: i16) -> i16 {
    let owner = is_city(game, x, y);
    if owner < i16::from(EUROPEAN_NATION_COUNT) {
        return i16::from(NOBODY);
    }
    owner
}

/// The original's `is_unit`: the nation whose units are on a square, or -1 when there are
/// none or the square is off the map. Unlike its siblings it also looks at the map's border.
pub fn is_unit(game: &Game, x: i16, y: i16) -> i16 {
    let has_unit =
        map_index_in_range(game.map_size, x, y) && feature_get(game, x, y) & UNIT_FEATURE != 0;
    if !has_unit {
        return i16::from(NOBODY);
    }
    i16::from(owner_of(game, x, y))
}

/// The treaty flag [`is_hostile`] looks for.
const HOSTILITY_FLAG: u8 = 0x40;

/// The original's `is_hostile`: the European power that holds a square with a road or a
/// plowed field and that `nation` holds its treaty with to be hostile, or -1. `nation` is
/// not checked.
pub fn is_hostile(game: &Game, x: i16, y: i16, nation: i16) -> i16 {
    let is_improved = map_index_in_range(game.map_size, x, y)
        && feature_get(game, x, y) & (ROAD_FEATURE | PLOWED_FEATURE) != 0;
    if !is_improved {
        return i16::from(NOBODY);
    }
    let owner = i16::from(owner_of(game, x, y));
    if !is_european(owner) || owner == nation {
        return i16::from(NOBODY);
    }
    let treaty_position = field_position::<Nation>(nation, TREATIES_OFFSET) + i32::from(owner);
    let treaty = table_byte(&game.nations, treaty_position, "is_hostile");
    if treaty & HOSTILITY_FLAG == 0 {
        return i16::from(NOBODY);
    }
    owner
}

/// The original's `is_forest`: whether a square's terrain is one of the forests. A square
/// off the map is not.
pub fn is_forest(game: &Game, x: i16, y: i16) -> bool {
    let terrain_kind = map_get(game, x, y) & TERRAIN_KIND_MASK;
    (FIRST_FOREST..ARCTIC).contains(&terrain_kind)
}

const SCENERY_BLOCK_SHIFT: u32 = 2;
const PLACE_IN_BLOCK_MASK: i16 = 3;
const PLACE_OF_LOST_CITY_MASK: i16 = 0x1f;

/// The original's `lost_city_at`: whether a square holds rumours of a lost city. No game
/// record says so: in each block of four squares by four, the game's scenery seed picks at
/// most one place, and it counts only on land that is not arctic and that nobody holds.
pub fn lost_city_at(game: &Game, x: i16, y: i16) -> bool {
    if !map_index_in_range(game.map_size, x, y) || game.scenery_seed == 0 {
        return false;
    }
    let terrain = terrain_at(game, x, y);
    let is_bare_land =
        ![OCEAN, SEA_LANE, ARCTIC].map(i16::from).contains(&terrain) && owner_of(game, x, y) < 0;
    if !is_bare_land {
        return false;
    }
    let place_picked_for_block = (x >> SCENERY_BLOCK_SHIFT)
        .wrapping_mul(17)
        .wrapping_add(game.scenery_seed)
        .wrapping_add((y >> SCENERY_BLOCK_SHIFT).wrapping_mul(19))
        .wrapping_add(8)
        & PLACE_OF_LOST_CITY_MASK;
    let place_in_block = ((x & PLACE_IN_BLOCK_MASK) << 2) + (y & PLACE_IN_BLOCK_MASK);
    place_in_block == place_picked_for_block
}

/// The original's `is_anything`: the nation whose settlement is on a square, or else the
/// nation whose units are, or -1.
pub fn is_anything(game: &Game, x: i16, y: i16) -> i16 {
    if !map_index_in_range(game.map_size, x, y) {
        return i16::from(NOBODY);
    }
    let settlement_owner = is_city(game, x, y);
    if settlement_owner >= 0 {
        return settlement_owner;
    }
    is_unit(game, x, y)
}

/// The body of water that is the open sea.
const OPEN_SEA_REGION: u8 = 1;

/// The original's `get_valid_square`: the first square of a block of two by two, going
/// down each column in turn, that is ocean or is not, as `wanted_ocean` says with one or
/// nought. Ocean counts only when it is part of the open sea. Any other `wanted_ocean`
/// finds nothing.
pub fn get_valid_square(
    game: &Game,
    corner_x: i16,
    corner_y: i16,
    wanted_ocean: i16,
) -> Option<(i16, i16)> {
    for x in corner_x..=corner_x.wrapping_add(1) {
        for y in corner_y..=corner_y.wrapping_add(1) {
            let is_kind_wanted = i16::from(terrain_is_ocean(game, x, y)) == wanted_ocean;
            let is_ruled_out = wanted_ocean != 0 && continent_at(game, x, y) != OPEN_SEA_REGION;
            if is_kind_wanted && !is_ruled_out {
                return Some((x, y));
            }
        }
    }
    None
}

/// What [`get_valid_square_2`] found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SquareSearch {
    /// The region of the last square of the wanted kind that was looked at, taken or not;
    /// -1 when none was of that kind.
    pub region: i16,
    /// The square taken, if any.
    pub square: Option<(i16, i16)>,
}

const NO_SQUARE_OF_THE_KIND: i16 = -1;

/// The original's `get_valid_square_2`: `get_valid_square`, also telling the region of the
/// last square of the wanted kind it looked at.
pub fn get_valid_square_2(
    game: &Game,
    corner_x: i16,
    corner_y: i16,
    wanted_ocean: i16,
) -> SquareSearch {
    let mut region = NO_SQUARE_OF_THE_KIND;
    for x in corner_x..=corner_x.wrapping_add(1) {
        for y in corner_y..=corner_y.wrapping_add(1) {
            if i16::from(terrain_is_ocean(game, x, y)) != wanted_ocean {
                continue;
            }
            region = i16::from(continent_at(game, x, y));
            let is_ruled_out = wanted_ocean != 0 && region != i16::from(OPEN_SEA_REGION);
            if !is_ruled_out {
                return SquareSearch {
                    region,
                    square: Some((x, y)),
                };
            }
        }
    }
    SquareSearch {
        region,
        square: None,
    }
}

/// The original's `square_ok`: whether a unit may be put on a square: a sea lane inside the
/// map's border that holds no units of another nation.
pub fn square_ok(game: &Game, unit_index: i16, x: i16, y: i16) -> bool {
    if !on_map(game.map_size, x, y) || terrain_at(game, x, y) != i16::from(SEA_LANE) {
        return false;
    }
    let nation_on_square = is_unit(game, x, y);
    if nation_on_square < 0 {
        return true;
    }
    let position = field_position::<Unit>(unit_index, unit::OWNER_AND_FLAGS_OFFSET);
    let owner = table_byte(&game.units.records, position, "square_ok") & unit::OWNER_NATION_MASK;
    i16::from(owner) == nation_on_square
}

/// The original's `scan_for_one_terrain`: whether a square inside the map's border has a
/// terrain byte, hills and mountains included, from `lowest` to `highest`.
pub fn scan_for_one_terrain(game: &Game, x: i16, y: i16, lowest: u8, highest: u8) -> bool {
    if !on_map(game.map_size, x, y) {
        return false;
    }
    let terrain = map_get(game, x, y) & TERRAIN_KIND_MASK;
    (lowest..=highest).contains(&terrain)
}

/// The original's `colony_tile_nibble`: the body of land a colony stands on.
pub fn colony_tile_nibble(game: &Game, colony: i16) -> i16 {
    let x_position = field_position::<Colony>(colony, colony::X_OFFSET);
    let y_position = field_position::<Colony>(colony, colony::Y_OFFSET);
    let x = table_byte(&game.colonies, x_position, "colony_tile_nibble");
    let y = table_byte(&game.colonies, y_position, "colony_tile_nibble");
    land_region_at(game, i16::from(x), i16::from(y))
}

/// The original's `map_init`: records that nobody holds any square of the map.
pub fn map_init(game: &mut Game) {
    for y in 0..game.map_size.height {
        for x in 0..game.map_size.width {
            owner_set(game, x, y, i16::from(NOBODY));
        }
    }
}

/// What [`map_alloc`] returns when the map is ready.
pub const MAP_READY: i16 = 0;
/// What [`map_alloc`] returns when the map's memory could not be had.
pub const MAP_NOT_READY: i16 = 1;

/// The original's `map_alloc`: sets the map's size and its count of squares, then makes
/// the map all ocean, with nothing found or built and no body of land or water. The sites
/// plane is left as it was. Returns [`MAP_READY`], or [`MAP_NOT_READY`] when the memory
/// check fails.
pub fn map_alloc(game: &mut Game, width: i16, height: i16) -> i16 {
    game.map_size = MapSize { width, height };
    game.map_cells = i32::from(width) * i32::from(height);
    if map_check() != 0 {
        return MAP_NOT_READY;
    }
    // The original clears as many bytes as the count's low sixteen bits say.
    let cleared_byte_count = usize::from(game.map_cells as u16);
    clear_start_of_plane(&mut game.map.terrain, OCEAN, cleared_byte_count);
    clear_start_of_plane(&mut game.map.features, 0, cleared_byte_count);
    clear_start_of_plane(&mut game.map.continents, 0, cleared_byte_count);
    MAP_READY
}

fn clear_start_of_plane(plane: &mut [u8], byte: u8, byte_count: usize) {
    assert!(
        byte_count <= plane.len(),
        "map_alloc clears {byte_count} bytes of a map plane that holds {}",
        plane.len()
    );
    plane[..byte_count].fill(byte);
}

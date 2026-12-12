//! Kinds of terrain.

use crate::record::Record;

/// The part of a map square's terrain byte that says what kind of terrain it is.
const TERRAIN_KIND_MASK: i16 = 0x1f;
const FIRST_FOREST: i16 = 8;
/// Kinds below this are open land or forest; the rest are arctic, water and high ground.
const FIRST_KIND_NEVER_FOLDED: i16 = 24;
const KIND_WITHIN_BAND_MASK: i16 = 7;

const FOLD_FORESTS_MAP_MODE: i16 = 2;
const FOLD_LAND_MAP_MODE: i16 = 3;

/// The original's `terrain_fix_2`: the kind of terrain in a map square's terrain byte, as the
/// map mode has it seen. One mode gives a forest of the second band as its namesake in the
/// first; another gives any forest as the open land with the same low three bits.
pub fn terrain_fix_2(map_mode: i16, terrain: i16) -> i8 {
    let kind = terrain & TERRAIN_KIND_MASK;
    let is_forest = (FIRST_FOREST..FIRST_KIND_NEVER_FOLDED).contains(&kind);
    let is_land_or_forest = kind < FIRST_KIND_NEVER_FOLDED;
    let seen_kind = match map_mode {
        FOLD_FORESTS_MAP_MODE if is_forest => (kind & KIND_WITHIN_BAND_MASK) | FIRST_FOREST,
        FOLD_LAND_MAP_MODE if is_land_or_forest => kind & KIND_WITHIN_BAND_MASK,
        _ => kind,
    };
    seen_kind as i8
}

const HIGH_GROUND_FLAG: i16 = 0x20;
const MOUNTAINS_FLAG: i16 = 0x80;
pub const MOUNTAINS: i16 = 27;
pub const HILLS: i16 = 28;

/// The original's `terrain_type`: the kind of terrain in a map square's terrain byte, with
/// hills and mountains, which the byte marks by flags, given their own numbers.
pub fn terrain_type(terrain: i16) -> i16 {
    if terrain & HIGH_GROUND_FLAG == 0 {
        return terrain & TERRAIN_KIND_MASK;
    }
    if terrain & MOUNTAINS_FLAG != 0 {
        MOUNTAINS
    } else {
        HILLS
    }
}

const OCEAN: i16 = 25;
const SEA_LANE: i16 = 26;
const TILE_OF_OCEAN: i8 = 0x24;
const TILE_OF_SEA_LANE: i8 = 0x28;
const TILE_OF_KINDS_PAST_SEA_LANE: i8 = 0;

/// The original's `terrain_tile_index`: the picture a kind of terrain is drawn with: the
/// place the kind has in its band of eight, or a picture of its own for ocean and sea lane.
pub fn terrain_tile_index(terrain: i16) -> i8 {
    let kind = terrain & TERRAIN_KIND_MASK;
    if kind < OCEAN {
        return (kind & KIND_WITHIN_BAND_MASK) as i8;
    }
    match kind {
        OCEAN => TILE_OF_OCEAN,
        SEA_LANE => TILE_OF_SEA_LANE,
        _ => TILE_OF_KINDS_PAST_SEA_LANE,
    }
}

pub const TERRAIN_FACTS_RECORD_BYTES: usize = 16;
pub const TERRAIN_FACTS_COUNT: usize = 29;
pub const NAME_OFFSET: usize = 0;
pub const MOVEMENT_OFFSET: usize = 2;
pub const DEFENCE_OFFSET: usize = 3;
pub const WORK_TURNS_OFFSET: usize = 4;
pub const VALUE_OFFSET: usize = 5;
/// The most any one of the terrain's yields is worth at the start of the game, worked out
/// when the game's files are read.
pub const BEST_GOODS_VALUE_OFFSET: usize = 6;
/// One byte for each kind of goods a square of the terrain yields. The record has five and
/// the lumber after them; the game reads on past those for the kinds that follow.
pub const YIELDS_OFFSET: usize = 7;

/// What the game's files say about a kind of terrain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerrainFacts(pub [u8; TERRAIN_FACTS_RECORD_BYTES]);

impl Record for TerrainFacts {
    const BYTE_COUNT: usize = TERRAIN_FACTS_RECORD_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl AsMut<[u8]> for TerrainFacts {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl TerrainFacts {
    pub const BLANK: TerrainFacts = TerrainFacts([0; TERRAIN_FACTS_RECORD_BYTES]);
}

pub type TerrainFactsTable = [TerrainFacts; TERRAIN_FACTS_COUNT];

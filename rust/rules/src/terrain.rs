//! Kinds of terrain.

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

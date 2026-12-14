//! The bodies of land: how big each is and who has settled it.

use crate::nation::EUROPEAN_NATION_COUNT;

pub const REGION_COUNT: usize = 16;

/// What the game counts for each body of land.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionCensus {
    /// How many squares each body of land has.
    pub sizes: [i16; REGION_COUNT],
    /// How many native settlements stand on each.
    pub settlement_counts: [u8; REGION_COUNT],
    /// How many colonies each European power has on each.
    pub colony_counts: [[u8; REGION_COUNT]; EUROPEAN_NATION_COUNT as usize],
    /// How many units each European power has on each.
    pub unit_counts: [[u8; REGION_COUNT]; EUROPEAN_NATION_COUNT as usize],
    /// The attack strength of each European power's land units on each.
    pub attacks: [[u8; REGION_COUNT]; EUROPEAN_NATION_COUNT as usize],
    /// What the power last counted found on each, one bit each.
    pub flags: [u8; REGION_COUNT],
    /// How many of each European power's colonists work on each.
    pub populations: [[u8; REGION_COUNT]; EUROPEAN_NATION_COUNT as usize],
    /// The defence strength of each European power's land units on each.
    pub defences: [[u8; REGION_COUNT]; EUROPEAN_NATION_COUNT as usize],
    /// The attack strength of each European power's land units in the field on each.
    pub field_attacks: [[u8; REGION_COUNT]; EUROPEAN_NATION_COUNT as usize],
    /// How much land fit to farm each has.
    pub farmland: [u8; REGION_COUNT],
    /// How many times a count found a body of land with farmland worth claiming and none of
    /// the counted power's colonies. Only ever added to.
    pub unclaimed_count: i16,
}

impl RegionCensus {
    pub const BLANK: RegionCensus = RegionCensus {
        sizes: [0; REGION_COUNT],
        settlement_counts: [0; REGION_COUNT],
        colony_counts: [[0; REGION_COUNT]; EUROPEAN_NATION_COUNT as usize],
        unit_counts: [[0; REGION_COUNT]; EUROPEAN_NATION_COUNT as usize],
        attacks: [[0; REGION_COUNT]; EUROPEAN_NATION_COUNT as usize],
        flags: [0; REGION_COUNT],
        populations: [[0; REGION_COUNT]; EUROPEAN_NATION_COUNT as usize],
        defences: [[0; REGION_COUNT]; EUROPEAN_NATION_COUNT as usize],
        field_attacks: [[0; REGION_COUNT]; EUROPEAN_NATION_COUNT as usize],
        farmland: [0; REGION_COUNT],
        unclaimed_count: 0,
    };

    /// A power's colonies on a body of land, read by position in the whole table as the
    /// original does, so a power past the last reads a later row.
    fn colony_count(&self, nation: i16, region: usize) -> u8 {
        let position = i32::from(nation) * REGION_COUNT as i32 + region as i32;
        let table = self.colony_counts.as_flattened();
        assert!(
            (0..table.len() as i32).contains(&position),
            "region_build_factor reads byte {position} of a table that holds {}",
            table.len()
        );
        table[position as usize]
    }
}

const SQUARES_FOR_EACH_PLACE: i16 = 12;
const BONUS_WHERE_NO_COLONY_STANDS: i16 = 2;
const BONUS_WHERE_NATION_HAS_NO_COLONY: i16 = 4;

/// The original's `region_build_factor`: how much a body of land invites a nation to build
/// a colony there. It gains one while it has fewer places than a place for every twelve
/// squares and loses one once it has more; it gains two while no colony stands on it, and
/// four while the nation has none there. No body of land gives nought.
pub fn region_build_factor(regions: &RegionCensus, nation: i16, region: i16) -> i16 {
    if region < 0 {
        return 0;
    }
    assert!(
        (region as usize) < REGION_COUNT,
        "region_build_factor reads body of land {region}, past the last"
    );
    let region = region as usize;
    let places_there_is_room_for = regions.sizes[region] / SQUARES_FOR_EACH_PLACE;
    let colony_count: i16 = (0..i16::from(EUROPEAN_NATION_COUNT))
        .map(|owner| i16::from(regions.colony_count(owner, region)))
        .sum();
    let place_count = i16::from(regions.settlement_counts[region]) + colony_count;

    let mut factor = places_there_is_room_for.wrapping_sub(place_count).signum();
    if colony_count == 0 {
        factor += BONUS_WHERE_NO_COLONY_STANDS;
    }
    if regions.colony_count(nation, region) < 1 {
        factor += BONUS_WHERE_NATION_HAS_NO_COLONY;
    }
    factor
}

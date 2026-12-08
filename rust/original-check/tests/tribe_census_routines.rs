//! Counting a tribe afresh gives what the original counts.

use colonization_rules::current::set_tribe;
use colonization_rules::game::Game;
use colonization_rules::map::MapSize;
use colonization_rules::map_planes::MapPlanes;
use colonization_rules::record::Record;
use colonization_rules::tribe_census::collect_indian_stats;
use original_check::{
    assert_matches_original, pattern_byte, NATION_PATTERN_SALT, TRIBE_PATTERN_SALT,
    UNIT_PATTERN_SALT,
};

/// These match `oracle/groups/tribe_census.c`.
const CENSUS_MAP: MapSize = MapSize {
    width: 8,
    height: 8,
};
const CENSUS_MAP_BYTES: usize = 64;
const CENSUS_SETTLEMENTS: usize = 6;
const CENSUS_UNITS: usize = 8;
const SETTLEMENT_PATTERN_SALT: usize = 29;
const UNIT_TYPE_PATTERN_SALT: usize = 149;
const SETTLEMENT_CURRENT_BEFORE: usize = 3;
const TRIBE_CURRENT_BEFORE: i16 = 5;
const SETTLEMENT_ASKED_FOR_BEFORE: i16 = -7;

const SETTLEMENT_X_OFFSET: usize = 0;
const SETTLEMENT_Y_OFFSET: usize = 1;
const SETTLEMENT_OWNER_OFFSET: usize = 2;
const SETTLEMENT_SIZE_OFFSET: usize = 4;
const UNIT_X_OFFSET: usize = 0;
const UNIT_Y_OFFSET: usize = 1;
const UNIT_KIND_OFFSET: usize = 2;
const UNIT_OWNER_AND_FLAGS_OFFSET: usize = 3;
const UNIT_CONDITION_OFFSET: usize = 4;
const UNIT_CARGO_COUNT_OFFSET: usize = 12;
const UNIT_SPECIALTY_OFFSET: usize = 23;
const UNIT_TYPE_ATTACK_OFFSET: usize = 6;
const UNIT_TYPE_COUNT: usize = 24;

const PLANE_BYTES: usize = 4176;
const TRIBE_COUNT: i16 = 8;
const FIRST_TRIBE_NATION: u8 = 4;
const GRASSLAND: u8 = 2;
const OCEAN: u8 = 25;
const SEA_LANE: u8 = 26;
const OCEAN_COLUMN: usize = 5;
const SEA_LANE_COLUMN: usize = 6;
const ROWS_OF_SEA_LANE: usize = 4;
/// Bits of a terrain byte and of a continent byte that are no part of the kind of terrain
/// or of the body of land.
const OTHER_TERRAIN_BITS: u8 = 0x40;
const OTHER_CONTINENT_BITS: u8 = 0x30;

fn fill_with_pattern<R: Record + AsMut<[u8]>>(table: &mut [R], salt: usize) {
    for (record_index, record) in table.iter_mut().enumerate() {
        for (offset, byte) in record.as_mut().iter_mut().enumerate() {
            *byte = pattern_byte(record_index * R::BYTE_COUNT + offset, salt);
        }
    }
}

/// Land with a column of ocean and half a column of sea lane, every row's land on
/// bodies of land other than the row before's.
fn census_planes() -> (Vec<u8>, Vec<u8>) {
    let mut terrain = vec![0; CENSUS_MAP_BYTES];
    let mut continents = vec![0; CENSUS_MAP_BYTES];
    for y in 0..CENSUS_MAP.height as usize {
        for x in 0..CENSUS_MAP.width as usize {
            let square = x + y * CENSUS_MAP.width as usize;
            terrain[square] = match x {
                OCEAN_COLUMN => OCEAN,
                SEA_LANE_COLUMN if y < ROWS_OF_SEA_LANE => SEA_LANE | OTHER_TERRAIN_BITS,
                _ if y % 2 == 0 => GRASSLAND,
                _ => GRASSLAND | OTHER_TERRAIN_BITS,
            };
            continents[square] = ((x + 2 * y) as u8 & 0x0f) | (y as u8 % 2 * OTHER_CONTINENT_BITS);
        }
    }
    (terrain, continents)
}

#[derive(Clone, Copy)]
struct CensusSettlement {
    x: u8,
    y: u8,
    owner: u8,
    size: u8,
}

#[derive(Clone, Copy)]
struct CensusUnit {
    x: u8,
    y: u8,
    kind: u8,
    owner_and_flags: u8,
    condition: u8,
    cargo_count: u8,
    specialty: u8,
}

struct CensusCase {
    tribe: i16,
    settlement_count: i16,
    unit_count: i16,
    settlements: [CensusSettlement; CENSUS_SETTLEMENTS],
    units: [CensusUnit; CENSUS_UNITS],
    attacks: [u8; UNIT_TYPE_COUNT],
    counted_before: u8,
}

impl CensusCase {
    fn oracle_input(&self) -> Vec<u8> {
        let (terrain, continents) = census_planes();
        let mut input = Vec::new();
        for number in [self.tribe, self.settlement_count, self.unit_count] {
            input.extend(number.to_le_bytes());
        }
        input.extend(terrain);
        input.extend(continents);
        for settlement in self.settlements {
            input.extend([
                settlement.x,
                settlement.y,
                settlement.owner,
                settlement.size,
            ]);
        }
        for unit in self.units {
            input.extend([
                unit.x,
                unit.y,
                unit.kind,
                unit.owner_and_flags,
                unit.condition,
                unit.cargo_count,
                unit.specialty,
            ]);
        }
        input.extend(self.attacks);
        input.push(self.counted_before);
        input
    }

    fn game(&self) -> Game {
        let (mut terrain, mut continents) = census_planes();
        terrain.resize(PLANE_BYTES, 0);
        continents.resize(PLANE_BYTES, 0);
        let mut game = Game::blank();
        game.map_size = CENSUS_MAP;
        game.map = MapPlanes {
            terrain,
            features: vec![0; PLANE_BYTES],
            continents,
            sites: vec![0; PLANE_BYTES],
        };
        fill_with_pattern(&mut game.units.records, UNIT_PATTERN_SALT);
        fill_with_pattern(&mut game.nations, NATION_PATTERN_SALT);
        fill_with_pattern(&mut game.tribes, TRIBE_PATTERN_SALT);
        fill_with_pattern(
            &mut game.settlements[..CENSUS_SETTLEMENTS],
            SETTLEMENT_PATTERN_SALT,
        );
        fill_with_pattern(&mut game.unit_types, UNIT_TYPE_PATTERN_SALT);
        game.header.set_settlement_count(self.settlement_count);
        game.header.set_unit_count(self.unit_count);
        for (record, settlement) in game.settlements.iter_mut().zip(self.settlements) {
            let bytes = record.as_mut();
            bytes[SETTLEMENT_X_OFFSET] = settlement.x;
            bytes[SETTLEMENT_Y_OFFSET] = settlement.y;
            bytes[SETTLEMENT_OWNER_OFFSET] = settlement.owner;
            bytes[SETTLEMENT_SIZE_OFFSET] = settlement.size;
        }
        for (record, unit) in game.units.records.iter_mut().zip(self.units) {
            let bytes = record.as_mut();
            bytes[UNIT_X_OFFSET] = unit.x;
            bytes[UNIT_Y_OFFSET] = unit.y;
            bytes[UNIT_KIND_OFFSET] = unit.kind;
            bytes[UNIT_OWNER_AND_FLAGS_OFFSET] = unit.owner_and_flags;
            bytes[UNIT_CONDITION_OFFSET] = unit.condition;
            bytes[UNIT_CARGO_COUNT_OFFSET] = unit.cargo_count;
            bytes[UNIT_SPECIALTY_OFFSET] = unit.specialty;
        }
        for (record, attack) in game.unit_types.iter_mut().zip(self.attacks) {
            record.as_mut()[UNIT_TYPE_ATTACK_OFFSET] = attack;
        }
        game.tribe_strengths.fill(self.counted_before);
        game.tribe_populations.fill(self.counted_before);
        game.tribe_settlement_counts.fill(self.counted_before);
        for strengths in &mut game.tribe_region_strengths {
            strengths.fill(self.counted_before);
        }
        game.regions.settlement_counts.fill(self.counted_before);
        game.current.settlement_requested = SETTLEMENT_ASKED_FOR_BEFORE;
        game.current.settlement_record = SETTLEMENT_CURRENT_BEFORE;
        set_tribe(&mut game, TRIBE_CURRENT_BEFORE);
        game
    }

    fn ported_result(&self) -> Vec<u8> {
        let mut game = self.game();
        collect_indian_stats(&mut game, self.tribe);

        let mut result = Vec::new();
        result.extend(game.tribe_strengths);
        result.extend(game.tribe_populations);
        result.extend(game.tribe_settlement_counts);
        result.extend(game.tribe_region_strengths.as_flattened());
        result.extend(game.regions.settlement_counts);
        for number in game
            .combat
            .flags
            .into_iter()
            .chain(game.combat.base_strengths)
        {
            result.extend(number.to_le_bytes());
        }
        for number in [
            game.current.settlement_requested,
            game.current.tribe_requested,
            game.current.settlement_record as i16,
            game.current.tribe_record as i16,
        ] {
            result.extend(number.to_le_bytes());
        }
        result
    }
}

/// Settlements of the tribe, of another tribe, of a European power, and one whose owner
/// byte is the tribe's nation with a bit above it, which is not the tribe's. Two of the
/// tribe's stand on one body of land, and their sizes add up past a byte.
fn settlements_for(tribe: i16, variant: usize) -> [CensusSettlement; CENSUS_SETTLEMENTS] {
    let tribe_nation = tribe as u8 + FIRST_TRIBE_NATION;
    let other_tribe_nation = (tribe as u8 + 3) % TRIBE_COUNT as u8 + FIRST_TRIBE_NATION;
    let mut settlements = [
        (1, 1, tribe_nation, 200),
        (2, 3, other_tribe_nation, 9),
        (3, 4, tribe_nation, 100),
        (4, 7, 0x10 | tribe_nation, 3),
        (7, 6, tribe_nation, 0),
        (2, 2, 2, 5),
    ]
    .map(|(x, y, owner, size)| CensusSettlement { x, y, owner, size });
    settlements.rotate_left(variant % CENSUS_SETTLEMENTS);
    settlements
}

/// Units of the tribe and of others, with the bits above the owner set and clear: a
/// colonist, a veteran soldier and a dragoon that is none, weakened artillery, a ship
/// with cargo; on the body of land numbered nought, two on another, on the ocean and off
/// the map.
///
/// Left out: a privateer, whose owner's founding fathers the original looks for in the
/// table of European powers, past its end for a tribe; the port refuses that read.
fn units_for(tribe: i16, variant: usize) -> [CensusUnit; CENSUS_UNITS] {
    const VETERAN: u8 = 21;
    const WEAKENED: u8 = 0x80;
    let tribe_nation = tribe as u8 + FIRST_TRIBE_NATION;
    let other_tribe_nation = (tribe as u8 + 5) % TRIBE_COUNT as u8 + FIRST_TRIBE_NATION;
    let mut units = [
        (4, 6, 0, tribe_nation, 0, 0, 0),
        (3, 4, 1, 0xf0 | tribe_nation, 0, 0, VETERAN),
        (2, 2, 4, other_tribe_nation, 0, 0, VETERAN),
        (3, 4, 4, tribe_nation, 0x7f, 0, 20),
        (4, 4, 11, 2, WEAKENED, 0, 0),
        (5, 3, 13, tribe_nation, 0, 3, 0),
        (200, 200, 11, 0x20 | tribe_nation, WEAKENED, 0, 0),
        (7, 7, 19, 0x30 | other_tribe_nation, 0, 0, 0),
    ]
    .map(
        |(x, y, kind, owner_and_flags, condition, cargo_count, specialty)| CensusUnit {
            x,
            y,
            kind,
            owner_and_flags,
            condition,
            cargo_count,
            specialty,
        },
    );
    units.rotate_left(variant % CENSUS_UNITS);
    units
}

/// Attack strengths that never fill a count, that fill some, and that fill every one.
fn attack_tables() -> [[u8; UNIT_TYPE_COUNT]; 3] {
    [
        [1; UNIT_TYPE_COUNT],
        std::array::from_fn(|kind| (kind * 7 % 32) as u8),
        [255; UNIT_TYPE_COUNT],
    ]
}

/// Every tribe, with none, some and all of the settlements and of the units counted, and
/// with counts that held nothing and something beforehand.
///
/// Nothing is left out for the sake of 16-bit arithmetic: the largest strength, 255 * 8 *
/// 3 / 2 added to a count of 255, fits 16 bits.
#[test]
fn collect_indian_stats_matches_the_original() {
    const SETTLEMENT_COUNTS: [i16; 4] = [0, 1, 3, 6];
    const UNIT_COUNTS: [i16; 4] = [0, 1, 5, 8];
    const COUNTED_BEFORE: [u8; 2] = [0, 0x5a];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let mut variant = 0;
    for tribe in 0..TRIBE_COUNT {
        for settlement_count in SETTLEMENT_COUNTS {
            for unit_count in UNIT_COUNTS {
                for attacks in attack_tables() {
                    for counted_before in COUNTED_BEFORE {
                        variant += 1;
                        let case = CensusCase {
                            tribe,
                            settlement_count,
                            unit_count,
                            settlements: settlements_for(tribe, variant),
                            units: units_for(tribe, variant / CENSUS_SETTLEMENTS),
                            attacks,
                            counted_before,
                        };
                        oracle_input.extend(case.oracle_input());
                        ported_results.extend(case.ported_result());
                    }
                }
            }
        }
    }
    assert_matches_original("collect_indian_stats", &oracle_input, &ported_results);
}

fn case_with_nothing_to_count(tribe: i16) -> CensusCase {
    CensusCase {
        tribe,
        settlement_count: 0,
        unit_count: 0,
        settlements: settlements_for(0, 0),
        units: units_for(0, 0),
        attacks: [1; UNIT_TYPE_COUNT],
        counted_before: 0,
    }
}

#[test]
#[should_panic(expected = "collect_indian_stats counts tribe 8 of 8")]
fn a_tribe_past_the_last_is_refused() {
    collect_indian_stats(&mut case_with_nothing_to_count(0).game(), 8);
}

#[test]
#[should_panic(expected = "collect_indian_stats counts tribe -1 of 8")]
fn a_tribe_before_the_first_is_refused() {
    collect_indian_stats(&mut case_with_nothing_to_count(0).game(), -1);
}

#[test]
#[should_panic(
    expected = "collect_indian_stats counts settlement 0 at (5, 3), which is on no body of land"
)]
fn a_settlement_of_the_tribe_on_the_ocean_is_refused() {
    let mut case = case_with_nothing_to_count(2);
    case.settlement_count = 1;
    case.settlements[0] = CensusSettlement {
        x: OCEAN_COLUMN as u8,
        y: 3,
        owner: 2 + FIRST_TRIBE_NATION,
        size: 1,
    };
    collect_indian_stats(&mut case.game(), 2);
}

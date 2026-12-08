//! What a native village asks and pays for goods comes out as in the original.

use colonization_rules::game::Game;
use colonization_rules::map::MapSize;
use colonization_rules::map_planes::MapPlanes;
use colonization_rules::native_trade::indian_supply_and_demand;
use original_check::assert_matches_original;

/// Matches `oracle/groups/native_trade.c`.
const TRADE_MAP: MapSize = MapSize {
    width: 12,
    height: 12,
};
const TRADE_MAP_BYTES: usize = 144;
const FIELD_COUNT: usize = 20;
const CASE_COLONY_COUNT: usize = 3;
const GOODS_COUNT: usize = 16;
const VILLAGE_RECORD: usize = 2;
const TRIBE_RECORD: usize = 3;
const COLONY_RECORD_BEFORE: usize = 2;
const NOT_SET: i16 = 0x5a5a;
const OTHER_TRIBES_FIRST_COUNT: u8 = 40;
const BEYOND_COUNT_TEXT: [u8; 5] = *b"none\0";

const HEADER_COLONY_COUNT_OFFSET: usize = 30;
const COLONY_X_OFFSET: usize = 0;
const COLONY_Y_OFFSET: usize = 1;
const COLONY_WORKPLACES_OFFSET: usize = 112;
const SETTLEMENT_X_OFFSET: usize = 0;
const SETTLEMENT_Y_OFFSET: usize = 1;
const SETTLEMENT_FLAGS_OFFSET: usize = 3;
const SETTLEMENT_SIZE_OFFSET: usize = 4;
const TRIBE_LEVEL_OFFSET: usize = 2;
const TRIBE_MUSKETS_OFFSET: usize = 7;
const TRIBE_HORSE_HERDS_OFFSET: usize = 8;
const TRIBE_HORSES_OFFSET: usize = 10;
const TRIBE_SILVER_BASE_OFFSET: usize = 12;
const TRIBE_GOODS_DRIFT_OFFSET: usize = 14;

const RING_COLUMNS: [i8; 21] = [
    0, 1, 1, 1, 0, -1, -1, -1, 0, 2, 2, 2, 0, -2, -2, -2, -1, 1, 1, -1, 0,
];
const RING_ROWS: [i8; 21] = [
    -1, -1, 0, 1, 1, 1, 0, -1, -2, -1, 0, 1, 2, 1, 0, -1, -2, -2, 2, 2, 0,
];

const DESERT: u8 = 1;
const ARCTIC: u8 = 24;
const OCEAN: u8 = 25;
const SEA_LANE: u8 = 26;
const HILLS_BYTE: u8 = 0x20;
const MOUNTAINS_BYTE: u8 = 0xa0;
const CAPITAL_FLAG: u8 = 0x04;
const DEBUG_SHOW_NATIVE_PRICES: i16 = 0x04;

const NOBODY: i8 = -1;

#[derive(Clone, Copy)]
struct CaseColony {
    x: u8,
    y: u8,
    workers: [i8; FIELD_COUNT],
}

#[derive(Clone)]
struct TradeCase {
    terrain: [u8; TRADE_MAP_BYTES],
    colony_count: i16,
    colonies: [CaseColony; CASE_COLONY_COUNT],
    village: (u8, u8),
    village_size: u8,
    village_flags: u8,
    level: u8,
    muskets: i8,
    horse_herds: i8,
    settlement_count: u8,
    horses: i16,
    silver_base: i16,
    drift: [i16; GOODS_COUNT],
    tribe: i16,
    debug_options: i16,
}

impl TradeCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut input = Vec::new();
        input.extend(RING_COLUMNS.map(|step| step as u8));
        input.extend(RING_ROWS.map(|step| step as u8));
        input.extend(self.terrain);
        input.extend(self.colony_count.to_le_bytes());
        for colony in self.colonies {
            input.extend([colony.x, colony.y]);
            input.extend(colony.workers.map(|worker| worker as u8));
        }
        input.extend([
            self.village.0,
            self.village.1,
            self.village_size,
            self.village_flags,
            self.level,
            self.muskets as u8,
            self.horse_herds as u8,
            self.settlement_count,
        ]);
        input.extend(self.horses.to_le_bytes());
        input.extend(self.silver_base.to_le_bytes());
        input.extend(self.drift.iter().flat_map(|drift| drift.to_le_bytes()));
        input.extend(self.tribe.to_le_bytes());
        input.extend(self.debug_options.to_le_bytes());
        input
    }

    fn game(&self) -> Game {
        let mut game = Game::blank();
        game.map_size = TRADE_MAP;
        game.map = MapPlanes::with_byte_count(TRADE_MAP_BYTES);
        game.map.terrain.copy_from_slice(&self.terrain);
        game.steps.field_column_steps = RING_COLUMNS;
        game.steps.field_row_steps = RING_ROWS;

        game.header.0[HEADER_COLONY_COUNT_OFFSET..HEADER_COLONY_COUNT_OFFSET + 2]
            .copy_from_slice(&self.colony_count.to_le_bytes());
        for (record, colony) in game.colonies.iter_mut().zip(self.colonies) {
            record.0[COLONY_X_OFFSET] = colony.x;
            record.0[COLONY_Y_OFFSET] = colony.y;
            for (field, worker) in colony.workers.into_iter().enumerate() {
                record.0[COLONY_WORKPLACES_OFFSET + field] = worker as u8;
            }
        }
        game.current.colony_requested = NOT_SET;
        game.current.colony_record = COLONY_RECORD_BEFORE;

        let village = &mut game.settlements[VILLAGE_RECORD].0;
        village[SETTLEMENT_X_OFFSET] = self.village.0;
        village[SETTLEMENT_Y_OFFSET] = self.village.1;
        village[SETTLEMENT_SIZE_OFFSET] = self.village_size;
        village[SETTLEMENT_FLAGS_OFFSET] = self.village_flags;
        game.current.settlement_record = VILLAGE_RECORD;

        let tribe = &mut game.tribes[TRIBE_RECORD].0;
        tribe[TRIBE_LEVEL_OFFSET] = self.level;
        tribe[TRIBE_MUSKETS_OFFSET] = self.muskets as u8;
        tribe[TRIBE_HORSE_HERDS_OFFSET] = self.horse_herds as u8;
        tribe[TRIBE_HORSES_OFFSET..TRIBE_HORSES_OFFSET + 2]
            .copy_from_slice(&self.horses.to_le_bytes());
        tribe[TRIBE_SILVER_BASE_OFFSET..TRIBE_SILVER_BASE_OFFSET + 2]
            .copy_from_slice(&self.silver_base.to_le_bytes());
        for (goods, drift) in self.drift.into_iter().enumerate() {
            let offset = TRIBE_GOODS_DRIFT_OFFSET + 2 * goods;
            tribe[offset..offset + 2].copy_from_slice(&drift.to_le_bytes());
        }
        game.current.tribe_record = TRIBE_RECORD;
        game.current.tribe_requested = self.tribe;
        game.tribe_settlement_counts =
            std::array::from_fn(|tribe| OTHER_TRIBES_FIRST_COUNT + tribe as u8);
        if let Some(count) = game.tribe_settlement_counts.get_mut(self.tribe as usize) {
            *count = self.settlement_count;
        }

        game.debug_options = self.debug_options;
        game.text_pool.beyond_count_text = BEYOND_COUNT_TEXT;
        game.goods_name_words = std::array::from_fn(|goods| goods as i16 + 1);
        game
    }
}

fn square(x: usize, y: usize) -> usize {
    x + y * TRADE_MAP.width as usize
}

/// Land with no cold in it: every kind of open land and forest that counts as warm, both
/// kinds of water, hills and mountains, a different kind from square to square, so that no
/// two squares near each other are alike.
fn warm_land() -> [u8; TRADE_MAP_BYTES] {
    const WARM_KINDS: [u8; 19] = [
        DESERT,
        4,
        5,
        6,
        7,
        11,
        12,
        13,
        14,
        15,
        19,
        20,
        21,
        22,
        23,
        OCEAN,
        SEA_LANE,
        HILLS_BYTE,
        MOUNTAINS_BYTE,
    ];
    std::array::from_fn(|position| {
        let (x, y) = (position % 12, position / 12);
        WARM_KINDS[(x * 4 + y * 7) % WARM_KINDS.len()]
    })
}

/// A map of one kind of terrain with `count` squares of another near its middle.
fn land_with_some_of(background: u8, kind: u8, count: usize) -> [u8; TRADE_MAP_BYTES] {
    const SQUARES_NEAR_THE_MIDDLE: [(usize, usize); 3] = [(4, 5), (6, 6), (7, 4)];
    let mut terrain = [background; TRADE_MAP_BYTES];
    for (x, y) in SQUARES_NEAR_THE_MIDDLE.into_iter().take(count) {
        terrain[square(x, y)] = kind;
    }
    terrain
}

const NO_COLONY: CaseColony = CaseColony {
    x: 0,
    y: 0,
    workers: [NOBODY; FIELD_COUNT],
};

/// A village of size 2 in the middle of the warm land, of an agrarian tribe with two
/// settlements, some horses and silver and no drift, with no colony on the map.
fn usual_case() -> TradeCase {
    TradeCase {
        terrain: warm_land(),
        colony_count: 0,
        colonies: [NO_COLONY; CASE_COLONY_COUNT],
        village: (5, 5),
        village_size: 2,
        village_flags: 0,
        level: 1,
        muskets: 0,
        horse_herds: 0,
        settlement_count: 2,
        horses: 50,
        silver_base: 100,
        drift: [0; GOODS_COUNT],
        tribe: TRIBE_RECORD as i16,
        debug_options: 0,
    }
}

/// Every byte a terrain square is told apart by: each kind without high ground, hills and
/// mountains.
fn every_kind_of_terrain() -> Vec<u8> {
    (0..=SEA_LANE).chain([HILLS_BYTE, MOUNTAINS_BYTE]).collect()
}

const LEVELS: [u8; 7] = [0, 1, 2, 3, 4, 5, 6];

fn cases() -> Vec<TradeCase> {
    let usual = usual_case();
    let mut cases = Vec::new();

    for background in [OCEAN, DESERT] {
        for kind in every_kind_of_terrain() {
            for count in [2, 3] {
                for level in [0, 1, 2, 3] {
                    cases.push(TradeCase {
                        terrain: land_with_some_of(background, kind, count),
                        level,
                        village_size: 3,
                        ..usual.clone()
                    });
                }
            }
        }
    }

    for level in LEVELS {
        for village_size in [0, 1, 2, 3, 6] {
            for village_flags in [0, CAPITAL_FLAG, !CAPITAL_FLAG, 0xff] {
                for settlement_count in [0, 1, 2, 5] {
                    cases.push(TradeCase {
                        level,
                        village_size,
                        village_flags,
                        settlement_count,
                        ..usual.clone()
                    });
                }
            }
        }
    }

    for level in LEVELS {
        for (muskets, horse_herds) in [(0, 0), (3, 1), (-2, 9), (12, -4), (7, 11)] {
            for (horses, silver_base) in [(0, 0), (50, 100), (7, 1001), (-9, -30), (300, 5)] {
                for settlement_count in [0, 3, 255] {
                    cases.push(TradeCase {
                        level,
                        muskets,
                        horse_herds,
                        horses,
                        silver_base,
                        settlement_count,
                        ..usual.clone()
                    });
                }
            }
        }
    }

    cases.extend(drift_cases(&usual));
    cases.extend(colony_cases(&usual));

    for village in [(1, 1), (10, 10), (0, 0), (11, 6), (2, 9), (12, 12)] {
        for level in [0, 2] {
            cases.push(TradeCase {
                village,
                level,
                ..usual.clone()
            });
        }
    }

    for tribe in [0, 5, 7] {
        for debug_options in [0, DEBUG_SHOW_NATIVE_PRICES, !DEBUG_SHOW_NATIVE_PRICES, -1] {
            cases.push(TradeCase {
                tribe,
                debug_options,
                level: 2,
                ..usual.clone()
            });
        }
    }
    cases
}

/// Drifts around each step of a hundred either way, the same for every kind of goods and
/// different from kind to kind, for a village that is a capital and one that is not.
///
/// Left out: drifts above 32,717, whose sum with fifty wraps in the 1995 program and not in
/// the oracle's wider `int`.
fn drift_cases(usual: &TradeCase) -> Vec<TradeCase> {
    const DRIFTS: [i16; 20] = [
        1, 49, 50, 51, 149, 150, 151, 250, 1000, 30000, -1, -49, -50, -51, -149, -150, -151, -250,
        -1000, -30000,
    ];
    let mut cases = Vec::new();
    for village_flags in [0, CAPITAL_FLAG] {
        for level in [1, 3] {
            for drift in DRIFTS {
                cases.push(TradeCase {
                    village_flags,
                    level,
                    drift: [drift; GOODS_COUNT],
                    ..usual.clone()
                });
            }
            for first in 0..DRIFTS.len() {
                cases.push(TradeCase {
                    village_flags,
                    level,
                    drift: std::array::from_fn(|goods| DRIFTS[(first + goods * 3) % DRIFTS.len()]),
                    ..usual.clone()
                });
            }
        }
    }
    cases
}

/// One colony and three, each from three squares one way of the village to three the
/// other, with nobody in its fields, somebody in every field, and somebody in every other
/// one; and a count of colonies that leaves the last of three out.
fn colony_cases(usual: &TradeCase) -> Vec<TradeCase> {
    let everybody: [i8; FIELD_COUNT] = std::array::from_fn(|field| field as i8);
    let every_other: [i8; FIELD_COUNT] =
        std::array::from_fn(|field| if field % 2 == 0 { 3 } else { NOBODY });
    let every_other_from_the_second: [i8; FIELD_COUNT] =
        std::array::from_fn(|field| if field % 2 == 1 { 0 } else { NOBODY });
    let far_colony = CaseColony {
        x: 10,
        y: 1,
        workers: everybody,
    };

    let mut cases = Vec::new();
    for workers in [
        [NOBODY; FIELD_COUNT],
        everybody,
        every_other,
        every_other_from_the_second,
    ] {
        for row_offset in -3i16..=3 {
            for column_offset in -3i16..=3 {
                let near_colony = CaseColony {
                    x: (i16::from(usual.village.0) + column_offset) as u8,
                    y: (i16::from(usual.village.1) + row_offset) as u8,
                    workers,
                };
                for (colony_count, colonies) in [
                    (1, [near_colony, far_colony, far_colony]),
                    (3, [far_colony, near_colony, far_colony]),
                    (2, [far_colony, far_colony, near_colony]),
                ] {
                    cases.push(TradeCase {
                        colony_count,
                        colonies,
                        ..usual.clone()
                    });
                }
            }
        }
    }
    cases
}

fn extend_with_answer(results: &mut Vec<u8>, game: &Game) {
    let prices = &game.village_prices;
    for number in prices.asked.iter().chain(&prices.paid) {
        results.extend(number.to_le_bytes());
    }
    results.extend(game.current.colony_requested.to_le_bytes());
    results.extend((game.current.colony_record as i16).to_le_bytes());
}

/// Two and three squares of each kind of terrain in ocean and in desert, for each level a
/// tribe has; then, in land of many kinds with no cold in it: each level up to six with
/// villages of several sizes, capitals and not, with other flags set, and tribes of few
/// and many settlements; muskets, herds, horses and silver of either sign; drifts; colonies
/// near the village and far from it; villages at the map's edges; a tribe number that is
/// not its record's; and the debug option.
///
/// Left out: land cold enough for the price of tools to leave 16 bits, which the test
/// after this one covers; sizes and counts large enough for any other product to leave
/// them; a tribe of level 7, for which the routine divides by nought; and a tribe number
/// outside the eight.
#[test]
fn indian_supply_and_demand_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in cases() {
        oracle_input.extend(case.oracle_input());
        let mut game = case.game();
        indian_supply_and_demand(&mut game);
        extend_with_answer(&mut ported_results, &game);
    }
    assert_matches_original("indian_supply_and_demand", &oracle_input, &ported_results);
}

const TOOLS: usize = 14;

/// Six squares of arctic are 24 points of cold, so the level times the size plus one, 12,
/// is doubled 13 times: 98,304, of which 16 bits keep -32,768, and a village pays nothing
/// below nought. With five squares it is doubled 11 times, to 24,576, and the village
/// pays the most it pays for anything, less nothing, as it asks nothing for tools.
#[test]
fn the_price_paid_for_tools_wraps_in_16_bits() {
    const MOST_A_VILLAGE_PAYS: i16 = 50;
    let tools_paid_with_arctic_squares = |count: usize| {
        let mut terrain = [DESERT; TRADE_MAP_BYTES];
        for arctic_square in 0..count {
            terrain[square(3 + arctic_square % 5, 4 + arctic_square / 5)] = ARCTIC;
        }
        let case = TradeCase {
            terrain,
            level: 3,
            village_size: 3,
            village: (5, 6),
            ..usual_case()
        };
        let mut game = case.game();
        indian_supply_and_demand(&mut game);
        game.village_prices.paid[TOOLS]
    };
    assert_eq!(tools_paid_with_arctic_squares(5), MOST_A_VILLAGE_PAYS);
    assert_eq!(tools_paid_with_arctic_squares(6), 0);
}

#[test]
#[should_panic(expected = "indian_supply_and_demand reads the settlement count of tribe 8 of 8")]
fn a_tribe_number_outside_the_eight_is_refused() {
    let case = TradeCase {
        tribe: 8,
        ..usual_case()
    };
    indian_supply_and_demand(&mut case.game());
}

#[test]
#[should_panic(expected = "indian_supply_and_demand divides by zero for a tribe of level 7")]
fn a_tribe_of_level_seven_is_refused() {
    let case = TradeCase {
        level: 7,
        ..usual_case()
    };
    indian_supply_and_demand(&mut case.game());
}

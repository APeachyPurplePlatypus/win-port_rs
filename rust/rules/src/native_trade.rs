//! What a native village pays for each kind of goods and what it asks for each.

use std::num::Wrapping;

use crate::arithmetic::{max_int_1030_ead6, minimax, shift_left_in_sixteen_bits};
use crate::colony_fields::get_field;
use crate::current::set_colony;
use crate::fixed_answers::write_in_color;
use crate::game::Game;
use crate::map::on_map;
use crate::map_planes::{terrain_at, ARCTIC, FIRST_FOREST, OCEAN, SEA_LANE};
use crate::market::GOODS_KIND_COUNT;
use crate::settlement::Settlement;
use crate::text::{append_text, say_number, space_string, strings, TERMINATOR};
use crate::tribe::{Tribe, TRIBE_COUNT};

const ROUTINE: &str = "indian_supply_and_demand";

const FOOD: usize = 0;
const SUGAR: usize = 1;
const TOBACCO: usize = 2;
const COTTON: usize = 3;
const FURS: usize = 4;
const ORE: usize = 6;
const SILVER: usize = 7;
const HORSES: usize = 8;
const RUM: usize = 9;
const CIGARS: usize = 10;
const CLOTH: usize = 11;
const COATS: usize = 12;
const TRADE_GOODS: usize = 13;
const TOOLS: usize = 14;
const MUSKETS: usize = 15;

const MOUNTAINS: i16 = 27;
const HILLS: i16 = 28;

/// A 16-bit number of the original, whose sums and products wrap.
type Number = Wrapping<i16>;

/// What the village looked at last asks for each kind of goods and what it pays for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VillagePrices {
    pub asked: [i16; GOODS_KIND_COUNT],
    pub paid: [i16; GOODS_KIND_COUNT],
}

impl VillagePrices {
    pub const NONE: VillagePrices = VillagePrices {
        asked: [0; GOODS_KIND_COUNT],
        paid: [0; GOODS_KIND_COUNT],
    };
}

const GRID_SIDE: i16 = 5;
const GRID_MIDDLE: i16 = 2;

/// The squares around a village, two each way, by row and then by column.
type VillageGrid = [[bool; GRID_SIDE as usize]; GRID_SIDE as usize];

/// Which squares around the village are left out of the count of its land. Every colony is
/// made current in turn, and the last one stays so.
fn squares_left_to_colonies(game: &mut Game, village: &Settlement) -> VillageGrid {
    let mut is_left_out = [[false; GRID_SIDE as usize]; GRID_SIDE as usize];
    for colony_number in 0..game.header.colony_count() {
        set_colony(game, colony_number);
        let colony = game.colonies[game.current.colony_record];
        for row in 0..GRID_SIDE {
            for column in 0..GRID_SIDE {
                let column_for_colony = i16::from(village.x()) + column - i16::from(colony.x());
                let row_for_colony = i16::from(village.y()) + row - i16::from(colony.y());
                // BUG(1995) B63: the place in the colony's grid, less two, is tested as a
                // map square, and the field is looked up, and the colony's own square
                // recognised, by the place in the village's grid.
                let is_worked_by_colony = on_map(
                    game.map_size,
                    column_for_colony - GRID_MIDDLE,
                    row_for_colony - GRID_MIDDLE,
                ) && (0..GRID_SIDE).contains(&column_for_colony)
                    && (0..GRID_SIDE).contains(&row_for_colony)
                    && ((column == GRID_MIDDLE && row == GRID_MIDDLE)
                        || get_field(game, column, row) >= 0);
                if is_worked_by_colony {
                    is_left_out[row as usize][column as usize] = true;
                }
            }
        }
    }
    is_left_out
}

/// What the land around a village comes to, counted square by square.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Land {
    mountains: i16,
    hills: i16,
    cold_forests: i16,
    warm_forests: i16,
    cold: i16,
    warm: i16,
    food: i16,
    sugar: i16,
    tobacco: i16,
    cotton: i16,
    ore: i16,
}

const NO_LAND: Land = Land {
    mountains: 0,
    hills: 0,
    cold_forests: 0,
    warm_forests: 0,
    cold: 0,
    warm: 0,
    food: 0,
    sugar: 0,
    tobacco: 0,
    cotton: 0,
    ore: 0,
};

const COLD_FOREST: Land = Land {
    food: 1,
    cold_forests: 1,
    cold: 2,
    ..NO_LAND
};

const WARM_FOREST: Land = Land {
    food: 1,
    warm_forests: 1,
    warm: 1,
    ..NO_LAND
};

/// What a square of forest counts as, by the kind of land the forest stands on.
const FORESTS: [Land; 8] = [
    COLD_FOREST,
    COLD_FOREST,
    COLD_FOREST,
    Land {
        cotton: 2,
        ..WARM_FOREST
    },
    Land {
        tobacco: 2,
        ..WARM_FOREST
    },
    Land {
        sugar: 2,
        ..WARM_FOREST
    },
    WARM_FOREST,
    WARM_FOREST,
];

/// What a square without forest counts as: tundra, desert, plains, prairie, grassland,
/// savannah, marsh and swamp.
const OPEN_LAND: [Land; 8] = [
    Land {
        ore: 2,
        cold: 3,
        ..NO_LAND
    },
    Land { warm: 4, ..NO_LAND },
    Land {
        cotton: 1,
        food: 5,
        cold: 2,
        ..NO_LAND
    },
    Land {
        cotton: 4,
        food: 3,
        cold: 2,
        ..NO_LAND
    },
    Land {
        tobacco: 4,
        food: 3,
        warm: 2,
        ..NO_LAND
    },
    Land {
        sugar: 4,
        food: 3,
        warm: 2,
        ..NO_LAND
    },
    Land {
        tobacco: 2,
        food: 2,
        ore: 1,
        ..NO_LAND
    },
    Land {
        sugar: 2,
        food: 2,
        ore: 1,
        ..NO_LAND
    },
];

const FOREST_KIND_COUNT: i16 = 8;

/// What one square of a kind of terrain counts as. Water counts through the tribe's
/// fishing instead.
fn land_of_square(terrain: i16) -> Land {
    let first_forest = i16::from(FIRST_FOREST);
    let arctic = i16::from(ARCTIC);
    match terrain {
        MOUNTAINS => Land {
            mountains: 1,
            ..NO_LAND
        },
        HILLS => Land {
            hills: 1,
            ..NO_LAND
        },
        _ if terrain == arctic => Land { cold: 4, ..NO_LAND },
        _ if (first_forest..arctic).contains(&terrain) => {
            FORESTS[((terrain - first_forest) % FOREST_KIND_COUNT) as usize]
        }
        _ if (0..first_forest).contains(&terrain) => OPEN_LAND[terrain as usize],
        _ => NO_LAND,
    }
}

impl Land {
    fn add(&mut self, square: Land) {
        self.mountains += square.mountains;
        self.hills += square.hills;
        self.cold_forests += square.cold_forests;
        self.warm_forests += square.warm_forests;
        self.cold += square.cold;
        self.warm += square.warm;
        self.food += square.food;
        self.sugar += square.sugar;
        self.tobacco += square.tobacco;
        self.cotton += square.cotton;
        self.ore += square.ore;
    }
}

const SEA_SHARES_FOR_A_CATCH: i16 = 3;
const FOOD_OF_A_CATCH: i16 = 2;

/// The land around a village on the squares not left out. Each square of water gives the
/// tribe one share more than its level, and every three shares are a catch of fish.
fn land_around(
    game: &Game,
    village: &Settlement,
    tribe_level: i16,
    is_left_out: &VillageGrid,
) -> Land {
    let mut land = NO_LAND;
    let mut sea_shares = 0;
    let (village_x, village_y) = (i16::from(village.x()), i16::from(village.y()));
    for row in 0..GRID_SIDE {
        for column in 0..GRID_SIDE {
            let (x, y) = (
                village_x - GRID_MIDDLE + column,
                village_y - GRID_MIDDLE + row,
            );
            if !on_map(game.map_size, x, y) || is_left_out[row as usize][column as usize] {
                continue;
            }
            let terrain = terrain_at(game, x, y);
            land.add(land_of_square(terrain));
            if terrain == i16::from(OCEAN) || terrain == i16::from(SEA_LANE) {
                sea_shares += tribe_level + 1;
                land.food += FOOD_OF_A_CATCH * (sea_shares / SEA_SHARES_FOR_A_CATCH);
                sea_shares %= SEA_SHARES_FOR_A_CATCH;
            }
        }
    }
    land
}

const AGRARIAN: i16 = 1;
const ADVANCED: i16 = 2;
const LEVELS_FOOD_IS_SHARED_BY: i16 = 7;
const MOST_A_VILLAGE_PAYS: i16 = 50;

/// The number of the tribe's settlements, read as the original reads it: by the tribe
/// number last asked for.
fn settlements_of_current_tribe(game: &Game) -> i16 {
    let tribe = game.current.tribe_requested;
    assert!(
        (0..TRIBE_COUNT as i16).contains(&tribe),
        "{ROUTINE} reads the settlement count of tribe {tribe} of {TRIBE_COUNT}"
    );
    i16::from(game.tribe_settlement_counts[tribe as usize])
}

/// What the village would ask and pay by its size, its tribe and its land alone.
fn prices_by_size_and_land(
    village: &Settlement,
    tribe: &Tribe,
    land: &Land,
    settlement_count: i16,
) -> VillagePrices {
    let level = Wrapping(i16::from(tribe.level()));
    let size = Wrapping(i16::from(village.size()) + 1);
    let n = |number: i16| -> Number { Wrapping(number) };
    let halved_to_even = |number: Number| number * n(2) / n(4) * n(2);
    assert!(
        level.0 != LEVELS_FOOD_IS_SHARED_BY,
        "{ROUTINE} divides by zero for a tribe of level {LEVELS_FOOD_IS_SHARED_BY}"
    );

    let mut asked = [n(0); GOODS_KIND_COUNT];
    let mut paid = [n(0); GOODS_KIND_COUNT];

    asked[FOOD] = (level + size) * n(land.food) / (n(LEVELS_FOOD_IS_SHARED_BY) - level);
    paid[FOOD] = ((size * size) << 2) >> usize::from(level.0 > AGRARIAN);
    if level.0 >= ADVANCED {
        let sharing_settlements = max_int_1030_ead6(1, settlement_count);
        let mut silver_of_mountains = n(land.mountains) << 2;
        if level.0 > ADVANCED {
            silver_of_mountains *= n(2);
        }
        asked[SILVER] = n(tribe.silver_base()) / n(sharing_settlements) + silver_of_mountains;
    }
    if level.0 >= AGRARIAN {
        asked[ORE] = n(land.hills) * n(2) + n(land.mountains) + n(land.ore);
    }
    asked[FURS] = (n(land.cold_forests) * n(2) + (n(land.warm_forests) >> 1)) / (level + n(1));
    asked[COATS] = halved_to_even(level + asked[FURS]);
    asked[COTTON] = n(land.cotton);
    asked[TOBACCO] = n(land.tobacco);
    asked[SUGAR] = n(land.sugar);
    paid[CLOTH] = (level + size) * size + (n(land.warm) >> 1) + n(land.cold);
    asked[CLOTH] = halved_to_even(level + asked[COTTON]);
    paid[COTTON] = asked[CLOTH] + n(land.warm);
    paid[TOBACCO] = (n(5) - level + n(1)) * size + n(land.cold) * n(2) + n(5);
    paid[CIGARS] = (size << 2) + (n(5) - level) * n(2) + n(4);
    paid[COATS] = (n(land.cold) << 3) + asked[FURS];
    paid[RUM] = (size << 2) + (level << 3) + n(land.warm) * n(2);
    paid[TRADE_GOODS] = (level + n(2)) * (size + n(3)) + n(8);
    // BUG(1995) B64: in cold land the shift runs the product out of its sixteen bits.
    paid[TOOLS] =
        n(shift_left_in_sixteen_bits((level * size).0 as u16, (land.cold >> 1) + 1) as i16);
    paid[MUSKETS] = (n(5) - level + n(2) - n(i16::from(tribe.muskets()))) << 2;
    asked[HORSES] = n(tribe.horses()) / n((settlement_count >> 1) + 1);
    paid[HORSES] = (n(5) - level + n(4) - n(i16::from(tribe.horse_herds()))) << 2;

    VillagePrices {
        asked: asked.map(|price| price.0),
        paid: paid.map(|price| minimax(price.0, 0, MOST_A_VILLAGE_PAYS)),
    }
}

/// A capital pays double for the first eight kinds of goods and half as much again for the
/// last three, and asks double from silver on.
fn raise_for_a_capital(prices: &mut VillagePrices) {
    for paid in &mut prices.paid[..=SILVER] {
        *paid = paid.wrapping_mul(2);
    }
    for paid in &mut prices.paid[TRADE_GOODS..] {
        *paid = paid.wrapping_add(*paid >> 1);
    }
    for asked in &mut prices.asked[SILVER..] {
        *asked = asked.wrapping_mul(2);
    }
}

const DRIFT_ROUNDING: i16 = 50;
const DRIFT_FOR_A_STEP: i16 = 100;
const PRICE_OF_A_DRIFT_STEP: i16 = 2;

/// What the tribe's drift for a kind of goods takes off the price paid, when it is above
/// nought, or adds to the price asked, when it is below.
fn drift_steps(drift: i16) -> i16 {
    (drift.wrapping_add(DRIFT_ROUNDING) / DRIFT_FOR_A_STEP).wrapping_mul(PRICE_OF_A_DRIFT_STEP)
}

const DEBUG_SHOW_NATIVE_PRICES: i16 = 0x04;
const DEBUG_LINE_BYTES: usize = 80;
const DEBUG_LINE_COLUMN: i16 = 1;
const DEBUG_LINE_HEIGHT: i16 = 8;
const DEBUG_LINE_COLOR: i16 = 0x0f;

/// The line the debug option writes for a kind of goods: its name, what is asked and what
/// is paid. The 1995 Windows program then writes it nowhere.
fn report_for_debugging(game: &Game, goods: usize, asked: i16, paid: i16) {
    let mut line = [TERMINATOR; DEBUG_LINE_BYTES];
    append_text(
        &mut line,
        strings(&game.text_pool, game.goods_name_words[goods]),
        ROUTINE,
    );
    space_string(&mut line);
    say_number(&mut line, asked);
    space_string(&mut line);
    say_number(&mut line, paid);
    append_text(&mut line, b"\n", ROUTINE);
    let row = goods as i16 * DEBUG_LINE_HEIGHT + DEBUG_LINE_HEIGHT;
    write_in_color(DEBUG_LINE_COLUMN, row, DEBUG_LINE_COLOR);
}

/// Sets the two prices of each kind of goods against each other: the tribe's drift moves
/// one of them, each then loses half the other, and a price that was above nought before
/// stays at one or more.
fn haggle(game: &Game, tribe: &Tribe, prices: &mut VillagePrices) {
    let is_reported = game.debug_options & DEBUG_SHOW_NATIVE_PRICES != 0;
    for goods in 0..GOODS_KIND_COUNT {
        let (asked_at_first, paid_at_first) = (prices.asked[goods], prices.paid[goods]);
        let (mut asked, mut paid) = (asked_at_first, paid_at_first);
        let drift = tribe.goods_drift(goods);
        if drift > 0 {
            paid = paid.wrapping_sub(drift_steps(drift));
        } else if drift < 0 {
            asked = asked.wrapping_add(drift_steps(drift));
        }
        if is_reported && (asked != 0 || paid != 0) {
            report_for_debugging(game, goods, asked, paid);
        }
        let asked_before_halving = asked;
        asked = asked.wrapping_sub(paid >> 1);
        paid = paid.wrapping_sub(asked_before_halving >> 1);
        prices.asked[goods] = max_int_1030_ead6(i16::from(asked_at_first > 0), asked);
        prices.paid[goods] = max_int_1030_ead6(i16::from(paid_at_first > 0), paid);
    }
}

/// The original's `indian_supply_and_demand`: works out what the current settlement of
/// the current tribe asks for each kind of goods and what it pays for each.
///
/// The land two squares each way round the village is counted, and the prices follow from
/// it, from the village's size and from the tribe: its level, its herds and muskets, its
/// silver, how many settlements it has and how its trade in each kind of goods has
/// drifted. Every colony is made current on the way, and the last one stays so.
pub fn indian_supply_and_demand(game: &mut Game) {
    let village = game.settlements[game.current.settlement_record];
    let tribe = game.tribes[game.current.tribe_record];
    let is_left_out = squares_left_to_colonies(game, &village);
    let land = land_around(game, &village, i16::from(tribe.level()), &is_left_out);
    let settlement_count = settlements_of_current_tribe(game);

    let mut prices = prices_by_size_and_land(&village, &tribe, &land, settlement_count);
    if village.is_capital() {
        raise_for_a_capital(&mut prices);
    }
    haggle(game, &tribe, &mut prices);
    game.village_prices = prices;
}

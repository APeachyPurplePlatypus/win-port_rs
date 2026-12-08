//! Everything the current colony makes and uses in one turn.

use crate::arithmetic::{max_int_1018_b34f, max_ptr_1018_b55a, min_int_1018_b329};
use crate::cash_flow::{
    factory_cash_flow, simple_cash_flow, stock_of_current_colony, TALLIED_GOODS_COUNT,
};
use crate::colony::{Colony, JOBS_OFFSET};
use crate::colony_facts::{get_warehouse, has_building};
use crate::colony_fields::get_field;
use crate::colony_yield::compute_colonist_yield;
use crate::field_yield::compute_yield;
use crate::game::Game;
use crate::map_planes::{feature_get, map_get, terrain_at, ARCTIC};
use crate::nation::{has_father, Nation, TAX_OFFSET};
use crate::record::{field_position, table_byte};
use crate::resources::{resource_at, resource_bonus};
use crate::terrain::{TerrainFacts, YIELDS_OFFSET};

const ROUTINE: &str = "compute_colony_yield";

const FOOD: i16 = 0;
const LUMBER: i16 = 5;
const HORSES: i16 = 8;
const MUSKETS: i16 = 15;
const HAMMERS: usize = 16;
const CROSSES: usize = 17;
const BELLS: usize = 18;
const NO_GOODS: i8 = -1;
/// The colony's own square makes food and the best of the goods numbered from here.
const FIRST_OTHER_GOODS: i16 = 1;
const LAST_OTHER_GOODS: i16 = 7;

const DESERT: i16 = 1;
const FIRST_FOREST: i16 = 8;
const SCRUB_FOREST: i16 = 9;
const WETTER_SCRUB_FOREST: i16 = 17;
const MOUNTAINS: i16 = 27;
const HILLS: i16 = 28;

const RIVER: u8 = 0x40;
const MAJOR_RIVER: u8 = 0x80;
const PLOWED: u8 = 0x40;
const RESOURCES_THAT_GIVE_FOOD: [i16; 3] = [1, 2, 9];

const DISCOVERER: u8 = 0;
const EXPLORER: u8 = 1;

const REBELS_ARE_UNANIMOUS: u8 = 0x02;
const REBELS_ARE_A_MAJORITY: u8 = 0x04;

const STABLES: i16 = 17;
const PRINTING_PRESS: i16 = 19;
const NEWSPAPER: i16 = 20;
const CHURCH: i16 = 37;
const CATHEDRAL: i16 = 38;
const THOMAS_JEFFERSON: i16 = 15;
const THOMAS_PAINE: i16 = 17;

const FISHERMAN: u8 = 8;
const COLONY_MAP_SIDE: i16 = 5;
const FOOD_EATEN_BY_A_COLONIST: i16 = 2;
const HORSES_THAT_CAN_BREED: i16 = 2;
const HORSES_PER_BREEDING_PAIR_WITH_STABLES: i16 = 25;
const HORSES_PER_BREEDING_PAIR_WITHOUT_STABLES: i16 = 50;

/// The uses tallied last: the raw goods and the goods made from them.
const FACTORY_USES: [(i16, i16); 5] = [(6, 14), (2, 10), (3, 11), (4, 12), (1, 9)];
const LUMBER_USED_FOR_HAMMERS: i16 = 5;
const TOOLS_USED_FOR_MUSKETS: i16 = 14;

/// The square the current colony stands on, as the yield of the colony itself depends on it.
struct ColonySquare {
    terrain: i16,
    is_plowed: bool,
    river_size: i8,
    resource: i16,
    rebel_marks: u8,
    is_easiest_level: bool,
    is_second_easiest_level: bool,
}

fn current_colony(game: &Game) -> &Colony {
    &game.colonies[game.current.colony_record]
}

fn colony_square(game: &Game) -> ColonySquare {
    let colony = current_colony(game);
    let x = i16::from(colony.x());
    let y = i16::from(colony.y());
    let terrain_byte = map_get(game, x, y);
    let has_river = terrain_byte & RIVER != 0;
    let has_major_river = has_river && terrain_byte & MAJOR_RIVER != 0;
    let status = colony.status();
    let difficulty = game.header.difficulty();
    ColonySquare {
        terrain: terrain_at(game, x, y),
        is_plowed: feature_get(game, x, y) & PLOWED != 0,
        river_size: i8::from(has_river) + i8::from(has_major_river),
        resource: resource_at(game, x, y),
        rebel_marks: u8::from(status & REBELS_ARE_A_MAJORITY != 0)
            + u8::from(status & REBELS_ARE_UNANIMOUS != 0),
        is_easiest_level: difficulty == DISCOVERER,
        is_second_easiest_level: difficulty == EXPLORER,
    }
}

fn food_of_terrain(terrain: i16) -> u8 {
    let is_forest = (FIRST_FOREST..i16::from(ARCTIC)).contains(&terrain);
    match terrain {
        _ if terrain == i16::from(ARCTIC) => 0,
        DESERT | SCRUB_FOREST | WETTER_SCRUB_FOREST => 1,
        MOUNTAINS | HILLS => 2,
        _ if is_forest => 2,
        _ => 3,
    }
}

fn food_of_colony_square(square: &ColonySquare) -> u8 {
    let mut food = food_of_terrain(square.terrain);
    if square.is_easiest_level {
        food += 2;
    }
    if square.is_second_easiest_level {
        food += 1;
    }
    if square.is_plowed {
        food += 1;
    }
    if RESOURCES_THAT_GIVE_FOOD.contains(&square.resource) {
        food += 2;
    }
    food + square.rebel_marks
}

/// The best of the goods other than food and lumber that the colony's square gives, and
/// how much of them; no goods when the square gives none. The amount is kept in a signed
/// byte, as the original keeps it, so a yield past 127 is taken for a negative one.
fn other_goods_of_colony_square(game: &Game, square: &ColonySquare) -> (i8, i8) {
    let yields_of_terrain = field_position::<TerrainFacts>(square.terrain, YIELDS_OFFSET);
    let mut best_goods = NO_GOODS;
    let mut best_amount: i8 = 0;
    for goods in (FIRST_OTHER_GOODS..=LAST_OTHER_GOODS).filter(|goods| *goods != LUMBER) {
        let position = yields_of_terrain + i32::from(goods);
        let from_terrain = i16::from(table_byte(&game.terrain_facts, position, ROUTINE));
        let bonus = resource_bonus(square.resource, goods);
        let amount = if bonus < 0 {
            from_terrain << 1
        } else {
            from_terrain + bonus
        };
        if i16::from(best_amount) < amount {
            best_goods = goods as i8;
            best_amount = amount as i8;
        }
    }
    if best_goods < 0 {
        return (best_goods, best_amount);
    }
    let extra = i8::from(square.is_easiest_level)
        .wrapping_add(square.river_size)
        .wrapping_add(square.rebel_marks as i8);
    (best_goods, best_amount.wrapping_add(extra))
}

fn add_to_production(game: &mut Game, goods: i16, amount: i16) {
    assert!(
        (0..TALLIED_GOODS_COUNT as i16).contains(&goods),
        "{ROUTINE} tallies goods {goods}, and {TALLIED_GOODS_COUNT} kinds are tallied"
    );
    let made = &mut game.cash_flow.production[goods as usize];
    *made = made.wrapping_add(amount);
}

fn job_of_worker(game: &Game, worker: i8) -> u8 {
    let jobs = field_position::<Colony>(game.current.colony_record as i16, JOBS_OFFSET);
    table_byte(&game.colonies, jobs + i32::from(worker), ROUTINE)
}

fn add_what_the_fields_make(game: &mut Game) {
    for row in 0..COLONY_MAP_SIDE {
        for column in 0..COLONY_MAP_SIDE {
            let made = compute_yield(game, column, row, true);
            if made.kind < 0 {
                continue;
            }
            if job_of_worker(game, get_field(game, column, row)) == FISHERMAN {
                game.fish_food = game.fish_food.wrapping_add(made.amount as u8);
            }
            add_to_production(game, made.kind, made.amount);
        }
    }
}

fn add_what_the_buildings_make(game: &mut Game) {
    let mut colonist = 0;
    while i16::from(current_colony(game).population()) > colonist {
        let made = compute_colonist_yield(game, colonist);
        if made.good >= 0 {
            add_to_production(game, made.good, made.amount);
        }
        colonist += 1;
    }
}

fn half_as_much_again(amount: i16) -> i16 {
    amount.wrapping_add((amount as u16 >> 1) as i16)
}

fn add_crosses_and_bells(game: &mut Game) {
    let crosses = 1
        + i16::from(has_building(game, CHURCH) != 0)
        + i16::from(has_building(game, CATHEDRAL) != 0);
    add_to_production(game, CROSSES as i16, crosses);

    game.bells_extra = 0;
    let owner = i16::from(current_colony(game).nation());
    let mut bells = game.cash_flow.production[BELLS].wrapping_add(1);
    if has_father(&game.nations, owner, THOMAS_JEFFERSON) {
        bells = half_as_much_again(bells);
    }
    if has_father(&game.nations, owner, THOMAS_PAINE) {
        let tax_position = field_position::<Nation>(owner, TAX_OFFSET);
        let tax = i16::from(table_byte(&game.nations, tax_position, ROUTINE) as i8);
        let from_tax = (tax as u16).wrapping_mul(bells as u16) / 100;
        bells = bells.wrapping_add(from_tax as i16);
    }
    bells = bells.wrapping_add(i16::from(game.bells_extra));
    if has_building(game, NEWSPAPER) != 0 {
        bells = bells.wrapping_shl(1);
    } else if has_building(game, PRINTING_PRESS) != 0 {
        bells = half_as_much_again(bells);
    }
    game.cash_flow.production[BELLS] = bells;
}

/// How many horses the colony's herd would add this turn if it were fed.
fn horses_that_would_breed(game: &Game, horses: i16) -> i16 {
    if horses < HORSES_THAT_CAN_BREED {
        return 0;
    }
    let horses_per_pair = if has_building(game, STABLES) == 0 {
        HORSES_PER_BREEDING_PAIR_WITHOUT_STABLES
    } else {
        HORSES_PER_BREEDING_PAIR_WITH_STABLES
    };
    let pairs = horses.wrapping_add(horses_per_pair).wrapping_sub(1) / horses_per_pair;
    pairs.wrapping_mul(2)
}

/// Tallies the horses bred and the food the colonists and the horses eat. The horses get
/// half the food the colonists leave, and no more than the warehouse has room for.
fn tally_food_and_horses(game: &mut Game) {
    let horses = stock_of_current_colony(game, HORSES, ROUTINE);
    let would_breed = horses_that_would_breed(game, horses);
    let eaten_by_colonists =
        i16::from(current_colony(game).population()).wrapping_mul(FOOD_EATEN_BY_A_COLONIST);
    let made = game.cash_flow.production[FOOD as usize];
    let left_by_colonists = max_int_1018_b34f(0, made.wrapping_sub(eaten_by_colonists));
    let food_for_horses = min_int_1018_b329(would_breed, left_by_colonists.wrapping_add(1) >> 1);
    let room = get_warehouse(game).wrapping_sub(horses);
    let eaten_by_horses = min_int_1018_b329(food_for_horses, *max_ptr_1018_b55a(&0, &room));

    add_to_production(game, HORSES, would_breed);
    game.cash_flow.shortfall[HORSES as usize] = would_breed.wrapping_sub(eaten_by_horses);
    simple_cash_flow(game, FOOD, eaten_by_colonists.wrapping_add(eaten_by_horses));
}

fn tally_what_the_buildings_use(game: &mut Game) {
    simple_cash_flow(
        game,
        LUMBER_USED_FOR_HAMMERS,
        game.cash_flow.production[HAMMERS],
    );
    for (raw_goods, finished_goods) in FACTORY_USES {
        factory_cash_flow(game, raw_goods, finished_goods);
    }
    simple_cash_flow(
        game,
        TOOLS_USED_FOR_MUSKETS,
        game.cash_flow.production[MUSKETS as usize],
    );
}

/// The original's `compute_colony_yield`: works out what the current colony makes this
/// turn of every kind of goods, of hammers, crosses and bells, and what it uses up in
/// making it. The colony's own square gives food and the best of its other goods; the
/// worked fields and the people in buildings add theirs; horses breed as far as there is
/// food and room for them.
pub fn compute_colony_yield(game: &mut Game) {
    game.fish_food = 0;
    game.depletion_rolls = 0;
    let square = colony_square(game);
    game.center_food = food_of_colony_square(&square);
    (game.center_goods, game.center_amount) = other_goods_of_colony_square(game, &square);

    game.cash_flow.production = [0; TALLIED_GOODS_COUNT];
    add_to_production(game, FOOD, i16::from(game.center_food));
    if game.center_goods >= 0 {
        add_to_production(
            game,
            i16::from(game.center_goods),
            i16::from(game.center_amount),
        );
    }
    add_what_the_fields_make(game);
    add_what_the_buildings_make(game);
    add_crosses_and_bells(game);
    tally_food_and_horses(game);
    tally_what_the_buildings_use(game);
}

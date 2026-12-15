//! Where a colonist of the current colony should work: the best free square of the colony's
//! ring and the outdoor job to do there.

use crate::arithmetic::{max_int_1018_b34f, max_ptr_1018_b55a, min_int_1018_b329};
use crate::colony::{
    Colony, JOBS_OFFSET, SPECIALTIES_OFFSET, STOCK_OFFSET, WORKPLACES_OFFSET, WORKPLACE_COUNT,
};
use crate::colony_facts::{building_level, get_warehouse, job_is_useful};
use crate::colony_fields::reached_field_count;
use crate::colony_people::{get_job, job_count};
use crate::colony_production::compute_colony_yield;
use crate::control_chain::Controls;
use crate::field_yield::{compute_yield, FieldYield};
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::job_setting::set_job;
use crate::land_taking::set_field;
use crate::map_planes::{land_region_at, terrain_at};
use crate::map_searches::top_unit_in_square;
use crate::nation::is_played_by_a_person;
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_byte};
use crate::terrain::{TerrainFacts, BEST_GOODS_VALUE_OFFSET};
use crate::tribe::{pissed, TRIBE_COUNT};
use crate::unit_chain::next_unit;
use crate::unit_type::{unit_type_byte, DEFENCE_OFFSET};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "preassign_colonist_to_field";

/// How many jobs a colonist can do in the colony's fields, from the farmer's on.
pub const PAIRED_JOB_COUNT: usize = 19;
/// For each job, the job done in a building with what it makes, or -1.
pub type PairedJobTable = [i8; PAIRED_JOB_COUNT];

const FOOD: i16 = 0;
const LUMBER: i16 = 5;
const ORE: i16 = 6;

const FARMER: i16 = 0;
const LUMBERJACK: i16 = 5;
const FISHERMAN: i16 = 8;
const OUTDOOR_JOB_COUNT: i16 = 9;
const CARPENTER: i16 = 13;
const TEACHER: i16 = 18;

const ARMORY: i16 = 3;
const BLACKSMITHS_SHOP: i16 = 40;

const BOREAL_FOREST: i16 = 8;
const ARCTIC: i16 = 24;

const MIDDLE_OF_COLONY_MAP: i16 = 2;
const NOBODY: i8 = -1;
const UNCLAIMED_BELOW: i8 = 0;

/// A `want` from here down only asks for the best figures, and leaves the colonist as it was.
const FIGURES_ONLY: i16 = -2;
const ANSWER_GIVEN_WORK: i16 = 0;
const ANSWER_NO_WORK: i16 = 1;

/// A `want` that takes whichever job pays best.
const ANY_JOB: i16 = -1;
/// The people a colony's record holds: one job byte each.
const PEOPLE_IN_A_COLONY: usize = SPECIALTIES_OFFSET - JOBS_OFFSET;

const PEOPLE_FOR_A_CARPENTER: i8 = 3;
const DEFENDED_ABOVE: u8 = 1;
const YIELD_SHIFT: u32 = 3;
const NEAREST_SQUARE_BONUS: i16 = 7;
const FISH_BONUS: i16 = 8;
const FOOD_SHIFT: u32 = 5;
const LITTLE_LUMBER: i16 = 10;
const FOREST_COST_WITHOUT_LUMBER: i16 = 0x18;
const FOREST_PENALTY_WITHOUT_LUMBER: i16 = 10;
const FOOD_PRICE_WHILE_GROWING: i16 = 4;
const LEAST_FOOD_PRICE_FOR_A_PERSON: i16 = 1;
const ORE_HUNGRY_POPULATION: i8 = 8;
const ORE_HUNGRY_TURN: i16 = 0x50;
const ORE_BONUS: i16 = 2;
const LUMBER_ENOUGH: u16 = 2;
const CALM_TRIBE_COST: i16 = 4;

/// What stays the same while the squares are scored, and the one terrain the scoring
/// carries from square to square.
struct Planning {
    want: i16,
    nation: i16,
    is_for_a_person: bool,
    warehouse_capacity: i16,
    armed_units: i16,
    region: i16,
    is_food_short: bool,
    original_job: i16,
    reached_field_count: usize,
    // BUG(1995) B13: the terrain is only looked up in a food shortage, and read either way.
    terrain_seen: i16,
}

/// The best square and job found so far.
struct Best {
    score: i16,
    kind: i16,
    amount: i16,
    column: i16,
    row: i16,
}

/// The original's `preassign_colonist_to_field`: scores every free square of the current
/// colony's ring for each outdoor job and puts the colonist on the best, answering 0 when it
/// found work and 1 when it did not. A `want` of nought or more tries that job alone; at
/// -2 or below the colonist is put back as it was. The best amount and score are left in
/// the game.
#[allow(clippy::too_many_arguments)]
pub fn preassign_colonist_to_field(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    colonist: i16,
    want: i16,
    fonts: PopupFonts,
) -> i16 {
    let colony = current_colony(game);
    let nation = i16::from(colony.nation());
    let is_for_a_person = is_played_by_a_person(&game.nation_texts, nation, ROUTINE);
    let warehouse_capacity = get_warehouse(game);
    let (armed_units, region) = if is_for_a_person {
        (0, 0)
    } else {
        let armed_units = armed_units_in_colony(game, host, controls, report, fonts);
        let region = land_region_at(game, i16::from(colony.x()), i16::from(colony.y()));
        (armed_units, region)
    };
    let original_job = get_job(game, colonist);
    set_job(
        game, host, clock, controls, report, colonist, TEACHER, fonts,
    );
    compute_colony_yield(game);
    let is_food_short = is_food_short(game, is_for_a_person);
    let mut best = Best {
        score: 0,
        kind: -1,
        amount: 0,
        column: 0,
        row: 0,
    };
    if !is_food_short && want < 0 && is_for_a_person && needs_a_carpenter(game) {
        set_job(
            game, host, clock, controls, report, colonist, CARPENTER, fonts,
        );
        note_best_figures(game, &best);
        return ANSWER_GIVEN_WORK;
    }

    let mut planning = Planning {
        want,
        nation,
        is_for_a_person,
        warehouse_capacity,
        armed_units,
        region,
        is_food_short,
        original_job,
        reached_field_count: reached_field_count(game, ROUTINE),
        terrain_seen: 0,
    };
    game.is_placing_on_trial = true;
    for field in 0..planning.reached_field_count {
        let column = i16::from(game.steps.field_column_steps[field]) + MIDDLE_OF_COLONY_MAP;
        let row = i16::from(game.steps.field_row_steps[field]) + MIDDLE_OF_COLONY_MAP;
        if !is_field_free(game, &planning, field, column, row) {
            continue;
        }
        set_field(
            game,
            host,
            controls,
            report,
            column,
            row,
            colonist as i8,
            fonts,
        );
        for job in 0..OUTDOOR_JOB_COUNT {
            if want >= 0 && job != want {
                continue;
            }
            set_job(game, host, clock, controls, report, colonist, job, fonts);
            let worked = compute_yield(game, column, row, false);
            let score = score_of(game, &mut planning, column, row, job, worked);
            if score > best.score {
                best = Best {
                    score,
                    kind: worked.kind,
                    amount: worked.amount,
                    column,
                    row,
                };
            }
        }
        set_field(game, host, controls, report, column, row, NOBODY, fonts);
    }
    game.is_placing_on_trial = false;

    let answer = if best.kind >= 0 {
        ANSWER_GIVEN_WORK
    } else {
        ANSWER_NO_WORK
    };
    if best.kind >= 0 && want > FIGURES_ONLY {
        set_field(
            game,
            host,
            controls,
            report,
            best.column,
            best.row,
            colonist as i8,
            fonts,
        );
        set_job(
            game, host, clock, controls, report, colonist, best.kind, fonts,
        );
    } else {
        set_job(
            game,
            host,
            clock,
            controls,
            report,
            colonist,
            original_job,
            fonts,
        );
        best.amount = 0;
    }
    note_best_figures(game, &best);
    answer
}

fn note_best_figures(game: &mut Game, best: &Best) {
    game.best_job_amount = best.amount;
    game.best_job_score = best.score;
}

fn armed_units_in_colony(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) -> i16 {
    let colony = current_colony(game);
    let (x, y) = (i16::from(colony.x()), i16::from(colony.y()));
    let mut armed_units: i16 = 0;
    let mut unit = top_unit_in_square(game, host, controls, report, x, y, fonts);
    while unit >= 0 {
        let kind = game.units.records[unit as usize].kind();
        if unit_type_byte(&game.unit_types, kind, DEFENCE_OFFSET, ROUTINE) > DEFENDED_ABOVE {
            armed_units = armed_units.wrapping_add(1);
        }
        unit = next_unit(&game.units, unit);
    }
    armed_units
}

/// Whether the colony makes less food than it eats, with the colony left to the computer's
/// own manager, and for a computer colony a warehouse already full, counting as none.
fn is_food_short(game: &Game, is_for_a_person: bool) -> bool {
    let food = FOOD as usize;
    let food_stock = stock(game, FOOD);
    let is_short = game.cash_flow.production[food] < game.cash_flow.consumption[food];
    let is_stock_ample = get_warehouse(game) < food_stock
        || game.cash_flow.deficit[food].wrapping_shl(4) < food_stock;
    is_short && !game.is_colony_managed_by_computer && (is_for_a_person || !is_stock_ample)
}

fn needs_a_carpenter(game: &Game) -> bool {
    let colony = current_colony(game);
    job_count(game, CARPENTER) == 0
        && colony.population() >= PEOPLE_FOR_A_CARPENTER
        && colony.construction_item() as i8 >= 0
}

fn is_field_free(game: &Game, planning: &Planning, field: usize, column: i16, row: i16) -> bool {
    let (column, row) = (column as usize, row as usize);
    let worker = current_colony(game).0[WORKPLACES_OFFSET + field] as i8;
    let is_claimed = game.land_claims[column][row] >= UNCLAIMED_BELOW;
    game.grid_marks[column][row] == 0 && !(planning.is_for_a_person && is_claimed) && worker < 0
}

/// How well a job pays on a square: its yield, cut to the room the warehouse has, then
/// weighed by the colony's needs when the caller wants the colonist placed.
fn score_of(
    game: &Game,
    planning: &mut Planning,
    column: i16,
    row: i16,
    job: i16,
    worked: FieldYield,
) -> i16 {
    let is_placing = planning.want < 0;
    let mut score = worked.amount;
    if is_placing {
        let room = planning
            .warehouse_capacity
            .wrapping_sub(stock(game, worked.kind));
        score = min_int_1018_b329(score, max_int_1018_b34f(1, room));
    }
    score = score.wrapping_shl(YIELD_SHIFT);
    if score != 0 {
        let distance = (column - MIDDLE_OF_COLONY_MAP).abs() + (row - MIDDLE_OF_COLONY_MAP).abs();
        score = score.wrapping_add(NEAREST_SQUARE_BONUS - distance);
    }
    if is_placing && job == planning.original_job && planning.is_for_a_person {
        score = score.wrapping_mul(2);
    }
    if !is_placing {
        return score;
    }
    if planning.is_food_short {
        food_score(game, planning, column, row, job, score)
    } else {
        priced_score(game, planning, column, row, job, worked.kind, score)
    }
}

/// In a food shortage food and fish come first, less what the land is worth otherwise.
fn food_score(
    game: &Game,
    planning: &mut Planning,
    column: i16,
    row: i16,
    job: i16,
    mut score: i16,
) -> i16 {
    if job == FARMER || job == FISHERMAN {
        if job == FISHERMAN && score != 0 {
            score = score.wrapping_add(FISH_BONUS);
        }
        score = score.wrapping_shl(FOOD_SHIFT);
        if score != 0 {
            let colony = current_colony(game);
            let x = i16::from(colony.x()) + column - MIDDLE_OF_COLONY_MAP;
            let y = i16::from(colony.y()) + row - MIDDLE_OF_COLONY_MAP;
            planning.terrain_seen = terrain_at(game, x, y);
            let mut cost = i16::from(best_goods_value(game, planning.terrain_seen));
            if is_forest_without_lumber(game, planning.terrain_seen) {
                cost = cost.wrapping_add(FOREST_COST_WITHOUT_LUMBER);
            }
            score = max_int_1018_b34f(1, score.wrapping_sub(cost));
        }
    }
    if claim_of(game, column, row) >= UNCLAIMED_BELOW {
        score >>= 1;
    }
    score
}

/// Out of a food shortage each goods is priced for the nation, weighed by what the colony
/// lacks and by the tribe the square would anger.
fn priced_score(
    game: &Game,
    planning: &Planning,
    column: i16,
    row: i16,
    job: i16,
    kind: i16,
    mut score: i16,
) -> i16 {
    let price = price_of(game, planning, job, kind);
    let mut weight = price.wrapping_add(1);
    let goods = kind as usize;
    let cash_flow = &game.cash_flow;
    if cash_flow.deficit[goods] != 0 || cash_flow.shortfall[goods] != 0 {
        weight = weight.wrapping_add(1);
        if cash_flow.shortfall[goods] != 0 {
            score = score.wrapping_mul(2);
        }
    } else if job == LUMBERJACK && lumber_in_hand(game) >= LUMBER_ENOUGH {
        weight = weight.wrapping_sub(1);
    }
    let paired_job = i16::from(game.paired_jobs[job as usize]);
    weight = weight.wrapping_add(job_is_useful(game, paired_job));
    let claim = claim_of(game, column, row);
    if claim >= UNCLAIMED_BELOW {
        weight = weight.wrapping_sub(claim_cost(game, planning, i16::from(claim)));
    }
    weight = max_int_1018_b34f(0, weight);
    // BUG(1995) B13: the price is in the weight already and is added to it again.
    score = weight.wrapping_add(price).wrapping_mul(score);
    if kind != LUMBER && is_forest_without_lumber(game, planning.terrain_seen) {
        score = score.wrapping_sub(FOREST_PENALTY_WITHOUT_LUMBER);
    }
    score
}

fn price_of(game: &Game, planning: &Planning, job: i16, kind: i16) -> i16 {
    let colony = current_colony(game);
    if job == FISHERMAN || job == FARMER {
        let room_to_grow = (planning.reached_field_count * 2) as i8;
        let price = if colony.population() < room_to_grow && game.is_colony_managed_by_computer {
            FOOD_PRICE_WHILE_GROWING
        } else {
            0
        };
        return match planning.is_for_a_person {
            true => max_int_1018_b34f(LEAST_FOOD_PRICE_FOR_A_PERSON, price),
            false => price,
        };
    }
    let nation_values = game
        .goods_values
        .get(planning.nation as usize)
        .unwrap_or_else(|| panic!("{ROUTINE} prices goods for nation {}", planning.nation));
    let mut price = i16::from(nation_values[kind as usize]);
    let is_ore_wanted = !planning.is_for_a_person
        && kind == ORE
        && colony.population() >= ORE_HUNGRY_POPULATION
        && game.header.turn_counter() >= ORE_HUNGRY_TURN;
    if is_ore_wanted {
        price = price.wrapping_add(ORE_BONUS);
        let ranks = &game.standings.ranks;
        if ranks[planning.nation as usize] >= ranks[game.header.player_nation() as usize] {
            price = price.wrapping_add(building_level(game, BLACKSMITHS_SHOP));
            price = price.wrapping_add(building_level(game, ARMORY).wrapping_mul(2));
        }
    }
    price
}

/// What working a claimed square costs in the tribe's goodwill: more where it is the
/// stronger, less for each armed unit in the colony.
fn claim_cost(game: &Game, planning: &Planning, claim: i16) -> i16 {
    // BUG(1995) B116: the claim is a nation number and is read as a tribe's.
    let tribe = claim;
    assert!(
        (tribe as usize) < TRIBE_COUNT,
        "{ROUTINE} reads tribe {tribe}'s anger and strength, past the tribe tables"
    );
    let nation = planning.nation as usize;
    let region = usize::try_from(planning.region)
        .unwrap_or_else(|_| panic!("{ROUTINE} reads body of land {}", planning.region));
    let mut cost = CALM_TRIBE_COST.wrapping_sub(pissed(&game.tribes, tribe, planning.nation));
    if game.regions.defences[nation][region] < game.tribe_region_strengths[tribe as usize][region] {
        cost = cost.wrapping_mul(2);
    }
    if game.standings.defence_strengths[nation] < game.tribe_strengths[tribe as usize] {
        cost = cost.wrapping_mul(3) >> 1;
    }
    *max_ptr_1018_b55a(&0, &cost.wrapping_sub(planning.armed_units))
}

fn is_forest_without_lumber(game: &Game, terrain: i16) -> bool {
    (BOREAL_FOREST..ARCTIC).contains(&terrain)
        && stock(game, LUMBER) <= LITTLE_LUMBER
        && game.cash_flow.production[LUMBER as usize] == 0
}

fn lumber_in_hand(game: &Game) -> u16 {
    stock(game, LUMBER).wrapping_add(game.cash_flow.production[LUMBER as usize]) as u16
}

fn best_goods_value(game: &Game, terrain: i16) -> u8 {
    let position = field_position::<TerrainFacts>(terrain, BEST_GOODS_VALUE_OFFSET);
    table_byte(&game.terrain_facts, position, ROUTINE)
}

fn claim_of(game: &Game, column: i16, row: i16) -> i8 {
    game.land_claims[column as usize][row as usize]
}

fn stock(game: &Game, goods: i16) -> i16 {
    let at = STOCK_OFFSET + 2 * goods as usize;
    let record = &current_colony(game).0;
    i16::from_le_bytes([record[at], record[at + 1]])
}

fn current_colony(game: &Game) -> Colony {
    game.colonies[game.current.colony_record]
}

/// The original's `preassign_colonists_to_fields`: each of the current colony's people who
/// works no field and holds an outdoor job is put to work on the colony's land, as
/// [`preassign_colonist_to_field`] picks; one it finds no work for becomes a carpenter.
pub fn preassign_colonists_to_fields(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let is_on_a_field = people_on_fields(&current_colony(game));
    let population = i16::from(current_colony(game).population());
    for colonist in 0..population {
        if is_on_a_field[colonist as usize] || get_job(game, colonist) >= OUTDOOR_JOB_COUNT {
            continue;
        }
        let answer = preassign_colonist_to_field(
            game, host, clock, controls, report, colonist, ANY_JOB, fonts,
        );
        if answer != ANSWER_GIVEN_WORK {
            set_job(
                game, host, clock, controls, report, colonist, CARPENTER, fonts,
            );
        }
    }
}

/// Which of the colony's people work one of its fields. The original marks them in a list
/// of one place per person the record holds, so a colony with more people, or a field
/// worked by a person past them, would mark or read past it.
fn people_on_fields(colony: &Colony) -> [bool; PEOPLE_IN_A_COLONY] {
    let population = colony.population();
    assert!(
        population as usize <= PEOPLE_IN_A_COLONY || population < 0,
        "preassign_colonists_to_fields counts {population} people, more than a colony holds"
    );
    let mut is_on_a_field = [false; PEOPLE_IN_A_COLONY];
    for &worker in &colony.0[WORKPLACES_OFFSET..][..WORKPLACE_COUNT] {
        let worker = worker as i8;
        if worker < 0 {
            continue;
        }
        assert!(
            (worker as usize) < PEOPLE_IN_A_COLONY,
            "preassign_colonists_to_fields finds person {worker} on a field, past the last"
        );
        is_on_a_field[worker as usize] = true;
    }
    is_on_a_field
}

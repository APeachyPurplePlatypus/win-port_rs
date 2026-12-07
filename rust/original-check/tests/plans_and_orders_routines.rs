//! The ported routines for the computer's plans and strategies, and some small ones about
//! units, their orders and what is known of a colony, give the same results as the original
//! ones.

use colonization_rules::colony_facts::set_see;
use colonization_rules::game::Game;
use colonization_rules::map::MapSize;
use colonization_rules::strategy::{
    add_plan, add_strategy, at_plan, clear_plan, kill_plan, kill_strategy, push_plan,
    push_strategy, Plan, PLANS_OF_A_NATION, PLAN_COUNT, PLAN_RECORD_BYTES, STRATEGIES_OF_A_NATION,
    STRATEGY_COUNT,
};
use colonization_rules::unit_facts::{
    check_for_colonist, find_my_close_unit, get_next_active_unit, make_fake_type, order_to,
    unspot_unit,
};
use colonization_rules::village::menace;
use original_check::{assert_matches_original, pattern_byte};

const EUROPEAN_NATION_COUNT: i16 = 4;
const UNIT_RECORD_BYTES: usize = 28;
const UNIT_X_OFFSET: usize = 0;
const UNIT_Y_OFFSET: usize = 1;
const UNIT_KIND_OFFSET: usize = 2;
const UNIT_OWNER_AND_FLAGS_OFFSET: usize = 3;
const UNIT_HOME_OFFSET: usize = 6;
const UNIT_ORDERS_OFFSET: usize = 8;
const UNIT_TYPE_RECORD_BYTES: usize = 14;
const UNIT_TYPE_MOVES_OFFSET: usize = 4;
const COLONY_RECORD_BYTES: usize = 202;
const BUILDING_GREATER_OFFSET: usize = 4;
const TRIBE_ANGER_OFFSET: usize = 70;
const SETTLEMENT_ANGER_OFFSET: usize = 10;
const HEADER_UNIT_COUNT_OFFSET: usize = 28;

/// Match `oracle/groups/plans_and_orders.c`.
const ORDERED_UNIT_COUNT: usize = 8;
const SENT_UNIT_PATTERN_SALT: usize = 197;
const FAKE_TYPE_PATTERN_SALT: usize = 199;
const SEEN_COLONY_PATTERN_SALT: usize = 211;
const SEEN_COLONY_COUNT: usize = 4;
const BUILDING_COUNT: usize = 42;
const CHECKED_UNIT: i16 = 2;
const NOT_NOTED: i16 = -9;
const ACTIVE_UNIT_MAP_SIDE: i16 = 20;
const ACTIVE_UNIT_SQUARE: u8 = 5;
const SENTRY: u8 = 1;

/// Not part of any table: tells one nation's rows from another's in the patterns.
const PLAN_PATTERN_SALT: usize = 223;
const STRATEGY_PATTERN_SALT: usize = 227;
const NO_KIND: i8 = -1;
const NOT_USED: i16 = 0;

fn extend_with_i16s(bytes: &mut Vec<u8>, values: &[i16]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

fn set_header_i16(game: &mut Game, offset: usize, value: i16) {
    game.header.0[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

fn plan(x: i8, y: i8, kind: i8, priority: i8) -> Plan {
    Plan([x as u8, y as u8, kind as u8, priority as u8])
}

const EMPTY_PLAN: Plan = Plan([0, 0, NO_KIND as u8, 0]);

type Plans = [Plan; PLAN_COUNT];
type Strategies = [Plan; STRATEGY_COUNT];
type PlanRow = [Plan; PLANS_OF_A_NATION];
type StrategyRow = [Plan; STRATEGIES_OF_A_NATION];

fn patterned_plans() -> Plans {
    std::array::from_fn(|entry| {
        Plan(std::array::from_fn(|offset| {
            pattern_byte(entry * PLAN_RECORD_BYTES + offset, PLAN_PATTERN_SALT)
        }))
    })
}

fn patterned_strategies() -> Strategies {
    std::array::from_fn(|entry| {
        Plan(std::array::from_fn(|offset| {
            pattern_byte(entry * PLAN_RECORD_BYTES + offset, STRATEGY_PATTERN_SALT)
        }))
    })
}

/// The patterned plans with one nation's row replaced.
fn plans_with_row(nation: i16, row: &PlanRow) -> Plans {
    let mut plans = patterned_plans();
    let first = nation as usize * PLANS_OF_A_NATION;
    plans[first..first + PLANS_OF_A_NATION].copy_from_slice(row);
    plans
}

/// The patterned strategies with one nation's row replaced.
fn strategies_with_row(nation: i16, row: &StrategyRow) -> Strategies {
    let mut strategies = patterned_strategies();
    let first = nation as usize * STRATEGIES_OF_A_NATION;
    strategies[first..first + STRATEGIES_OF_A_NATION].copy_from_slice(row);
    strategies
}

/// Plans in the order the game keeps them, the most important first, each for a square
/// and a kind of its own, with the last `empty_count` places empty.
fn ranked_plan_row(empty_count: usize) -> PlanRow {
    std::array::from_fn(|place| {
        if place >= PLANS_OF_A_NATION - empty_count {
            EMPTY_PLAN
        } else {
            plan(
                (place % 8) as i8,
                (place / 8) as i8,
                (place % 5) as i8,
                100 - place as i8,
            )
        }
    })
}

/// Plans for few squares and kinds, so that many share theirs, with priorities of every
/// size and both signs.
fn crowded_plan_row() -> PlanRow {
    std::array::from_fn(|place| {
        plan(
            (place % 4) as i8,
            (place % 3) as i8,
            (place % 2) as i8,
            (place * 37) as u8 as i8,
        )
    })
}

/// Strategies of several kinds at squares nearer to and further from one square, with
/// empty ones among them.
fn scattered_strategy_row() -> StrategyRow {
    std::array::from_fn(|place| {
        if place % 5 == 4 {
            EMPTY_PLAN
        } else {
            plan(
                3 + (place % 4) as i8,
                3 + (place / 4) as i8 * 2,
                (place % 3) as i8,
                10 + (place * 7 % 30) as i8,
            )
        }
    })
}

/// The scattered strategies moved west of the map's first column, where a column is a
/// negative number.
fn strategy_row_west_of_the_map() -> StrategyRow {
    scattered_strategy_row().map(|strategy| {
        let [x, y, kind, priority] = strategy.0;
        Plan([(x as i8).wrapping_neg() as u8, y, kind, priority])
    })
}

/// One plan, of the least priority that matters, before empty places.
fn row_of_one_slight_plan() -> PlanRow {
    std::array::from_fn(|place| {
        if place == 0 {
            plan(1, 1, 1, 1)
        } else {
            EMPTY_PLAN
        }
    })
}

/// What the original is sent for a case of plans and strategies.
fn plans_case_input(plans: &Plans, strategies: &Strategies, arguments: &[i16]) -> Vec<u8> {
    const ARGUMENT_COUNT: usize = 6;

    let mut input: Vec<u8> = plans.iter().flat_map(|plan| plan.0).collect();
    input.extend(strategies.iter().flat_map(|strategy| strategy.0));
    let mut all_arguments = [NOT_USED; ARGUMENT_COUNT];
    all_arguments[..arguments.len()].copy_from_slice(arguments);
    extend_with_i16s(&mut input, &all_arguments);
    input
}

fn game_with(plans: &Plans, strategies: &Strategies) -> Game {
    let mut game = Game::blank();
    game.plans = *plans;
    game.strategies = *strategies;
    game
}

fn plans_and_strategies_of(game: &Game) -> Vec<u8> {
    let plans = game.plans.iter().flat_map(|plan| plan.0);
    plans
        .chain(game.strategies.iter().flat_map(|strategy| strategy.0))
        .collect()
}

/// Runs a routine that changes the plans or the strategies over the given cases, each the
/// two tables and the routine's arguments, and compares both tables with the original's.
fn assert_plans_routine_matches(
    routine: &str,
    cases: &[(Plans, Strategies, Vec<i16>)],
    ported_routine: fn(&mut Game, &[i16]),
) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (plans, strategies, arguments) in cases {
        oracle_input.extend(plans_case_input(plans, strategies, arguments));
        let mut game = game_with(plans, strategies);
        ported_routine(&mut game, arguments);
        ported_results.extend(plans_and_strategies_of(&game));
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// The first plan of each European power, the last, and some between.
#[test]
fn kill_plan_matches_the_original() {
    let mut cases = Vec::new();
    for nation in 0..EUROPEAN_NATION_COUNT {
        for plan in [0, 1, 31, 62, 63] {
            cases.push((
                patterned_plans(),
                patterned_strategies(),
                vec![nation, plan],
            ));
        }
    }
    assert_plans_routine_matches("kill_plan", &cases, |game, arguments| {
        kill_plan(&mut game.plans, arguments[0], arguments[1]);
    });
}

/// Room made at the first place of each European power's plans, at the last two, between,
/// and at places past the row, where nothing moves.
///
/// Left out: a place before the row, from where the original moves plans of the row
/// before, or bytes from before the table.
#[test]
fn push_plan_matches_the_original() {
    let mut cases = Vec::new();
    for nation in 0..EUROPEAN_NATION_COUNT {
        for place in [0, 1, 30, 62, 63, 64, 70] {
            cases.push((
                patterned_plans(),
                patterned_strategies(),
                vec![nation, place],
            ));
        }
    }
    assert_plans_routine_matches("push_plan", &cases, |game, arguments| {
        push_plan(&mut game.plans, arguments[0], arguments[1]);
    });
}

/// The same for the strategies.
#[test]
fn push_strategy_matches_the_original() {
    let mut cases = Vec::new();
    for nation in 0..EUROPEAN_NATION_COUNT {
        for place in [0, 1, 7, 14, 15, 16, 20] {
            cases.push((
                patterned_plans(),
                patterned_strategies(),
                vec![nation, place],
            ));
        }
    }
    assert_plans_routine_matches("push_strategy", &cases, |game, arguments| {
        push_strategy(&mut game.strategies, arguments[0], arguments[1]);
    });
}

/// Each European power with the crowded plans, asked about every square and kind the plans
/// have, squares and kinds they do not, and numbers whose low bytes are a square's or a
/// kind's; and with plans in ranked order, one plan that barely matters and patterned ones.
#[test]
fn at_plan_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for nation in 0..EUROPEAN_NATION_COUNT {
        let tables = [
            plans_with_row(nation, &crowded_plan_row()),
            plans_with_row(nation, &ranked_plan_row(6)),
            plans_with_row(nation, &row_of_one_slight_plan()),
            patterned_plans(),
        ];
        for plans in tables {
            for x in [0, 1, 2, 3, 4, 0x103] {
                for y in [0, 1, 2, 3, 0x201] {
                    for kind in [0, 1, 2, -1, 0x100] {
                        let arguments = [nation, x, y, kind];
                        oracle_input.extend(plans_case_input(
                            &plans,
                            &patterned_strategies(),
                            &arguments,
                        ));
                        let priority = at_plan(&plans, nation, x, y, kind);
                        extend_with_i16s(&mut ported_results, &[priority]);
                    }
                }
            }
        }
    }
    assert_matches_original("at_plan", &oracle_input, &ported_results);
}

/// For each European power, in ranked plans with empty places at the end, ranked plans
/// that fill the row, and a row of empty places: a plan the power has with a higher
/// priority, the same and a lower; a new plan that matters more than any, as much as one
/// in the middle, less than any, nothing, and less than nothing; and numbers of which only
/// the low bytes are kept.
#[test]
fn add_plan_matches_the_original() {
    const NEW_PLANS: [(i16, i16, i16, i16); 11] = [
        (3, 1, 1, 50),
        (3, 1, 1, 89),
        (3, 1, 1, 120),
        (7, 7, 4, 127),
        (7, 7, 4, 80),
        (7, 7, 4, 30),
        (7, 7, 4, 0),
        (7, 7, 4, -5),
        (2, 0, 2, 98),
        (0x103, 0x201, 0x101, 0x150),
        (6, 6, -1, 60),
    ];

    let mut cases = Vec::new();
    for nation in 0..EUROPEAN_NATION_COUNT {
        let rows = [
            ranked_plan_row(6),
            ranked_plan_row(0),
            [EMPTY_PLAN; PLANS_OF_A_NATION],
        ];
        for row in rows {
            for (x, y, kind, priority) in NEW_PLANS {
                cases.push((
                    plans_with_row(nation, &row),
                    patterned_strategies(),
                    vec![nation, x, y, kind, priority],
                ));
            }
        }
    }
    assert_plans_routine_matches("add_plan", &cases, |game, arguments| {
        add_plan(
            &mut game.plans,
            arguments[0],
            arguments[1],
            arguments[2],
            arguments[3],
            arguments[4],
        );
    });
}

/// Strategies in the order the game keeps them, the most important first, each for a
/// square and a kind of its own, with the last `empty_count` places empty.
fn ranked_strategy_row(empty_count: usize) -> StrategyRow {
    std::array::from_fn(|place| {
        if place >= STRATEGIES_OF_A_NATION - empty_count {
            EMPTY_PLAN
        } else {
            plan(
                (place % 4) as i8,
                (place / 4) as i8,
                (place % 3) as i8,
                100 - 5 * place as i8,
            )
        }
    })
}

/// For each European power, in ranked strategies with empty places at the end, ranked
/// strategies that fill the row, and a row of empty places: a strategy the power has with
/// a higher priority, the same and a lower; a new one that matters more than any, as much
/// as one in the middle, less than any, nothing, and less than nothing; and numbers of
/// which only the low bytes are kept.
#[test]
fn add_strategy_matches_the_original() {
    const NEW_STRATEGIES: [(i16, i16, i16, i16); 11] = [
        (3, 1, 1, 50),
        (3, 1, 1, 65),
        (3, 1, 1, 120),
        (7, 7, 4, 127),
        (7, 7, 4, 80),
        (7, 7, 4, 20),
        (7, 7, 4, 0),
        (7, 7, 4, -5),
        (2, 0, 2, 98),
        (0x103, 0x201, 0x101, 0x150),
        (6, 6, -1, 60),
    ];

    let mut cases = Vec::new();
    for nation in 0..EUROPEAN_NATION_COUNT {
        let rows = [
            ranked_strategy_row(3),
            ranked_strategy_row(0),
            [EMPTY_PLAN; STRATEGIES_OF_A_NATION],
        ];
        for row in rows {
            for (x, y, kind, priority) in NEW_STRATEGIES {
                cases.push((
                    patterned_plans(),
                    strategies_with_row(nation, &row),
                    vec![nation, x, y, kind, priority],
                ));
            }
        }
    }
    assert_plans_routine_matches("add_strategy", &cases, |game, arguments| {
        add_strategy(
            &mut game.strategies,
            arguments[0],
            arguments[1],
            arguments[2],
            arguments[3],
            arguments[4],
        );
    });
}

/// Each European power's plans made afresh from scattered strategies, from patterned ones
/// and from none.
#[test]
fn clear_plan_matches_the_original() {
    let mut cases = Vec::new();
    for nation in 0..EUROPEAN_NATION_COUNT {
        let strategy_tables = [
            strategies_with_row(nation, &scattered_strategy_row()),
            patterned_strategies(),
            strategies_with_row(nation, &[EMPTY_PLAN; STRATEGIES_OF_A_NATION]),
        ];
        for strategies in strategy_tables {
            cases.push((patterned_plans(), strategies, vec![nation]));
        }
    }
    assert_plans_routine_matches("clear_plan", &cases, |game, arguments| {
        clear_plan(&mut game.plans, &game.strategies, arguments[0]);
    });
}

/// Each European power's scattered strategies, on the map and west of it: every kind they have, the kind of the empty
/// ones, a kind they do not have and a number whose low byte is a kind's; around a square
/// in their midst and one far off; within no distance, short ones, a long one and a
/// negative one.
#[test]
fn kill_strategy_matches_the_original() {
    let mut cases = Vec::new();
    for nation in 0..EUROPEAN_NATION_COUNT {
        for kind in [0, 1, 2, -1, 7, 0x101] {
            for (x, y) in [(4, 5), (40, 50)] {
                for reach in [-1, 0, 1, 3, 100] {
                    for row in [scattered_strategy_row(), strategy_row_west_of_the_map()] {
                        cases.push((
                            patterned_plans(),
                            strategies_with_row(nation, &row),
                            vec![nation, kind, x, y, reach],
                        ));
                    }
                }
            }
        }
    }
    assert_plans_routine_matches("kill_strategy", &cases, |game, arguments| {
        kill_strategy(
            &mut game.strategies,
            arguments[0],
            arguments[1],
            arguments[2],
            arguments[3],
            arguments[4],
        );
    });
}

fn game_with_patterned_units() -> Game {
    let mut game = Game::blank();
    for (index, unit) in game.units.records[..ORDERED_UNIT_COUNT]
        .iter_mut()
        .enumerate()
    {
        for (offset, byte) in unit.0.iter_mut().enumerate() {
            *byte = pattern_byte(index * UNIT_RECORD_BYTES + offset, SENT_UNIT_PATTERN_SALT);
        }
    }
    game
}

fn first_units_of(game: &Game) -> Vec<u8> {
    let first_units = &game.units.records[..ORDERED_UNIT_COUNT];
    first_units.iter().flat_map(|unit| unit.0).collect()
}

/// Each of the first units, and "no unit".
#[test]
fn unspot_unit_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for unit_index in -1..ORDERED_UNIT_COUNT as i16 {
        extend_with_i16s(&mut oracle_input, &[unit_index]);
        let mut game = game_with_patterned_units();
        unspot_unit(&mut game, unit_index);
        ported_results.extend(first_units_of(&game));
    }
    assert_matches_original("unspot_unit", &oracle_input, &ported_results);
}

/// Each of the first units sent on missions to squares, with numbers that fit a byte and
/// numbers that do not.
///
/// Left out: "no unit", whose record the port refuses to write before the table.
#[test]
fn order_to_matches_the_original() {
    const ERRANDS: [(i16, i16, i16); 3] = [(5, 10, 20), (-1, 255, 0), (0x105, 0x1ff, 300)];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for unit_index in 0..ORDERED_UNIT_COUNT as i16 {
        for (mission, x, y) in ERRANDS {
            extend_with_i16s(&mut oracle_input, &[unit_index, mission, x, y]);
            let mut game = game_with_patterned_units();
            order_to(&mut game, unit_index, mission, x, y);
            ported_results.extend(first_units_of(&game));
        }
    }
    assert_matches_original("order_to", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "order_to")]
fn no_unit_is_not_sent_on_a_mission() {
    const NO_UNIT: i16 = -1;

    order_to(&mut Game::blank(), NO_UNIT, 0, 0, 0);
}

/// Every kind of unit, with a kind's job as a colonist at both ends of a signed byte and
/// around nothing, and with each of the two things noted and not noted beforehand.
#[test]
fn check_for_colonist_matches_the_original() {
    const UNIT_KIND_COUNT: u8 = 24;
    const JOBS: [i8; 5] = [-128, -1, 0, 5, 127];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for kind in 0..UNIT_KIND_COUNT {
        for job in JOBS {
            for was_colonist_found in [false, true] {
                for was_pioneer_found in [false, true] {
                    extend_with_i16s(
                        &mut oracle_input,
                        &[
                            i16::from(kind),
                            i16::from(job),
                            i16::from(was_colonist_found),
                            i16::from(was_pioneer_found),
                        ],
                    );
                    let mut game = Game::blank();
                    game.units.records[CHECKED_UNIT as usize].0[UNIT_KIND_OFFSET] = kind;
                    game.unit_type_jobs[kind as usize].0[0] = job as u8;
                    let mut is_colonist_found = was_colonist_found;
                    let mut is_pioneer_found = was_pioneer_found;
                    check_for_colonist(
                        &game,
                        CHECKED_UNIT,
                        &mut is_colonist_found,
                        &mut is_pioneer_found,
                    );
                    extend_with_i16s(
                        &mut ported_results,
                        &[i16::from(is_colonist_found), i16::from(is_pioneer_found)],
                    );
                }
            }
        }
    }
    assert_matches_original("check_for_colonist", &oracle_input, &ported_results);
}

/// Pictures and strengths that fit a byte and ones that do not.
#[test]
fn make_fake_type_matches_the_original() {
    const LOOKS: [(i16, i16); 4] = [(0, 0), (5, 3), (255, 255), (0x1ff, -1)];

    let mut patterned_game = Game::blank();
    for (index, unit_type) in patterned_game.unit_types.iter_mut().enumerate() {
        for (offset, byte) in unit_type.0.iter_mut().enumerate() {
            *byte = pattern_byte(
                index * UNIT_TYPE_RECORD_BYTES + offset,
                FAKE_TYPE_PATTERN_SALT,
            );
        }
    }
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (icon, strength) in LOOKS {
        extend_with_i16s(&mut oracle_input, &[icon, strength]);
        let mut game = patterned_game.clone();
        make_fake_type(&mut game, icon, strength);
        ported_results.extend(game.unit_types.iter().flat_map(|unit_type| unit_type.0));
    }
    assert_matches_original("make_fake_type", &oracle_input, &ported_results);
}

/// A unit's owner and flags, its column and its row.
type PlacedUnit = (u8, u8, u8);

/// Units of two nations, some with flags beside the owner, in a row, at one distance from
/// a square in different directions, and off the map.
const PLACED_UNIT_SETS: [[PlacedUnit; ORDERED_UNIT_COUNT]; 2] = [
    [
        (0, 2, 10),
        (0, 5, 10),
        (1, 9, 10),
        (0, 14, 10),
        (0x30, 20, 10),
        (1, 10, 11),
        (0, 30, 10),
        (0, 255, 255),
    ],
    [
        (1, 8, 10),
        (0, 10, 12),
        (0, 12, 10),
        (0, 10, 8),
        (1, 10, 10),
        (0xf0, 8, 8),
        (0, 12, 12),
        (5, 11, 10),
    ],
];

/// Each set of units, with none, some and all of them counted; nations that have units
/// and one that has none; leaving out nobody, the first unit and one that would be found;
/// from a square in their midst, a corner, far off and off the map.
#[test]
fn find_my_close_unit_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for units in PLACED_UNIT_SETS {
        for unit_count in [0, 5, 8] {
            for nation in [0u8, 1, 2, 5] {
                for unit_left_out in [-1, 0, 3, 6] {
                    for (x, y) in [(10, 10), (0, 0), (255, 255), (-5, 300)] {
                        extend_with_i16s(
                            &mut oracle_input,
                            &[unit_count, i16::from(nation), unit_left_out, x, y],
                        );
                        for (owner_and_flags, unit_x, unit_y) in units {
                            oracle_input.extend([owner_and_flags, unit_x, unit_y]);
                        }
                        let mut game = Game::blank();
                        for (record, unit) in game.units.records.iter_mut().zip(units) {
                            let (owner_and_flags, unit_x, unit_y) = unit;
                            record.0[UNIT_OWNER_AND_FLAGS_OFFSET] = owner_and_flags;
                            record.0[UNIT_X_OFFSET] = unit_x;
                            record.0[UNIT_Y_OFFSET] = unit_y;
                        }
                        set_header_i16(&mut game, HEADER_UNIT_COUNT_OFFSET, unit_count);
                        game.nearest_unit_distance = NOT_NOTED;
                        let found = find_my_close_unit(&mut game, nation, unit_left_out, x, y);
                        extend_with_i16s(&mut ported_results, &[found, game.nearest_unit_distance]);
                    }
                }
            }
        }
    }
    assert_matches_original("find_my_close_unit", &oracle_input, &ported_results);
}

/// No units, one, some and eight; with none of them able to move, all, the first only, the
/// last only and some; from each unit, "no unit" and numbers past the units.
#[test]
fn get_next_active_unit_matches_the_original() {
    const UNIT_COUNTS: [i16; 4] = [0, 1, 5, 8];
    const UNITS_NOT_ON_SENTRY: [i16; 7] = [0, 0xff, 0x01, 0x80, 0x10, 0x24, 0xfe];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for unit_count in UNIT_COUNTS {
        for units_not_on_sentry in UNITS_NOT_ON_SENTRY {
            let mut game = Game::blank();
            game.map_size = MapSize {
                width: ACTIVE_UNIT_MAP_SIDE,
                height: ACTIVE_UNIT_MAP_SIDE,
            };
            game.unit_types[0].0[UNIT_TYPE_MOVES_OFFSET] = 1;
            set_header_i16(&mut game, HEADER_UNIT_COUNT_OFFSET, unit_count);
            for (index, unit) in game.units.records[..ORDERED_UNIT_COUNT]
                .iter_mut()
                .enumerate()
            {
                unit.0[UNIT_X_OFFSET] = ACTIVE_UNIT_SQUARE;
                unit.0[UNIT_Y_OFFSET] = ACTIVE_UNIT_SQUARE;
                if units_not_on_sentry >> index & 1 == 0 {
                    unit.0[UNIT_ORDERS_OFFSET] = SENTRY;
                }
            }
            for unit_index in -2..=9 {
                extend_with_i16s(
                    &mut oracle_input,
                    &[unit_count, units_not_on_sentry, unit_index],
                );
                let next = get_next_active_unit(&game, unit_index);
                extend_with_i16s(&mut ported_results, &[next]);
            }
        }
    }
    assert_matches_original("get_next_active_unit", &oracle_input, &ported_results);
}

/// Each of the first colonies seen by each European power, where no building can be built
/// up and where they stand in lines of three.
#[test]
fn set_see_matches_the_original() {
    const NO_BUILDING: i8 = -1;

    let single_buildings = [NO_BUILDING; BUILDING_COUNT];
    let lines_of_three: [i8; BUILDING_COUNT] = std::array::from_fn(|building| {
        if building % 3 == 2 {
            NO_BUILDING
        } else {
            building as i8 + 1
        }
    });
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for greater_buildings in [single_buildings, lines_of_three] {
        let mut patterned_game = Game::blank();
        for (index, colony) in patterned_game.colonies[..SEEN_COLONY_COUNT]
            .iter_mut()
            .enumerate()
        {
            for (offset, byte) in colony.0.iter_mut().enumerate() {
                *byte = pattern_byte(
                    index * COLONY_RECORD_BYTES + offset,
                    SEEN_COLONY_PATTERN_SALT,
                );
            }
        }
        for (building, greater_building) in greater_buildings.into_iter().enumerate() {
            patterned_game.buildings[building].0[BUILDING_GREATER_OFFSET] = greater_building as u8;
        }
        for colony in 0..SEEN_COLONY_COUNT as i16 {
            for nation in 0..EUROPEAN_NATION_COUNT {
                oracle_input.extend(greater_buildings.map(|greater| greater as u8));
                extend_with_i16s(&mut oracle_input, &[colony, nation]);
                let mut game = patterned_game.clone();
                set_see(&mut game, colony, nation);
                let seen_colonies = &game.colonies[..SEEN_COLONY_COUNT];
                ported_results.extend(seen_colonies.iter().flat_map(|colony| colony.0));
            }
        }
    }
    assert_matches_original("set_see", &oracle_input, &ported_results);
}

/// Each European power asking about a holder that is a European power and one that is a
/// tribe, with tribes asked about, not, and a negative answer, with the first unit,
/// another and none; the tribe just angry
/// enough, just short of it and not at all; and the settlement the unit comes from
/// likewise.
#[test]
fn menace_matches_the_original() {
    const NO_UNIT: i16 = -1;
    const HOLDERS: [i16; 5] = [0, 3, 4, 5, 11];
    const HOMES: [i8; 2] = [0, 7];
    const TRIBE_ANGERS: [i16; 3] = [0x4a, 0x4b, -1];
    const SETTLEMENT_ANGERS: [i16; 3] = [0x7f, 0x80, -200];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for nation in 0..EUROPEAN_NATION_COUNT {
        for holder in HOLDERS {
            for are_tribes_asked_about in [0, 1, 2, -1] {
                for unit_index in [NO_UNIT, 0, 1] {
                    for home in HOMES {
                        for tribe_anger in TRIBE_ANGERS {
                            for settlement_anger in SETTLEMENT_ANGERS {
                                extend_with_i16s(
                                    &mut oracle_input,
                                    &[
                                        nation,
                                        holder,
                                        are_tribes_asked_about,
                                        unit_index,
                                        i16::from(home),
                                        tribe_anger,
                                        settlement_anger,
                                    ],
                                );
                                let mut game = Game::blank();
                                if unit_index >= 0 {
                                    game.units.records[unit_index as usize].0[UNIT_HOME_OFFSET] =
                                        home as u8;
                                }
                                if holder >= EUROPEAN_NATION_COUNT {
                                    let tribe = (holder - EUROPEAN_NATION_COUNT) as usize;
                                    let entry = nation as usize * 2;
                                    game.tribes[tribe].0[TRIBE_ANGER_OFFSET + entry..][..2]
                                        .copy_from_slice(&tribe_anger.to_le_bytes());
                                    game.settlements[home as usize].0
                                        [SETTLEMENT_ANGER_OFFSET + entry..][..2]
                                        .copy_from_slice(&settlement_anger.to_le_bytes());
                                }
                                let menacing = menace(
                                    &game,
                                    nation,
                                    holder,
                                    are_tribes_asked_about,
                                    unit_index,
                                );
                                extend_with_i16s(&mut ported_results, &[menacing]);
                            }
                        }
                    }
                }
            }
        }
    }
    assert_matches_original("menace", &oracle_input, &ported_results);
}

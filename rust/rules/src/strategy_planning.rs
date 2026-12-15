//! A computer power's thinking at the start of its turn: what it notes about its own units,
//! the plans it makes against others and for its own colonies, the cargo it means to fetch,
//! how it judges each body of land, and the plan each free unit is sent to carry out.

use crate::arithmetic::{
    max_int_1028_e350, min_int_1028_e376, min_long_1028_e39c, min_ptr_1028_e5cd, minimax,
};
use crate::colony::{Colony, AI_BESIEGED_FLAG, AI_BLOCKADED_FLAG, AI_LAND_UNIMPROVED_FLAG};
use crate::colony_facts::get_warehouse;
use crate::control_chain::Controls;
use crate::current::{set_colony, set_europe, set_tribe, set_village};
use crate::diplomacy::get_treaty;
use crate::directions::DIRECTION_COUNT;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map::{map_dist, on_map};
use crate::map_planes::{
    continent_at, is_colony, is_unit, land_region_at, site_get, terrain_is_ocean,
};
use crate::map_searches::top_unit_in_square;
use crate::nation::{NationControl, EUROPEAN_NATION_COUNT};
use crate::neighbour_threats::menaced;
use crate::pickup::{add_pickup, clear_pickup};
use crate::popup_text::PopupFonts;
use crate::regions::REGION_COUNT;
use crate::sketch::Sketch;
use crate::stack::{self, stack_check};
use crate::strategy::{add_plan, Plan, NO_KIND, PLANS_OF_A_NATION};
use crate::tribe::{pissed, TRIBE_COUNT};
use crate::unit::{Orders, Specialty, Unit, UnitKind};
use crate::unit_chain::{next_unit, top_unit};
use crate::unit_facts::{is_colonist, is_ship};
use crate::unit_type::{unit_type_byte, ATTACK_OFFSET, FLAGS_OFFSET, HOLDS_OFFSET};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "plan_strategy";

const DEFENDING_ITS_COLONY: i8 = 0x41;
const DEFENDED_ITS_COLONY_LAST_TURN: i8 = 0x47;
const CARRYING_OUT_A_PLAN: i8 = 0x31;
const LANDING_SETTLERS: i8 = 0x74;
const LANDING_AN_ARMY: i8 = 0x69;
const AWAITING_A_PLAN: i8 = 0x3f;

/// Orders from this number up are the computer's own.
const FIRST_ORDERS_OF_THE_COMPUTER: u8 = 0xa;
const THREATENED: Orders = Orders(0xa);

/// The kinds of plan, each a bit of the unit kinds' record of the plans they take on.
const PATROL: i16 = 0;
const SETTLERS_LANDING: i16 = 1;
const DEFENCE: i16 = 3;
const ATTACK: i16 = 4;
const ARMY_LANDING: i16 = 7;
const PLAN_KINDS_A_UNIT_KIND_CAN_NAME: i8 = 16;

/// The condition flags planning sets afresh each turn; the others are kept.
const CONDITION_FLAGS_KEPT: u8 = 0xd1;
const FORTIFIED_FLAG: u8 = 0x02;
const CAN_LAND_FLAG: u8 = 0x04;
const CARRIES_AN_ARMY_FLAGS: u8 = 0x0c;
const CARRIES_AN_ARMY_FLAG: u8 = 0x08;
const TRADER_FLAG: u8 = 0x20;

const UNIT_MARK: i8 = 1;
const COLONIST_MARKS: i8 = 5;
const COLONY_MARK: i8 = 2;

const AT_WAR_TERMS: i16 = 0x60;
const AT_WAR: i16 = 0x20;
const LASTING_PEACE_TERMS: i16 = 0x48;
const AT_PEACE: i16 = 0x40;
const TRIBE_WAR_TERM: i16 = 0x02;
const TRIBE_ANGER_FOR_WAR: i16 = 0x4b;

/// The first site bit of the European powers that have seen a square, one bit for each.
const SEEN_BY_FIRST_POWER: u8 = 0x10;
/// The body of water that is the open ocean.
const OPEN_OCEAN: u8 = 1;

const FEWEST_UNITS_TO_SPREAD_OVER: i16 = 3;
const MOST_UNITS_TO_SPREAD_OVER: i16 = 0x63;
const UNITS_FOR_EACH_SPREAD: i16 = 3;

const DIFFICULTY_TURNS_BEFORE_UNSEEN_TARGETS: i16 = 0xb4;
const DIFFICULTY_TURNS_BEFORE_UNSEEN_EXPEDITIONS: i16 = 0xc8;
const TURNS_FOR_EACH_DEFENDER_LESS: i16 = 0x32;
const DEFENDERS_WORTH_PLANNING_AGAINST: i16 = 6;
const POPULATION_TO_ATTACK: u8 = 8;
const TURNS_OF_EARLY_EXPEDITIONS: i16 = 0x96;
const SQUARES_FOR_EACH_COLONY: i16 = 0x10;
const SQUARES_OF_A_LARGE_REGION: i16 = 0x40;
const SQUARES_FOR_EACH_COLONY_OF_A_ROOMY_REGION: i16 = 0x14;

const BLOCKADE_DISTANCE: i16 = 2;
const LANDING_SEARCH_DISTANCE: i16 = 3;
const NO_LANDING_SCORE: i16 = -99;
const CLOSEST_BLOCKADE_PRIORITY: i16 = 2;

const BLOCKADED_PRIORITY: i16 = 8;
const BESIEGED_PRIORITY: i16 = 5;
const SEEN_SHIP_PRIORITY: i16 = 3;
const PRIORITY_AGAINST_A_POWER_AT_PEACE: i16 = 3;
const PRIORITY_AGAINST_A_POWER: i16 = 5;
const SETTLEMENT_WITH_MISSION_PRIORITY: i16 = 4;
const SETTLEMENT_PRIORITY: i16 = 2;
const SETTLEMENT_LANDING_PRIORITY: i16 = 2;
const PRIORITIES_ABOVE_SHORTFALL: i16 = 2;
const LOWEST_PRIORITY_TO_LEAVE_A_FORTIFICATION: i8 = 2;

const VALUE_OF_A_PIONEER: i32 = 0x320;
const VALUE_OF_TROOPS: i32 = 0x5dc;
const FOOD: usize = 0;
const LUMBER: usize = 5;
const HORSES: usize = 8;
const TRADE_GOODS: usize = 0xd;
const TOOLS: usize = 0xe;
const MUSKETS: usize = 0xf;
const HORSES_KEPT_BELOW_A_FULL_STORE: i16 = 0x19;
const AMOUNT_ROUNDED_UP_TO_A_LOAD: i16 = 0x19;
const AMOUNT_OF_A_LOAD: i16 = 100;
const TOOLS_AND_MUSKETS_KEPT: i16 = 0x64;
const AMOUNT_WORTH_FETCHING: i16 = 0x4b;
const VALUE_OF_A_TURN_WITHOUT_A_SHIP: i32 = 8;
const MOST_CARGO_VALUE: i32 = 0x7fff;

const NO_SCORE: i16 = 0x270f;
const RIVAL_UNITS_COUNTED_AT_MOST: i16 = 4;
const UNITS_ON_LAND_TO_MOVE_ALONE: u8 = 3;
const UNITS_ON_LAND_TO_MOVE_WITH_A_COLONY: u8 = 2;

const CROWDED_REGION: u8 = 0;
const OUTMATCHED_REGION: u8 = 3;
const CONTESTED_REGION: u8 = 4;
const ROOMY_REGION: u8 = 6;

/// The sizes of each tribe's settlements on each body of land.
type TribeSizes = [[i16; REGION_COUNT]; TRIBE_COUNT];

/// The parts of the screen that a missing unit's report is shown over.
struct Messages<'parts, H> {
    host: &'parts mut H,
    controls: &'parts mut Controls,
    report: &'parts mut ReportWindowParts,
    fonts: PopupFonts,
}

impl<H: Drawing + WindowSystem + SystemControls + TickClock + Resources> Messages<'_, H> {
    fn top_unit_in_square(&mut self, game: &mut Game, x: i16, y: i16) -> i16 {
        top_unit_in_square(
            game,
            self.host,
            self.controls,
            self.report,
            x,
            y,
            self.fonts,
        )
    }

    fn threat_beside(&mut self, game: &mut Game, x: i16, y: i16, nation: i16) -> i16 {
        const TRIBES_ASKED_ABOUT: i16 = 1;
        menaced(
            game,
            self.host,
            self.controls,
            self.report,
            x,
            y,
            nation,
            TRIBES_ASKED_ABOUT,
            self.fonts,
        )
    }
}

/// The original's `plan_strategy`: a computer European power's thinking before any of its
/// units moves. It notes what each of its units carries, plans against the ships and
/// colonies of others and for its own colonies, offers the cargo of its colonies for
/// fetching, judges each body of land, and sends each free unit to the plan that suits it.
pub fn plan_strategy(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    nation: i16,
    fonts: PopupFonts,
) {
    assert!(
        (0..i16::from(EUROPEAN_NATION_COUNT)).contains(&nation),
        "{ROUTINE} plans for nation {nation}, which is no European power"
    );
    let mut messages = Messages {
        host,
        controls,
        report,
        fonts,
    };
    set_europe(game, nation);
    game.sketch = Sketch::BLANK;
    game.region_unit_tallies = [0; REGION_COUNT];
    game.rival_presence = [0; REGION_COUNT];
    let units_of_the_power = i16::from(game.standings.unit_counts[nation as usize]);
    let spread = minimax(
        units_of_the_power >> UNITS_FOR_EACH_SPREAD,
        FEWEST_UNITS_TO_SPREAD_OVER,
        MOST_UNITS_TO_SPREAD_OVER,
    );
    let mut plan_weights = [spread; PLANS_OF_A_NATION];

    survey_units(game, &mut messages, nation);
    clear_pickup(&mut game.pickups);
    game.regions_marked_for_attack = 0;
    game.regions_marked_for_settling = 0;
    for colony_index in 0..game.header.colony_count() {
        set_colony(game, colony_index);
        if i16::from(current_colony(game).nation()) == nation {
            plan_for_own_colony(game, &mut messages, nation, colony_index);
        } else {
            plan_against_rival_colony(game, &mut messages, nation, colony_index);
        }
    }
    let tribe_sizes = survey_settlements(game, nation);
    for region in 0..REGION_COUNT as i16 {
        judge_region(game, nation, region, &tribe_sizes);
        note_rival_presence(game, nation, region);
    }
    send_units_to_plans(game, nation, spread, &mut plan_weights);
}

fn current_colony(game: &Game) -> &Colony {
    &game.colonies[game.current.colony_record]
}

fn unit_at(game: &Game, unit_index: i16) -> &Unit {
    &game.units.records[unit_index as usize]
}

fn unit_mut(game: &mut Game, unit_index: i16) -> &mut Unit {
    &mut game.units.records[unit_index as usize]
}

fn position_of_unit(game: &Game, unit_index: i16) -> (i16, i16) {
    let unit = unit_at(game, unit_index);
    (i16::from(unit.x()), i16::from(unit.y()))
}

fn position_of_colony(colony: &Colony) -> (i16, i16) {
    (i16::from(colony.x()), i16::from(colony.y()))
}

fn treaty(game: &Game, nation: i16, other_nation: i16) -> i16 {
    get_treaty(&game.nations, &game.tribes, nation, other_nation)
}

fn is_at_war(game: &Game, nation: i16, other_nation: i16) -> bool {
    treaty(game, nation, other_nation) & AT_WAR_TERMS == AT_WAR
}

fn is_at_lasting_peace(game: &Game, nation: i16, other_nation: i16) -> bool {
    treaty(game, nation, other_nation) & LASTING_PEACE_TERMS == AT_PEACE
}

fn is_human_power(game: &Game, nation: i16) -> bool {
    nation < i16::from(EUROPEAN_NATION_COUNT)
        && game.nation_texts[nation as usize].control() == NationControl::HUMAN
}

fn is_fortified(orders: Orders) -> bool {
    orders == Orders::FORTIFY || orders == Orders::FORTIFIED
}

fn is_open_ocean(game: &Game, x: i16, y: i16) -> bool {
    terrain_is_ocean(game, x, y) && continent_at(game, x, y) == OPEN_OCEAN
}

fn neighbour(game: &Game, x: i16, y: i16, direction: usize) -> (i16, i16) {
    let steps = &game.steps;
    (
        i16::from(steps.column_steps[direction]).wrapping_add(x),
        i16::from(steps.row_steps[direction]).wrapping_add(y),
    )
}

fn holds_free(game: &Game, unit_index: i16) -> i16 {
    let unit = unit_at(game, unit_index);
    let holds = unit_type_byte(&game.unit_types, unit.kind(), HOLDS_OFFSET, ROUTINE);
    i16::from(holds) - i16::from(unit.cargo_count())
}

/// One byte of a power's row of a table kept for each power and body of land, read by its
/// place in the whole table as the original does.
fn region_byte(table: &[[u8; REGION_COUNT]], nation: i16, region: i16) -> u8 {
    let position = i32::from(nation) * REGION_COUNT as i32 + i32::from(region);
    let bytes = table.as_flattened();
    assert!(
        (0..bytes.len() as i32).contains(&position),
        "{ROUTINE} reads byte {position} of a table of bodies of land that holds {}",
        bytes.len()
    );
    bytes[position as usize]
}

fn colonies_in(game: &Game, nation: i16, region: i16) -> i16 {
    i16::from(region_byte(&game.regions.colony_counts, nation, region))
}

fn units_in(game: &Game, nation: i16, region: i16) -> i16 {
    i16::from(region_byte(&game.regions.unit_counts, nation, region))
}

fn all_colonies_in(game: &Game, region: i16) -> i16 {
    (0..i16::from(EUROPEAN_NATION_COUNT))
        .map(|nation| colonies_in(game, nation, region))
        .sum()
}

fn region_size(game: &Game, region: i16) -> i16 {
    assert!(
        (0..REGION_COUNT as i16).contains(&region),
        "{ROUTINE} reads the size of body of land {region}"
    );
    game.regions.sizes[region as usize]
}

fn region_bit(region: i16) -> i16 {
    assert!(
        (0..REGION_COUNT as i16).contains(&region),
        "{ROUTINE} marks body of land {region}"
    );
    (1_u16 << region) as i16
}

fn is_region_marked(game: &Game, region: i16) -> bool {
    let marked = game.regions_marked_for_attack | game.regions_marked_for_settling;
    marked & region_bit(region) != 0
}

fn add_power_plan(game: &mut Game, nation: i16, (x, y): (i16, i16), kind: i16, priority: i16) {
    add_plan(&mut game.plans, nation, x, y, kind, priority);
}

/// The fewest defenders a colony needs to be worth planning against, fewer as time passes.
fn defenders_worth_planning_against(game: &Game) -> i16 {
    DEFENDERS_WORTH_PLANNING_AGAINST - game.header.turn_counter() / TURNS_FOR_EACH_DEFENDER_LESS
}

fn colony_defenders(
    game: &mut Game,
    messages: &mut Messages<
        '_,
        impl Drawing + WindowSystem + SystemControls + TickClock + Resources,
    >,
    colony: &Colony,
) -> i16 {
    let (x, y) = position_of_colony(colony);
    let top = messages.top_unit_in_square(game, x, y);
    stack_check(game, top, stack::UNITS).wrapping_add(i16::from(colony.population()))
}

fn survey_units(
    game: &mut Game,
    messages: &mut Messages<
        '_,
        impl Drawing + WindowSystem + SystemControls + TickClock + Resources,
    >,
    nation: i16,
) {
    let mut is_trader_chosen = false;
    for unit_index in 0..game.header.unit_count() {
        let unit = unit_at(game, unit_index);
        if i16::from(unit.owner_nation()) == nation {
            ready_own_unit(game, messages, nation, unit_index, &mut is_trader_chosen);
        } else if is_ship(unit.kind()) {
            plan_against_seen_ship(game, nation, unit_index);
        }
    }
}

fn ready_own_unit(
    game: &mut Game,
    messages: &mut Messages<
        '_,
        impl Drawing + WindowSystem + SystemControls + TickClock + Resources,
    >,
    nation: i16,
    unit_index: i16,
    is_trader_chosen: &mut bool,
) {
    let (x, y) = position_of_unit(game, unit_index);
    let unit = unit_mut(game, unit_index);
    if unit.mission() == DEFENDING_ITS_COLONY {
        unit.set_mission(DEFENDED_ITS_COLONY_LAST_TURN);
    }
    let mut flags = unit.condition_flags() & CONDITION_FLAGS_KEPT;
    if is_fortified(unit.orders()) {
        flags |= FORTIFIED_FLAG;
    }
    unit.set_condition_flags(flags);
    mark_what_the_stack_carries(game, unit_index);
    if !*is_trader_chosen {
        *is_trader_chosen = choose_as_trader(game, nation, unit_index);
    }

    if !on_map(game.map_size, x, y) {
        unit_mut(game, unit_index).set_orders(Orders::SENTRY);
        return;
    }
    let marks = if is_colonist(game, unit_index) {
        COLONIST_MARKS
    } else {
        UNIT_MARK
    };
    game.sketch.mark_square(x, y, marks, ROUTINE);
    let unit = unit_mut(game, unit_index);
    if are_orders_given_up_each_turn(unit) {
        unit.set_orders(Orders::NONE);
    }
    if messages.threat_beside(game, x, y, nation) >= 0 {
        unit_mut(game, unit_index).set_orders(THREATENED);
    }
    if terrain_is_ocean(game, x, y) && !is_ship(unit_at(game, unit_index).kind()) {
        unit_mut(game, unit_index).set_orders(Orders::SENTRY);
    }
}

fn are_orders_given_up_each_turn(unit: &Unit) -> bool {
    let orders = unit.orders();
    orders == Orders::GO_TO
        || orders == Orders::TRADE_ROUTE
        || orders == Orders::SENTRY
        || (orders.0 >= FIRST_ORDERS_OF_THE_COMPUTER && unit.mission() != CARRYING_OUT_A_PLAN)
}

/// Notes on a unit whether its square holds an army or settlers it could carry or lead. A
/// ship is noted only when full and no ship with room listed before it shares its square.
fn mark_what_the_stack_carries(game: &mut Game, unit_index: i16) {
    let carries_an_army = stack_check(game, unit_index, stack::ARMED_UNITS) > 1
        || stack_check(game, unit_index, stack::ARMED_UNITS_AND_VETERANS) != 0;
    let carries_settlers = stack_check(game, unit_index, stack::PIONEERS) != 0;
    if !carries_an_army && !carries_settlers {
        return;
    }
    if is_ship(unit_at(game, unit_index).kind()) && !is_first_full_ship(game, unit_index) {
        return;
    }
    let unit = unit_mut(game, unit_index);
    let mut flags = unit.condition_flags();
    if carries_an_army {
        flags |= CARRIES_AN_ARMY_FLAGS;
    }
    if carries_settlers {
        flags |= CAN_LAND_FLAG;
    }
    unit.set_condition_flags(flags);
}

fn is_first_full_ship(game: &Game, unit_index: i16) -> bool {
    if holds_free(game, unit_index) != 0 {
        return false;
    }
    let mut other = top_unit(&game.units, unit_index);
    while other >= 0 {
        let is_earlier_ship_with_room = is_ship(unit_at(game, other).kind())
            && holds_free(game, other) != 0
            && other < unit_index;
        if is_earlier_ship_with_room {
            return false;
        }
        other = next_unit(&game.units, other);
    }
    true
}

/// Chooses an empty ship to carry the power's trade: a caravel while the power has few
/// merchant ships and more than one caravel, otherwise a merchantman.
fn choose_as_trader(game: &mut Game, nation: i16, unit_index: i16) -> bool {
    let unit = unit_at(game, unit_index);
    let kind = unit.kind();
    if !is_ship(kind) || unit.condition_flags() & CARRIES_AN_ARMY_FLAGS != 0 {
        return false;
    }
    let tallies = &game.standings.unit_tallies[nation as usize];
    let tally = |kind: UnitKind| i16::from(tallies[usize::from(kind.0)]);
    let merchantmen = tally(UnitKind::MERCHANTMAN);
    let has_few_merchant_ships = merchantmen + tally(UnitKind::GALLEON) < 2 || merchantmen == 0;
    let is_chosen = if has_few_merchant_ships {
        kind == UnitKind::CARAVEL && tally(UnitKind::CARAVEL) > 1
    } else {
        kind == UnitKind::MERCHANTMAN
    };
    if is_chosen {
        let unit = unit_mut(game, unit_index);
        unit.set_condition_flags(unit.condition_flags() | TRADER_FLAG);
    }
    is_chosen
}

/// Plans to patrol where a ship of another nation was seen, if the power is at war with its
/// owner or it is a privateer. A frigate counts only once independence is declared.
fn plan_against_seen_ship(game: &mut Game, nation: i16, unit_index: i16) {
    let unit = *unit_at(game, unit_index);
    let kind = unit.kind();
    if kind == UnitKind::FRIGATE && !game.header.is_independence_declared() {
        return;
    }
    let seen_by_the_power = SEEN_BY_FIRST_POWER << nation;
    if unit.owner_and_flags() & seen_by_the_power == 0 {
        return;
    }
    let owner = i16::from(unit.owner_nation());
    if is_at_war(game, nation, owner) || kind == UnitKind::PRIVATEER {
        let square = position_of_unit(game, unit_index);
        add_power_plan(game, nation, square, PATROL, SEEN_SHIP_PRIORITY);
    }
}

fn plan_against_rival_colony(
    game: &mut Game,
    messages: &mut Messages<
        '_,
        impl Drawing + WindowSystem + SystemControls + TickClock + Resources,
    >,
    nation: i16,
    colony_index: i16,
) {
    let colony = *current_colony(game);
    let square = position_of_colony(&colony);
    let (x, y) = square;
    let owner = i16::from(colony.nation());
    let region = land_region_at(game, x, y);
    let turn = game.header.turn_counter();
    let difficulty_turns = i16::from(game.header.difficulty()).wrapping_mul(turn);
    let has_seen_the_colony = site_get(game, x, y) & (SEEN_BY_FIRST_POWER << nation) != 0;
    let is_a_target = difficulty_turns > DIFFICULTY_TURNS_BEFORE_UNSEEN_TARGETS
        || has_seen_the_colony
        || !is_human_power(game, owner);
    if is_a_target {
        let is_at_peace_with_owner = is_at_lasting_peace(game, nation, owner);
        let has_presence = colonies_in(game, nation, region) + units_in(game, nation, region) != 0;
        if has_presence && turn.wrapping_add(colony_index) & 3 != 0 {
            let defenders = colony_defenders(game, messages, &colony);
            if defenders_worth_planning_against(game) < defenders {
                let priority = if is_at_peace_with_owner {
                    PRIORITY_AGAINST_A_POWER_AT_PEACE
                } else {
                    PRIORITY_AGAINST_A_POWER
                };
                add_power_plan(game, nation, square, ATTACK, priority);
            }
        }
        if is_at_peace_with_owner {
            return;
        }
        let top = messages.top_unit_in_square(game, x, y);
        let is_worth_blockading = colony.is_port()
            && (turn.wrapping_add(top) % 4 != 0 || stack_check(game, top, stack::CARGO_SLOTS) != 0);
        if is_worth_blockading {
            plan_blockade(game, nation, &colony);
        }
    }
    if difficulty_turns > DIFFICULTY_TURNS_BEFORE_UNSEEN_EXPEDITIONS || has_seen_the_colony {
        plan_expedition(game, messages, nation, &colony, region);
    }
}

/// Plans to patrol the open ocean two squares from a port, where the most squares of open
/// ocean next to the colony can be reached.
fn plan_blockade(game: &mut Game, nation: i16, colony: &Colony) {
    let (colony_x, colony_y) = position_of_colony(colony);
    let mut best_count = 0;
    let mut best_square = None;
    for row_step in -BLOCKADE_DISTANCE..=BLOCKADE_DISTANCE {
        for column_step in -BLOCKADE_DISTANCE..=BLOCKADE_DISTANCE {
            if column_step.abs() != BLOCKADE_DISTANCE && row_step.abs() != BLOCKADE_DISTANCE {
                continue;
            }
            let (x, y) = (colony_x + column_step, colony_y + row_step);
            if !on_map(game.map_size, x, y) || !is_open_ocean(game, x, y) {
                continue;
            }
            let count = (0..DIRECTION_COUNT)
                .map(|direction| neighbour(game, x, y, direction))
                .filter(|&(next_x, next_y)| {
                    on_map(game.map_size, next_x, next_y)
                        && is_open_ocean(game, next_x, next_y)
                        && (next_x - colony_x).abs() <= 1
                        && (next_y - colony_y).abs() <= 1
                })
                .count();
            if count > best_count {
                best_count = count;
                best_square = Some((x, y));
            }
        }
    }
    let Some(square) = best_square else {
        return;
    };
    let shortfall = (i16::from(colony.population()) + 4) >> 3;
    let priority = *min_ptr_1028_e5cd(&CLOSEST_BLOCKADE_PRIORITY, &shortfall);
    add_power_plan(
        game,
        nation,
        square,
        PATROL,
        priority + PRIORITIES_ABOVE_SHORTFALL,
    );
}

/// Plans to land an army beside a body of land where a rival has more colonies and a large
/// population, or settlers beside one where the power has no colony and the rival a small
/// population, when the rival's colony has defenders worth planning against.
fn plan_expedition(
    game: &mut Game,
    messages: &mut Messages<
        '_,
        impl Drawing + WindowSystem + SystemControls + TickClock + Resources,
    >,
    nation: i16,
    colony: &Colony,
    region: i16,
) {
    let owner = i16::from(colony.nation());
    let own_colonies = colonies_in(game, nation, region);
    let rival_population = region_byte(&game.regions.populations, owner, region);
    let is_attack =
        own_colonies < colonies_in(game, owner, region) && rival_population >= POPULATION_TO_ATTACK;
    let is_settling = own_colonies == 0 && rival_population < POPULATION_TO_ATTACK;
    if !is_attack && !is_settling {
        return;
    }
    let (colony_x, colony_y) = position_of_colony(colony);
    let Some(landing) = best_landing_near_colony(game, colony_x, colony_y, region) else {
        return;
    };
    if is_unit(game, landing.0, landing.1) >= 0 {
        return;
    }
    if is_attack {
        game.regions_marked_for_attack |= region_bit(region);
    } else {
        game.regions_marked_for_settling |= region_bit(region);
    }
    let priority = expedition_priority(game, nation, owner, region, is_attack);
    let defenders = colony_defenders(game, messages, colony);
    if defenders_worth_planning_against(game) >= defenders {
        return;
    }
    let kind = if is_attack {
        ARMY_LANDING
    } else {
        SETTLERS_LANDING
    };
    add_power_plan(game, nation, landing, kind, priority);
}

/// The square of open ocean within three squares of a colony with the most land of the
/// colony's body next to it, the farthest counting for more; the last of equals wins.
fn best_landing_near_colony(
    game: &Game,
    colony_x: i16,
    colony_y: i16,
    region: i16,
) -> Option<(i16, i16)> {
    let mut best_score = NO_LANDING_SCORE;
    let mut best_square = (colony_x, colony_y);
    for column_step in -LANDING_SEARCH_DISTANCE..=LANDING_SEARCH_DISTANCE {
        for row_step in -LANDING_SEARCH_DISTANCE..=LANDING_SEARCH_DISTANCE {
            let (x, y) = (colony_x + column_step, colony_y + row_step);
            if !is_open_ocean(game, x, y) {
                continue;
            }
            let shore = shore_of_region(game, x, y, region);
            if shore == 0 {
                continue;
            }
            let score = (column_step.abs() + row_step.abs() + shore) * 2;
            if score >= best_score {
                best_score = score;
                best_square = (x, y);
            }
        }
    }
    (best_score > 0).then_some(best_square)
}

/// How many squares next to a square are land of the given body.
fn shore_of_region(game: &Game, x: i16, y: i16, region: i16) -> i16 {
    (0..DIRECTION_COUNT)
        .map(|direction| neighbour(game, x, y, direction))
        .filter(|&(next_x, next_y)| {
            !terrain_is_ocean(game, next_x, next_y)
                && land_region_at(game, next_x, next_y) == region
        })
        .count() as i16
}

fn expedition_priority(game: &Game, nation: i16, owner: i16, region: i16, is_attack: bool) -> i16 {
    let mut priority = 2 + i16::from(is_attack);
    let all_colonies = all_colonies_in(game, region);
    if is_human_power(game, owner) {
        priority += 1;
        if all_colonies == colonies_in(game, owner, region) {
            let size = region_size(game, region);
            if size >= SQUARES_FOR_EACH_COLONY {
                priority += 1;
            }
            if size >= SQUARES_OF_A_LARGE_REGION {
                priority += 1;
            }
        }
    }
    if all_colonies << 4 > region_size(game, region) {
        priority -= 1;
    }
    if is_at_war(game, nation, owner) {
        priority += 1;
    }
    if game.header.turn_counter() < TURNS_OF_EARLY_EXPEDITIONS {
        priority *= 2;
    }
    priority
}

fn plan_for_own_colony(
    game: &mut Game,
    messages: &mut Messages<
        '_,
        impl Drawing + WindowSystem + SystemControls + TickClock + Resources,
    >,
    nation: i16,
    colony_index: i16,
) {
    let colony = *current_colony(game);
    let square = position_of_colony(&colony);
    game.sketch
        .mark_square(square.0, square.1, COLONY_MARK, ROUTINE);
    if !colony.is_port() {
        return;
    }
    let ai_flags = colony.ai_flags();
    if ai_flags & (AI_BESIEGED_FLAG | AI_BLOCKADED_FLAG) != 0 {
        let priority = if ai_flags & AI_BLOCKADED_FLAG != 0 {
            BLOCKADED_PRIORITY
        } else {
            BESIEGED_PRIORITY
        };
        add_power_plan(game, nation, square, PATROL, priority);
    }
    let top = messages.top_unit_in_square(game, square.0, square.1);
    offer_cargo(game, nation, colony_index, top);
    if current_colony(game).defenders_wanted() > 0 {
        call_in_defenders(game, nation, top);
    }
}

/// What a colony's square and stores hold worth a ship's trip.
struct Cargo {
    value: i32,
    loads: i16,
    has_troops: bool,
    is_worth_fetching: bool,
}

/// Offers the colony's pioneers, spare troops and goods to be fetched, valued at the power's
/// prices.
fn offer_cargo(game: &mut Game, nation: i16, colony_index: i16, top: i16) {
    let mut cargo = Cargo {
        value: 0,
        loads: 0,
        has_troops: false,
        is_worth_fetching: false,
    };
    add_units_to_cargo(game, nation, top, &mut cargo);
    add_goods_to_cargo(game, nation, &mut cargo);
    if !cargo.is_worth_fetching {
        return;
    }
    let tally = &mut game.colonies_with_cargo[nation as usize];
    *tally = tally.wrapping_add(1);
    let waiting =
        i32::from(current_colony(game).turns_since_ship()) * VALUE_OF_A_TURN_WITHOUT_A_SHIP;
    let value = min_long_1028_e39c(MOST_CARGO_VALUE, cargo.value + waiting);
    add_pickup(
        &mut game.pickups,
        colony_index,
        value as i16,
        cargo.loads,
        i16::from(cargo.has_troops),
    );
}

fn add_units_to_cargo(game: &Game, nation: i16, top: i16, cargo: &mut Cargo) {
    let colony = current_colony(game);
    let (x, y) = position_of_colony(colony);
    let region = land_region_at(game, x, y);
    let is_land_unimproved = colony.ai_flags() & AI_LAND_UNIMPROVED_FLAG != 0;
    let mut unit_index = top;
    while unit_index >= 0 {
        let unit = unit_at(game, unit_index);
        if unit.kind() == UnitKind::PIONEERS && !is_land_unimproved {
            cargo.loads += 1;
            cargo.is_worth_fetching = true;
            cargo.value += VALUE_OF_A_PIONEER;
        }
        let is_spare_troop = region_byte(&game.region_states, nation, region) == CROWDED_REGION
            && !is_ship(unit.kind())
            && unit_type_byte(&game.unit_types, unit.kind(), ATTACK_OFFSET, ROUTINE) > 1
            && unit.mission() != DEFENDED_ITS_COLONY_LAST_TURN
            && unit.mission() != DEFENDING_ITS_COLONY;
        if is_spare_troop {
            cargo.has_troops = true;
            cargo.is_worth_fetching = true;
            cargo.value += VALUE_OF_TROOPS;
            cargo.loads += 1;
        }
        unit_index = next_unit(&game.units, unit_index);
    }
}

fn add_goods_to_cargo(game: &Game, nation: i16, cargo: &mut Cargo) {
    let colony = current_colony(game);
    let capacity = get_warehouse(game);
    let prices = &game.goods_values[nation as usize];
    for (goods, &price) in prices.iter().enumerate() {
        let mut amount = colony.stock(goods);
        if amount >= capacity {
            amount = amount.wrapping_mul(2);
        } else if goods == HORSES {
            amount = HORSES_KEPT_BELOW_A_FULL_STORE.wrapping_sub(capacity.wrapping_sub(amount));
            amount = max_int_1028_e350(0, amount);
        }
        let loads = min_int_1028_e376(amount, capacity).wrapping_add(AMOUNT_ROUNDED_UP_TO_A_LOAD)
            / AMOUNT_OF_A_LOAD;
        if matches!(goods, FOOD | LUMBER | TRADE_GOODS) {
            continue;
        }
        if matches!(goods, TOOLS | MUSKETS) {
            let has_changed = colony.changed_goods() as u16 & (1 << goods) != 0;
            if !has_changed {
                continue;
            }
            amount = amount.wrapping_sub(TOOLS_AND_MUSKETS_KEPT);
        }
        if amount >= AMOUNT_WORTH_FETCHING {
            cargo.is_worth_fetching = true;
        }
        if amount >= 0 {
            cargo.value += i32::from(amount) * i32::from(price);
            cargo.loads = cargo.loads.wrapping_add(loads);
        }
    }
}

/// Plans for more defenders where the colony wants more than it has, and counts the units
/// already there as its defenders: artillery first, then soldiers and dragoons, the
/// untrained before the veterans.
fn call_in_defenders(game: &mut Game, nation: i16, top: i16) {
    let units_that_attack = stack_check(game, top, stack::LAND_UNITS_THAT_ATTACK);
    let colony = *current_colony(game);
    let wanted = i16::from(colony.defenders_wanted());
    if wanted > units_that_attack {
        let priority = wanted - units_that_attack + PRIORITIES_ABOVE_SHORTFALL;
        add_power_plan(game, nation, position_of_colony(&colony), DEFENCE, priority);
    }
    let is_veteran = |unit: &Unit| unit.specialty() == Specialty::SOLDIER;
    let defenders_in_order: [&dyn Fn(&Unit) -> bool; 5] = [
        &|unit| unit.kind() == UnitKind::ARTILLERY,
        &|unit| unit.kind() == UnitKind::SOLDIERS && !is_veteran(unit),
        &|unit| unit.kind() == UnitKind::SOLDIERS && is_veteran(unit),
        &|unit| unit.kind() == UnitKind::DRAGOONS && !is_veteran(unit),
        &|unit| unit.kind() == UnitKind::DRAGOONS && is_veteran(unit),
    ];
    for is_defender in defenders_in_order {
        let mut unit_index = top;
        while unit_index >= 0 && current_colony(game).defenders_wanted() > 0 {
            if is_defender(unit_at(game, unit_index)) {
                take_as_defender(game, unit_index);
            }
            unit_index = next_unit(&game.units, unit_index);
        }
    }
}

fn take_as_defender(game: &mut Game, unit_index: i16) {
    let colony = &mut game.colonies[game.current.colony_record];
    colony.set_defenders_wanted(colony.defenders_wanted().wrapping_sub(1));
    let against_threats = colony.defenders_wanted_against_threats();
    if against_threats != 0 {
        colony.set_defenders_wanted_against_threats(against_threats - 1);
    }
    unit_mut(game, unit_index).set_mission(DEFENDING_ITS_COLONY);
}

/// Adds up each tribe's settlements on each body of land, plans against the settlements of
/// tribes the power is at war with where it has a presence, and plans to land settlers
/// beside a settlement on a body of land nobody planned for and the power has no colony on.
fn survey_settlements(game: &mut Game, nation: i16) -> TribeSizes {
    let mut tribe_sizes = [[0; REGION_COUNT]; TRIBE_COUNT];
    for settlement_index in 0..game.header.settlement_count() {
        set_village(game, settlement_index);
        let settlement = game.settlements[game.current.settlement_record];
        let square = (i16::from(settlement.x()), i16::from(settlement.y()));
        let region = land_region_at(game, square.0, square.1);
        let tribe = game.current.tribe_requested;
        let anger = pissed(&game.tribes, tribe, nation);
        let size = tribe_size_mut(&mut tribe_sizes, tribe, region);
        *size = size.wrapping_add(i16::from(settlement.size()));

        let has_presence = colonies_in(game, nation, region) + units_in(game, nation, region) != 0;
        let is_at_war_with_tribe = anger >= TRIBE_ANGER_FOR_WAR
            || treaty(game, nation, game.current.tribe_nation) & TRIBE_WAR_TERM != 0;
        if has_presence && is_at_war_with_tribe {
            let priority = if settlement.mission() >= 0 {
                SETTLEMENT_WITH_MISSION_PRIORITY
            } else {
                SETTLEMENT_PRIORITY
            };
            add_power_plan(game, nation, square, ATTACK, priority);
        }
        if is_region_marked(game, region) || colonies_in(game, nation, region) != 0 {
            continue;
        }
        if let Some(landing) = best_landing_beside_settlement(game, square, region) {
            add_power_plan(
                game,
                nation,
                landing,
                SETTLERS_LANDING,
                SETTLEMENT_LANDING_PRIORITY,
            );
            game.regions_marked_for_settling |= region_bit(region);
        }
    }
    tribe_sizes
}

/// One tribe's sizes on one body of land, found by place in the whole table as the
/// original's pointer arithmetic does.
fn tribe_size_mut(tribe_sizes: &mut TribeSizes, tribe: i16, region: i16) -> &mut i16 {
    let position = i32::from(tribe) * REGION_COUNT as i32 + i32::from(region);
    let sizes = tribe_sizes.as_flattened_mut();
    let count = sizes.len();
    usize::try_from(position)
        .ok()
        .and_then(|position| sizes.get_mut(position))
        .unwrap_or_else(|| panic!("{ROUTINE} adds to place {position} of {count} tribe sizes"))
}

/// The square of open ocean next to a settlement with the most land of its body beside it,
/// the first of equals winning. A square in the map's first column is never chosen.
fn best_landing_beside_settlement(
    game: &Game,
    (settlement_x, settlement_y): (i16, i16),
    region: i16,
) -> Option<(i16, i16)> {
    let mut best_shore = -1;
    let mut best_square = None;
    for direction in 0..DIRECTION_COUNT {
        let (x, y) = neighbour(game, settlement_x, settlement_y, direction);
        if !is_open_ocean(game, x, y) {
            continue;
        }
        let shore = shore_of_region(game, x, y, region);
        if shore > best_shore {
            best_shore = shore;
            best_square = Some((x, y));
        }
    }
    best_square.filter(|&(x, _)| x > 0)
}

/// Judges how the power stands on a body of land against every rival there it is not at
/// lasting peace with and every tribe there at war with it.
fn judge_region(game: &mut Game, nation: i16, region: i16, tribe_sizes: &TribeSizes) {
    let own_colonies = colonies_in(game, nation, region);
    let own_strength = region_byte(&game.regions.defences, nation, region);
    let mut weaker_rivals = 0;
    let mut stronger_rivals = 0;
    let mut tally_rival = |rival_strength: u8| {
        if own_strength > rival_strength || own_colonies == 0 {
            weaker_rivals += 1;
        } else {
            stronger_rivals += 1;
        }
    };
    for rival in 0..i16::from(EUROPEAN_NATION_COUNT) {
        if rival == nation {
            continue;
        }
        let is_present =
            colonies_in(game, rival, region) != 0 || units_in(game, rival, region) != 0;
        let is_hostile =
            is_at_war(game, nation, rival) || !is_at_lasting_peace(game, nation, rival);
        if is_present && is_hostile {
            tally_rival(region_byte(&game.regions.defences, rival, region));
        }
    }
    for tribe in 0..TRIBE_COUNT as i16 {
        set_tribe(game, tribe);
        let tribe_strength = game.tribe_region_strengths[tribe as usize][region as usize];
        let is_present = tribe_strength != 0 || tribe_sizes[tribe as usize][region as usize] != 0;
        let tribe_nation = tribe + i16::from(EUROPEAN_NATION_COUNT);
        let is_at_war_with_tribe = pissed(&game.tribes, tribe, nation) >= TRIBE_ANGER_FOR_WAR
            || treaty(game, nation, tribe_nation) & TRIBE_WAR_TERM != 0;
        if is_present && is_at_war_with_tribe {
            tally_rival(tribe_strength);
        }
    }

    let room_needed = own_colonies.wrapping_add(all_colonies_in(game, region))
        * SQUARES_FOR_EACH_COLONY_OF_A_ROOMY_REGION;
    let mut state = if region_size(game, region) < room_needed {
        CROWDED_REGION
    } else {
        ROOMY_REGION
    };
    if weaker_rivals != 0 {
        state = CONTESTED_REGION;
    }
    if stronger_rivals != 0 {
        state = OUTMATCHED_REGION;
    }
    if units_in(game, nation, region) == 0 && own_colonies == 0 {
        state = CONTESTED_REGION;
    }
    game.region_states[nation as usize][region as usize] = state;
}

/// Notes the largest rival colony on a body of land, or the number of rival units there up to
/// four if that is more.
fn note_rival_presence(game: &mut Game, nation: i16, region: i16) {
    let presence_index = region as usize;
    for colony_index in 0..game.header.colony_count() {
        set_colony(game, colony_index);
        let colony = current_colony(game);
        if i16::from(colony.nation()) == nation {
            continue;
        }
        let (x, y) = position_of_colony(colony);
        if land_region_at(game, x, y) != region {
            continue;
        }
        let population = i16::from(colony.population());
        let presence = i16::from(game.rival_presence[presence_index]);
        game.rival_presence[presence_index] = max_int_1028_e350(presence, population) as u8;
    }
    let rival_units: i16 = (0..i16::from(EUROPEAN_NATION_COUNT))
        .filter(|&rival| rival != nation)
        .map(|rival| units_in(game, rival, region))
        .sum();
    let rival_units = min_int_1028_e376(rival_units, RIVAL_UNITS_COUNTED_AT_MOST);
    let presence = i16::from(game.rival_presence[presence_index]);
    game.rival_presence[presence_index] = max_int_1028_e350(presence, rival_units) as u8;
}

/// Sends each of the power's units that is free and not defending a colony to the plan it
/// reaches most cheaply for the plan's weight, and makes that plan weigh more for the units
/// after it, unless it is an attack.
fn send_units_to_plans(
    game: &mut Game,
    nation: i16,
    spread: i16,
    plan_weights: &mut [i16; PLANS_OF_A_NATION],
) {
    for unit_index in 0..game.header.unit_count() {
        let unit = unit_mut(game, unit_index);
        if i16::from(unit.owner_nation()) != nation || unit.mission() == DEFENDING_ITS_COLONY {
            continue;
        }
        let orders = unit.orders();
        if orders.0 < FIRST_ORDERS_OF_THE_COMPUTER {
            unit.set_mission(AWAITING_A_PLAN);
        }
        if orders != Orders::NONE && !is_fortified(orders) {
            continue;
        }
        if unit.mission() == LANDING_SETTLERS || unit.mission() == LANDING_AN_ARMY {
            unit.set_mission(AWAITING_A_PLAN);
        }
        let (x, y) = position_of_unit(game, unit_index);
        let region = land_region_at(game, x, y);
        let kind = unit_at(game, unit_index).kind();
        let is_soldier = kind == UnitKind::SOLDIERS || kind == UnitKind::DRAGOONS;
        if is_soldier && !has_company_to_move_with(game, nation, region) {
            continue;
        }
        let Some(plan_index) = cheapest_plan(game, nation, unit_index, spread, plan_weights) else {
            continue;
        };
        let plan = plans_of(game, nation)[plan_index];
        give_plan(unit_mut(game, unit_index), &plan);
        if i16::from(plan.kind()) != ATTACK {
            plan_weights[plan_index] = plan_weights[plan_index].wrapping_add(1);
        }
    }
}

fn has_company_to_move_with(game: &Game, nation: i16, region: i16) -> bool {
    let units = region_byte(&game.regions.unit_counts, nation, region);
    units >= UNITS_ON_LAND_TO_MOVE_ALONE
        || (units >= UNITS_ON_LAND_TO_MOVE_WITH_A_COLONY && colonies_in(game, nation, region) != 0)
}

fn plans_of(game: &Game, nation: i16) -> &[Plan] {
    let first = nation as usize * PLANS_OF_A_NATION;
    &game.plans[first..first + PLANS_OF_A_NATION]
}

/// The plan a unit reaches most cheaply: its distance times the plan's weight, over the
/// plan's priority. A plan whose cost is too great for its priority is passed over, and a
/// fortified land unit leaves only a plan that matters more than its post.
fn cheapest_plan(
    game: &Game,
    nation: i16,
    unit_index: i16,
    spread: i16,
    plan_weights: &[i16; PLANS_OF_A_NATION],
) -> Option<usize> {
    let unit = unit_at(game, unit_index);
    let (x, y) = position_of_unit(game, unit_index);
    let region = land_region_at(game, x, y);
    let kinds_taken = unit_type_byte(&game.unit_types, unit.kind(), FLAGS_OFFSET, ROUTINE);
    let is_fortified_on_land = is_fortified(unit.orders()) && !is_ship(unit.kind());
    let mut best_cost = NO_SCORE;
    let mut best_plan = None;
    for (plan_index, plan) in plans_of(game, nation).iter().enumerate() {
        let kind = plan.kind();
        if kind == NO_KIND || !takes_on_plans_of_kind(kinds_taken, kind) {
            continue;
        }
        let (plan_x, plan_y) = (i16::from(plan.x()), i16::from(plan.y()));
        if land_region_at(game, plan_x, plan_y) != region && !is_ship(unit.kind()) {
            continue;
        }
        if !can_carry_out(unit, kind) {
            continue;
        }
        let weight = plan_weights[plan_index];
        let priority = i16::from(plan.priority());
        let cost = map_dist(x, y, plan_x, plan_y).wrapping_mul(weight) / (priority + 1);
        if is_fortified_on_land {
            if is_colony(game, x, y) >= 0 {
                continue;
            }
            let is_worth_leaving_the_post = plan.priority()
                > LOWEST_PRIORITY_TO_LEAVE_A_FORTIFICATION
                && (priority.wrapping_mul(spread) >= cost || weight == spread);
            if !is_worth_leaving_the_post {
                continue;
            }
        }
        if cost < best_cost && (priority * 3) >> 1 >= cost / spread {
            best_cost = cost;
            best_plan = Some(plan_index);
        }
    }
    best_plan
}

fn takes_on_plans_of_kind(kinds_taken: u8, kind: i8) -> bool {
    assert!(
        (0..PLAN_KINDS_A_UNIT_KIND_CAN_NAME).contains(&kind),
        "{ROUTINE} reads a plan of kind {kind}"
    );
    u16::from(kinds_taken) & (1 << kind) != 0
}

fn can_carry_out(unit: &Unit, kind: i8) -> bool {
    let flags = unit.condition_flags();
    match i16::from(kind) {
        SETTLERS_LANDING => flags & CAN_LAND_FLAG != 0,
        ARMY_LANDING => flags & CARRIES_AN_ARMY_FLAG != 0,
        _ => true,
    }
}

fn give_plan(unit: &mut Unit, plan: &Plan) {
    let mission = match i16::from(plan.kind()) {
        SETTLERS_LANDING => LANDING_SETTLERS,
        ARMY_LANDING => LANDING_AN_ARMY,
        _ => CARRYING_OUT_A_PLAN,
    };
    unit.set_mission(mission);
    unit.set_orders(Orders::MISSION);
    unit.set_destination(plan.x() as u8, plan.y() as u8);
}

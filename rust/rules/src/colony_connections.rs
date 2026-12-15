//! A computer colony's road toward a neighbouring colony of its power: the first square on
//! the way that has none is given a pioneer's turn of road building.

use crate::close_route::close_move;
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Handlers, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_planes::{
    feature_get, is_anything, is_city, is_hostile, land_region_at, terrain_at, ROAD_FEATURE,
    SETTLEMENT_FEATURE,
};
use crate::mini_map_highlight::MiniMapPicture;
use crate::pioneer_work::{perform_orders_road, work_turns};
use crate::popup_text::PopupFonts;
use crate::random::rand_range;
use crate::record::{field_position, table_byte};
use crate::regions::REGION_COUNT;
use crate::stack_placing::{self, make_fake_unit};
use crate::unit::UnitKind;
use crate::unit_removal::blow_fake_unit;
use crate::unit_type::{UnitType, ICON_OFFSET};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "try_connect";
/// How few colonies a power must have on a body of land before its colonies are joined.
const FEWEST_COLONIES_JOINED: u8 = 2;
/// How far apart two colonies may be on both axes and still be joined.
const FARTHEST_NEIGHBOUR: i16 = 7;
/// The limit the short-range route is searched under.
const ROUTE_LIMIT: i16 = 0x63;
/// The kind of unit the route is searched for.
const LAND_SEARCHER: i16 = 1;
/// The moving nation of a search that ignores who holds the squares.
const ANY_NATION: i16 = -1;
/// The direction `close_move` gives for staying on the square.
const STAYING_PUT: i16 = 8;
/// How many more turns than the terrain's work a colony must have been idle for.
const IDLE_TURNS_BEYOND_THE_WORK: i16 = 2;
/// The turns of work the pioneer starts with, so that one turn finishes the road.
const WORK_ALREADY_DONE: u8 = 0x63;
const FAKE_UNIT_STRENGTH: i16 = 0;
const NOBODY: i16 = -1;

/// A square of the map, by column and row.
type Square = (i16, i16);

/// The original's `try_connect`: for a computer power's current colony, on a body of land
/// where the power has at least two, looks at its other colonies there near enough, each
/// taken at random. A route is walked toward the one taken from where the last walk ended;
/// when it reaches a square with neither road nor settlement that no other power holds,
/// and the colony has been idle long enough, a pioneer builds road there for a turn. Gives
/// whether one did.
#[allow(clippy::too_many_arguments)]
pub fn try_connect(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    mini_map: &MiniMapPicture,
    fonts: PopupFonts,
) -> i16 {
    let colony = &game.colonies[game.current.colony_record];
    let mut walker = (i16::from(colony.x()), i16::from(colony.y()));
    let nation = colony.nation();
    let region = land_region_at(game, walker.0, walker.1);
    let colonies_in_region = region_colony_count(game, nation, region);
    if colonies_in_region < FEWEST_COLONIES_JOINED {
        return 0;
    }
    let chance = i16::from(colonies_in_region - FEWEST_COLONIES_JOINED);
    for other_colony in 0..game.header.colony_count() {
        let other = &game.colonies[other_colony as usize];
        if other.nation() != nation || game.current.colony_requested == other_colony {
            continue;
        }
        let target = (i16::from(other.x()), i16::from(other.y()));
        if is_far_on_both_axes(walker, target) || land_region_at(game, target.0, target.1) != region
        {
            continue;
        }
        if rand_range(&mut game.random, 0, chance) != 0 {
            continue;
        }
        let is_reached = walk_toward(game, host, controls, report, &mut walker, target, fonts);
        if is_reached || is_held_by_another(game, walker, i16::from(nation)) {
            continue;
        }
        if !is_idle_long_enough(game, walker) {
            return 0;
        }
        build_road_for_a_turn(
            game, host, controls, report, mini_map, walker, nation, fonts,
        );
        return 1;
    }
    0
}

/// How many colonies `nation` has on the body of land `region`, read by its position in the
/// whole table, as the original's indexing does: no body of land reads the byte before the
/// nation's row.
fn region_colony_count(game: &Game, nation: u8, region: i16) -> u8 {
    let position = i32::from(nation) * REGION_COUNT as i32 + i32::from(region);
    usize::try_from(position)
        .ok()
        .and_then(|position| game.regions.colony_counts.as_flattened().get(position))
        .copied()
        .unwrap_or_else(|| {
            panic!(
                "{ROUTINE} reads the colonies of nation {nation} on body of land {region}, \
                 outside the table"
            )
        })
}

/// Whether two squares are too far apart on both axes for their colonies to be joined. The
/// original takes a colony far apart on one axis only as near enough.
fn is_far_on_both_axes((x, y): Square, (target_x, target_y): Square) -> bool {
    let column_distance = target_x.wrapping_sub(x).wrapping_abs();
    let row_distance = target_y.wrapping_sub(y).wrapping_abs();
    column_distance >= FARTHEST_NEIGHBOUR && row_distance >= FARTHEST_NEIGHBOUR
}

/// Walks `walker` square by square along the short-range route to `target`, every step
/// costing alike, until the route ends, the target is reached, or a square has neither road
/// nor settlement and no colony. Gives whether the walk ended anywhere but such a square.
fn walk_toward(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    walker: &mut Square,
    target: Square,
    fonts: PopupFonts,
) -> bool {
    let path = &mut game.path_search;
    path.is_every_step_flat = true;
    path.moving_nation = ANY_NATION;
    (path.target_column, path.target_row) = target;
    path.unit_type = LAND_SEARCHER;
    let is_reached = loop {
        let direction = close_move(
            game,
            host,
            controls,
            report,
            walker.0,
            walker.1,
            ROUTE_LIMIT,
            fonts,
        );
        if direction < 0 || direction == STAYING_PUT {
            break true;
        }
        let steps = &game.steps;
        walker.0 = walker
            .0
            .wrapping_add(i16::from(steps.column_steps[direction as usize]));
        walker.1 = walker
            .1
            .wrapping_add(i16::from(steps.row_steps[direction as usize]));
        if *walker == target {
            break true;
        }
        if !is_on_the_way(game, *walker) {
            break false;
        }
    };
    game.path_search.is_every_step_flat = false;
    is_reached
}

/// Whether a square already joins colonies: one with a colony, a road or a settlement.
fn is_on_the_way(game: &Game, (x, y): Square) -> bool {
    is_city(game, x, y) >= 0 || feature_get(game, x, y) & (SETTLEMENT_FEATURE | ROAD_FEATURE) != 0
}

/// Whether a power other than `nation` holds the square, by its units or settlements or by
/// its hostile presence.
fn is_held_by_another(game: &Game, (x, y): Square, nation: i16) -> bool {
    let is_another = |owner: i16| owner > NOBODY && owner != nation;
    is_another(is_anything(game, x, y)) || is_another(is_hostile(game, x, y, nation))
}

/// Whether the current colony has been idle for two turns more than the square's terrain
/// takes to work, compared as signed bytes, as the original does.
fn is_idle_long_enough(game: &Game, (x, y): Square) -> bool {
    let terrain = terrain_at(game, x, y);
    let turns_needed = i16::from(work_turns(game, terrain, ROUTINE))
        .wrapping_add(IDLE_TURNS_BEYOND_THE_WORK) as i8;
    game.colonies[game.current.colony_record].ai_idle_turns() >= turns_needed
}

/// Puts a throwaway pioneer of `nation` on the square, with its work all but done, has it
/// build road for a turn and takes it away.
#[allow(clippy::too_many_arguments)]
fn build_road_for_a_turn(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    mini_map: &MiniMapPicture,
    square: Square,
    nation: u8,
    fonts: PopupFonts,
) {
    let icon = pioneer_icon(game);
    let pioneer = make_fake_unit(
        game,
        host,
        controls,
        report,
        icon,
        stack_placing::Square {
            x: square.0,
            y: square.1,
        },
        i16::from(nation),
        FAKE_UNIT_STRENGTH,
        fonts,
    );
    game.units.records[pioneer as usize].set_counter(WORK_ALREADY_DONE);
    perform_orders_road(game, host, controls, report, mini_map, pioneer, fonts);
    blow_fake_unit(game);
}

fn pioneer_icon(game: &Game) -> i16 {
    let position = field_position::<UnitType>(i16::from(UnitKind::PIONEERS.0), ICON_OFFSET);
    i16::from(table_byte(&game.unit_types, position, ROUTINE))
}

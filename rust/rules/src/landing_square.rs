//! Which square around a computer player's unit it lands on or stays on: the one whose
//! ground defends best, with the most open land around it.

use crate::control_chain::Controls;
use crate::diplomacy::{get_treaty, PEACE_TERM};
use crate::directions::{DIRECTION_COUNT, NO_DIRECTION};
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map::on_map;
use crate::map_planes::{
    is_anything, is_city, is_unit, land_region_at, owner_of, site_get, terrain_at, terrain_is_ocean,
};
use crate::map_searches::top_unit_in_square;
use crate::nation::{european_controls, is_played_by_human};
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_byte};
use crate::regions::region_build_factor;
use crate::stack::{stack_check, UNITS};
use crate::terrain::{TerrainFacts, DEFENCE_OFFSET};
use crate::unit::UnitKind;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "find_beach";
/// Staying put is looked at after the eight directions, as a ninth.
const STAYING_PUT: usize = DIRECTION_COUNT;
const NO_SCORE: i16 = -1;
const NOBODY: i16 = -1;
/// The low half of a site byte: what the square is worth to settle.
const SITE_WORTH_MASK: u8 = 0x0f;
/// How much more a body of land's invitation to build weighs than a square's worth.
const BUILD_FACTOR_SHIFT: u32 = 4;

/// The original's `find_beach`: the direction from (`x`, `y`) of the square a unit of
/// `nation` does best on, or [`NO_DIRECTION`] for staying put when no square beats it.
///
/// A square counts when it is land on the map and the unit can stay there or enter it:
/// nobody is on it, or a lone unit of the nation's own stands outside a settlement and is
/// artillery exactly when the unit moving is not. Its score is its terrain's defence and,
/// where `counts_open_land`, for each empty land square around it that does not border a
/// human player at peace with the nation, that square's worth and the body of land's
/// invitation to build. Of equal scores the first direction is kept.
#[allow(clippy::too_many_arguments)]
pub fn find_beach(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    nation: i16,
    x: i16,
    y: i16,
    counts_open_land: bool,
    is_artillery: bool,
    fonts: PopupFonts,
) -> i16 {
    let mut best_score = NO_SCORE;
    let mut best_direction = NO_DIRECTION;
    for direction in 0..=STAYING_PUT {
        let (column, row) = game.steps.neighbour(x, y, direction);
        let is_open = is_open_to(
            game,
            host,
            controls,
            report,
            nation,
            column,
            row,
            is_artillery,
            fonts,
        );
        let is_dry_land =
            on_map(game.map_size, column, row) && !terrain_is_ocean(game, column, row);
        if !is_dry_land || !(direction == STAYING_PUT || is_open) {
            continue;
        }
        let score = square_score(game, nation, column, row, counts_open_land);
        if score > best_score {
            best_score = score;
            best_direction = direction as i16;
        }
    }
    best_direction
}

/// Whether nobody is on a square, or a lone unit of the nation's own that the moving unit
/// may join stands there outside a settlement.
#[allow(clippy::too_many_arguments)]
fn is_open_to(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    nation: i16,
    column: i16,
    row: i16,
    is_artillery: bool,
    fonts: PopupFonts,
) -> bool {
    let holder = is_anything(game, column, row);
    if holder < 0 {
        return true;
    }
    if is_city(game, column, row) >= 0 || holder != nation {
        return false;
    }
    let unit = top_unit_in_square(game, host, controls, report, column, row, fonts);
    stack_check(game, unit, UNITS) == 1 && is_unit_artillery(game, unit) != is_artillery
}

fn is_unit_artillery(game: &Game, unit: i16) -> bool {
    game.units.records[unit as usize].kind() == UnitKind::ARTILLERY
}

/// A square's terrain defence, with the open land around it where that counts.
fn square_score(game: &Game, nation: i16, column: i16, row: i16, counts_open_land: bool) -> i16 {
    let defence = terrain_defence(game, terrain_at(game, column, row));
    if !counts_open_land {
        return defence;
    }
    let build_factor =
        region_build_factor(&game.regions, nation, land_region_at(game, column, row));
    let open_land_worth = (0..DIRECTION_COUNT)
        .map(|direction| game.steps.neighbour(column, row, direction))
        .filter(|&(around_x, around_y)| is_open_land_to_settle(game, nation, around_x, around_y))
        .map(|(around_x, around_y)| {
            i16::from(site_get(game, around_x, around_y) & SITE_WORTH_MASK)
                .wrapping_add(build_factor << BUILD_FACTOR_SHIFT)
        })
        .fold(0, i16::wrapping_add);
    defence.wrapping_add(open_land_worth)
}

/// Whether a square is land on the map with no unit on it, not held by a human player the
/// nation is at peace with.
fn is_open_land_to_settle(game: &Game, nation: i16, column: i16, row: i16) -> bool {
    let is_dry_land = on_map(game.map_size, column, row) && !terrain_is_ocean(game, column, row);
    if !is_dry_land || is_unit(game, column, row) >= 0 {
        return false;
    }
    let holder = i16::from(owner_of(game, column, row));
    !is_human_at_peace_with(game, nation, holder)
}

fn is_human_at_peace_with(game: &Game, nation: i16, holder: i16) -> bool {
    if holder == NOBODY || !is_played_by_human(holder as u8, &european_controls(&game.nation_texts))
    {
        return false;
    }
    get_treaty(&game.nations, &game.tribes, nation, holder) & PEACE_TERM != 0
}

fn terrain_defence(game: &Game, terrain: i16) -> i16 {
    let position = field_position::<TerrainFacts>(terrain, DEFENCE_OFFSET);
    i16::from(table_byte(&game.terrain_facts, position, ROUTINE))
}

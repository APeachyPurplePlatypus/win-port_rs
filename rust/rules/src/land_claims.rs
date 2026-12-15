//! Which squares of the current colony's map a tribe still claims.

use crate::colony_fields::{get_field, get_indian};
use crate::control_chain::Controls;
use crate::diplomacy::{get_treaty, DEALINGS_TERM};
use crate::field_status::colony_field_table;
use crate::game::{Game, COLONY_MAP_SIDE};
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map::on_map;
use crate::map_planes::{is_city, is_unit, land_region_at, owner_set, terrain_is_ocean};
use crate::nation::has_father;
use crate::nearest::find_close_village;
use crate::popup_text::PopupFonts;
use crate::tribe_reach::tribe_radius;
use crate::window_classes::ReportWindowParts;

const NOBODY: i16 = -1;
/// The father whose nation no tribe claims land from.
const PETER_MINUIT: i16 = 2;
/// The colony's own square on its map of five squares by five.
const MIDDLE_OF_COLONY_MAP: i16 = 2;
/// Any nation: `find_close_village` looks at every tribe's settlements.
const ANY_NATION: i16 = -1;

/// The original's `colony_indian_table`: notes the marks of the current colony's squares,
/// then which tribe still claims each square, by column and row, a row at a time. A claim
/// on a square with no mark, no unit and no settlement is also written into the map.
pub fn colony_indian_table(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let colony = game.colonies[game.current.colony_record];
    let (colony_x, colony_y) = (i16::from(colony.x()), i16::from(colony.y()));
    let colony_nation = i16::from(colony.nation());
    let region = land_region_at(game, colony_x, colony_y);
    colony_field_table(game, host, controls, report, fonts);
    for row in 0..COLONY_MAP_SIDE {
        for column in 0..COLONY_MAP_SIDE {
            let x = colony_x + column as i16 - MIDDLE_OF_COLONY_MAP;
            let y = colony_y + row as i16 - MIDDLE_OF_COLONY_MAP;
            let mut owner = nearby_tribe(game, x, y, region);
            if is_claim_lost(game, column as i16, row as i16, x, y) {
                owner = NOBODY;
            }
            if owner >= 0
                && get_treaty(&game.nations, &game.tribes, colony_nation, owner) & DEALINGS_TERM
                    == 0
            {
                owner = NOBODY;
            }
            if has_father(&game.nations, colony_nation, PETER_MINUIT) {
                owner = NOBODY;
            }
            game.land_claims_copy[column][row] = owner as i8;
            game.land_claims[column][row] = owner as i8;
            if owner >= 0 && is_claim_kept_on_the_map(game, column, row, x, y) {
                owner_set(game, x, y, owner);
            }
        }
    }
}

/// The nation of the tribe whose settlement nearest a square, in the colony's body of land,
/// is close enough to claim it, or nobody. The settlement found is made current.
fn nearby_tribe(game: &mut Game, x: i16, y: i16, region: i16) -> i16 {
    if !on_map(game.map_size, x, y) {
        return NOBODY;
    }
    let village = find_close_village(game, x, y, ANY_NATION, region);
    if village < 0 {
        return NOBODY;
    }
    let reach = tribe_radius(&game.tribes, game.current.tribe_requested);
    if game.nearest_distance > reach {
        return NOBODY;
    }
    i16::from(game.settlements[game.current.settlement_record].owner())
}

/// Whether a square is worked by a colonist, is water, or has its claim settled already.
fn is_claim_lost(game: &Game, column: i16, row: i16, x: i16, y: i16) -> bool {
    get_field(game, column, row) >= 0
        || terrain_is_ocean(game, x, y)
        || get_indian(game, column, row)
}

fn is_claim_kept_on_the_map(game: &Game, column: usize, row: usize, x: i16, y: i16) -> bool {
    game.grid_marks[column][row] == 0 && is_unit(game, x, y) < 0 && is_city(game, x, y) < 0
}

//! Putting a colonist to work on a square around the current colony, and taking the land
//! for it from the tribe that claims it.

use crate::colony::{Colony, WORKPLACES_OFFSET};
use crate::colony_fields::{colonist_find, set_indian};
use crate::control_chain::Controls;
use crate::directions::field_index;
use crate::game::{Game, COLONY_MAP_SIDE};
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_planes::{is_city, is_unit, land_region_at, owner_set};
use crate::nation::{is_played_by_a_person, EUROPEAN_NATION_COUNT};
use crate::nearest::find_close_village;
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_byte_mut};
use crate::resources::resource_at;
use crate::treasury::{check_gold, subtract_gold};
use crate::tribe::LAND_SALES_OFFSET;
use crate::tribe_alarm::piss_off;
use crate::village::village_bribe;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "set_field";
/// Where the colony itself is on the colony screen's map.
const MIDDLE_OF_COLONY_MAP: i16 = 2;
const NO_CLAIM: i8 = -1;
const NOBODY: i8 = -1;
const ANY_NATION: i16 = -1;
const NO_RESOURCE: i16 = -1;
/// The tribe's alarm at land taken from it: five, and the level of difficulty more when a
/// person is moving; twice that with its settlement two squares away or nearer, three times
/// at one square, and doubled again for land with a resource.
const ALARM_AT_TAKEN_LAND: i16 = 5;
const NEAR_SETTLEMENT: i16 = 2;
const NEXT_TO_SETTLEMENT: i16 = 1;

/// The original's `set_field`: puts a colonist, or -1 for nobody, to work on a place of the
/// colony screen's map. A colonist really put to work, not only tried there, makes the
/// square the colony's power's when nobody is on it, and takes it from a tribe that claims
/// it: a computer power buys it if it keeps half the price again, and otherwise the tribe is
/// alarmed. Either way the claim is settled.
#[allow(clippy::too_many_arguments)]
pub fn set_field(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    column: i16,
    row: i16,
    colonist: i8,
    fonts: PopupFonts,
) {
    let field = field_index(&game.steps, column, row);
    let colony = game.colonies[game.current.colony_record];
    let region = land_region_at(game, i16::from(colony.x()), i16::from(colony.y()));
    if field < 0 {
        return;
    }
    let current_colony = game.current.colony_record as i16;
    let workplace = field_position::<Colony>(current_colony, WORKPLACES_OFFSET) + i32::from(field);
    *table_byte_mut(&mut game.colonies, workplace, ROUTINE) = colonist as u8;
    if colonist < 0 || game.is_placing_on_trial {
        return;
    }
    let x = i16::from(colony.x()) + column - MIDDLE_OF_COLONY_MAP;
    let y = i16::from(colony.y()) + row - MIDDLE_OF_COLONY_MAP;
    let power = i16::from(colony.nation());
    if is_unit(game, x, y) < 0 && is_city(game, x, y) < 0 {
        owner_set(game, x, y, power);
    }
    let claimant = i16::from(*land_claim_mut(game, column, row));
    if claimant >= 0 {
        find_close_village(game, x, y, ANY_NATION, region);
        if price_paid_for_land(game, power, x, y) == 0 {
            let alarm = alarm_at_taken_land(game, x, y);
            let tribe = claimant - i16::from(EUROPEAN_NATION_COUNT);
            piss_off(game, host, controls, report, tribe, power, alarm, fonts);
        }
        *land_claim_mut(game, column, row) = NO_CLAIM;
    }
    set_indian(game, column, row, true);
}

/// The original's `pick_up_colonist`: takes a colonist off the place of the colony screen's
/// map that names it, the last such place when several do. The colonist is matched by the
/// low byte of its number alone.
#[allow(clippy::too_many_arguments)]
pub fn pick_up_colonist(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    colonist: i16,
    fonts: PopupFonts,
) {
    let Some((column, row)) = colonist_find(game, colonist as i8) else {
        return;
    };
    set_field(game, host, controls, report, column, row, NOBODY, fonts);
}

fn land_claim_mut(game: &mut Game, column: i16, row: i16) -> &mut i8 {
    usize::try_from(column)
        .ok()
        .zip(usize::try_from(row).ok())
        .and_then(|(column, row)| game.land_claims.get_mut(column)?.get_mut(row))
        .unwrap_or_else(|| panic!("{ROUTINE} reads the claim at {column}, {row}, off the map"))
}

/// What a tribe's nation or a computer power pays for the land to the nearest settlement,
/// or nought. It buys when it keeps half the price again, and the tribe notes the sale, even
/// of land priced at nought.
fn price_paid_for_land(game: &mut Game, power: i16, x: i16, y: i16) -> i16 {
    if is_played_by_a_person(&game.nation_texts, power, ROUTINE) {
        return 0;
    }
    let settlement = game.current.settlement_requested;
    let price = village_bribe(game, settlement, power, x, y);
    let gold_left = check_gold(&game.nations, power) - i32::from(price);
    if gold_left < i32::from(price >> 1) {
        return 0;
    }
    let sales = &mut game.tribes[game.current.tribe_record].0[LAND_SALES_OFFSET];
    *sales = sales.wrapping_add(1);
    subtract_gold(&mut game.nations, power, i32::from(price));
    price
}

fn alarm_at_taken_land(game: &Game, x: i16, y: i16) -> i16 {
    let mover = game.header.turn_nation();
    let difficulty = match is_played_by_a_person(&game.nation_texts, mover, ROUTINE) {
        true => i16::from(game.header.difficulty()),
        false => 0,
    };
    let base = difficulty + ALARM_AT_TAKEN_LAND;
    let mut alarm = base;
    if game.nearest_distance <= NEAR_SETTLEMENT {
        alarm += base;
    }
    if game.nearest_distance <= NEXT_TO_SETTLEMENT {
        alarm += base;
    }
    if resource_at(game, x, y) != NO_RESOURCE {
        alarm *= 2;
    }
    alarm
}

/// The original's `pick_up_invalid_colonists`: takes the colonists off every square of the
/// colony screen's map that has a mark, row by row.
pub fn pick_up_invalid_colonists(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    for row in 0..COLONY_MAP_SIDE {
        for column in 0..COLONY_MAP_SIDE {
            if game.grid_marks[column][row] != 0 {
                set_field(
                    game,
                    host,
                    controls,
                    report,
                    column as i16,
                    row as i16,
                    NOBODY,
                    fonts,
                );
            }
        }
    }
}

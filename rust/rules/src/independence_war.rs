//! One turn of the War of Independence, for the crown or for the rebels.

use crate::allied_landing::{allied_invasion, LandingHost, LandingWindows};
use crate::control_chain::Controls;
use crate::crown_purchases::royal_edicts;
use crate::current::set_europe;
use crate::game::Game;
use crate::host::TickClock;
use crate::mercenary_offer::offer_wartime_mercenaries;
use crate::mobilization::revolution_mobilize;
use crate::nation::{self, Nation};
use crate::record::{field_position, table_byte, table_byte_mut};
use crate::royal_landing::king_invasion;
use crate::tory_uprising::tory_unrest;

const ROUTINE: &str = "revolution_check";

/// The flag a rebel power's record keeps once its Continental Army has been raised.
const CONTINENTAL_ARMY_RAISED_FLAG: u8 = 0x08;

const REGULARS: usize = 0;
const CAVALRY: usize = 1;
const MEN_O_WAR: usize = 2;
const ARTILLERY: usize = 3;

const LANDING_OF_THE_INTERVENTION: i16 = 0;

/// The original's `revolution_check`: one turn of the War of Independence for `nation`.
///
/// On the crown's turn, once the rebels have raised their army, the crown makes its edicts;
/// then while any regulars, cavalry or artillery are left its force invades the rebels, and
/// with none left the Tories rise instead. On the rebels' turn, the first time, their
/// Continental Army is raised; after that, the intervening power's force lands once it has
/// declared and has a man-of-war left, and otherwise mercenaries may be offered.
pub fn revolution_check(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    nation: i16,
) {
    set_europe(game, nation);
    if nation == game.header.mother_country() {
        wage_the_crowns_war(game, host, clock, controls, windows, nation);
        return;
    }
    if !has_raised_the_continental_army(game, nation) {
        revolution_mobilize(
            game,
            host,
            controls,
            windows.report,
            nation as i8,
            windows.fonts,
        );
        mark_the_continental_army_raised(game, nation);
        return;
    }
    let intervention_ships = game.header.intervention_forces()[MEN_O_WAR];
    if game.header.is_intervention_declared() && intervention_ships != 0 {
        allied_invasion(
            game,
            host,
            clock,
            controls,
            windows,
            LANDING_OF_THE_INTERVENTION,
        );
        return;
    }
    offer_wartime_mercenaries(game, host, clock, controls, windows);
}

fn wage_the_crowns_war(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    crown: i16,
) {
    let player = game.header.player_nation();
    if has_raised_the_continental_army(game, player) {
        royal_edicts(game, host, controls, windows.report, crown, windows.fonts);
    }
    let forces = game.header.royal_forces();
    let arms_left = forces[REGULARS]
        .wrapping_add(i16::from(forces[ARTILLERY] > 0))
        .wrapping_add(i16::from(forces[CAVALRY] > 0));
    if arms_left != 0 {
        king_invasion(game, host, clock, controls, windows, player);
    } else {
        tory_unrest(
            game,
            host,
            clock,
            controls,
            windows.report,
            player,
            windows.fonts,
        );
    }
}

fn has_raised_the_continental_army(game: &Game, power: i16) -> bool {
    let position = field_position::<Nation>(power, nation::FLAGS_OFFSET);
    table_byte(&game.nations, position, ROUTINE) & CONTINENTAL_ARMY_RAISED_FLAG != 0
}

fn mark_the_continental_army_raised(game: &mut Game, power: i16) {
    let position = field_position::<Nation>(power, nation::FLAGS_OFFSET);
    *table_byte_mut(&mut game.nations, position, ROUTINE) |= CONTINENTAL_ARMY_RAISED_FLAG;
}

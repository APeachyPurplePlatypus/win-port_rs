//! Which unit of a stack defends it.

use crate::combat_strength::get_combat;
use crate::control_chain::Controls;
use crate::game::Game;
use crate::ground_defence::get_defense;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map::on_map;
use crate::map_planes::{is_colony, terrain_is_ocean};
use crate::popup_text::PopupFonts;
use crate::unit::{Orders, UnitKind};
use crate::unit_chain::{next_unit, top_unit};
use crate::unit_facts::is_ship;
use crate::unit_type::{unit_type_byte, ATTACK_OFFSET};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "best_defender";
const NO_UNIT: i16 = -1;
const FIRST_TRIBE_NATION: u8 = 4;
/// The defence outweighs the defender's own strength, which only breaks ties.
const DEFENCE_SHIFT: u32 = 8;
const WEAKEST_DEFENCE: u16 = 0xff;
/// Artillery left unfortified outside a colony counts for an eighth.
const UNFORTIFIED_ARTILLERY_SHIFT: u32 = 3;
const ARTILLERY_AGAINST_NATIVES: u16 = 2;

/// Where the stack stands: whether in a colony, and, on the map, whether at sea.
#[derive(Clone, Copy)]
struct Ground {
    is_in_colony: bool,
    is_at_sea: Option<bool>,
}

/// The original's `best_defender`: the unit of `unit_index`'s stack that defends it against
/// `attacker_index`, or -1. The highest score defends, the last of equals; in a colony only
/// units that can attack defend, and only ships at sea and land units on land.
#[allow(clippy::too_many_arguments)]
pub fn best_defender(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit_index: i16,
    attacker_index: i16,
    fonts: PopupFonts,
) -> i16 {
    if unit_index < 0 {
        return NO_UNIT;
    }
    let ground = ground_of(game, unit_index);
    let mut best = NO_UNIT;
    let mut best_score = 0;
    let mut defender = top_unit(&game.units, unit_index);
    while defender >= 0 {
        let score = defence_score(
            game,
            host,
            controls,
            report,
            defender,
            attacker_index,
            ground,
            fonts,
        );
        if can_defend(game, defender, ground) && score >= best_score {
            best_score = score;
            best = defender;
        }
        defender = next_unit(&game.units, defender);
    }
    best
}

fn ground_of(game: &Game, unit_index: i16) -> Ground {
    let unit = &game.units.records[unit_index as usize];
    let (x, y) = (i16::from(unit.x()), i16::from(unit.y()));
    Ground {
        is_in_colony: is_colony(game, x, y) >= 0,
        is_at_sea: on_map(game.map_size, x, y).then(|| terrain_is_ocean(game, x, y)),
    }
}

/// The defender's defence against the attacker, ahead of the strength it would defend with
/// anywhere, weaker scoring higher. Artillery counts for little unfortified in the open and
/// double in a colony attacked by natives.
#[allow(clippy::too_many_arguments)]
fn defence_score(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    defender: i16,
    attacker_index: i16,
    ground: Ground,
    fonts: PopupFonts,
) -> u16 {
    let defence = get_defense(
        game,
        host,
        controls,
        report,
        defender,
        attacker_index,
        fonts,
    );
    let strength = get_combat(game, defender, false);
    let score = ((defence as u16) << DEFENCE_SHIFT)
        .wrapping_add(WEAKEST_DEFENCE.wrapping_sub(strength as u16));
    let unit = game.units.records[defender as usize];
    if unit.kind() != UnitKind::ARTILLERY {
        return score;
    }
    if !ground.is_in_colony {
        let is_fortified = matches!(unit.orders(), Orders::FORTIFY | Orders::FORTIFIED);
        return match is_fortified {
            true => score,
            false => score >> UNFORTIFIED_ARTILLERY_SHIFT,
        };
    }
    // BUG(1995) B2: the attacker is looked up as a unit, though every caller passes a nation.
    let attacker = &game.units.records[attacker_index as usize];
    match attacker.owner_nation() >= FIRST_TRIBE_NATION {
        true => score.wrapping_mul(ARTILLERY_AGAINST_NATIVES),
        false => score,
    }
}

fn can_defend(game: &Game, defender: i16, ground: Ground) -> bool {
    let kind = game.units.records[defender as usize].kind();
    if ground.is_in_colony && unit_type_byte(&game.unit_types, kind, ATTACK_OFFSET, ROUTINE) == 0 {
        return false;
    }
    match ground.is_at_sea {
        Some(is_at_sea) => is_ship(kind) == is_at_sea,
        None => true,
    }
}

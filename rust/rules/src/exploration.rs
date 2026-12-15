//! A European power's units exploring the map: the squares around a unit become seen.

use crate::arithmetic::shift_left_in_sixteen_bits;
use crate::colony_facts::set_see;
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::map::on_map;
use crate::map_planes::{
    feature_get, land_region_at, lost_city_at, owner_of, owner_set, site_loc, terrain_is_ocean,
};
use crate::map_searches::{find_colony, top_unit_in_square};
use crate::nation::{has_father, is_played_by_a_person, EUROPEAN_NATION_COUNT};
use crate::popup_text::PopupFonts;
use crate::sighting::spot_stack;
use crate::unit::UnitKind;
use crate::unit_facts::is_ship;
use crate::window_classes::ReportWindowParts;
use crate::woodcut_showing::woodcut;

const ROUTINE: &str = "explore_around_square";
/// A power's bit among the squares' seen bits is its number above this.
const FIRST_SEEN_BIT: i16 = 4;
const NO_OWNER: i8 = 0;
/// The feature bit of an ocean square on the Pacific's side.
const PACIFIC_FEATURE: u8 = 0x20;
const DISCOVERY_OF_THE_PACIFIC_OCEAN: i16 = 6;
const NEIGHBOURS_REACH: i16 = 1;
const HERNANDO_DE_SOTO: i16 = 7;
const NEAR_RADIUS: i16 = 1;
const FAR_RADIUS: i16 = 2;

/// The original's `explore_map_square`: marks the square seen by `nation`, makes an unowned
/// square that is not a lost city the nation's, and has the nation see the units and the
/// colony there. With `spots_only_europeans` set, only a European power's units are seen.
#[allow(clippy::too_many_arguments)]
pub fn explore_map_square(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    x: i16,
    y: i16,
    nation: i16,
    spots_only_europeans: bool,
    fonts: PopupFonts,
) {
    let seen_bit =
        shift_left_in_sixteen_bits(shift_left_in_sixteen_bits(1, nation), FIRST_SEEN_BIT);
    *site_loc(game, x, y) |= seen_bit as u8;
    if owner_of(game, x, y) < NO_OWNER && !lost_city_at(game, x, y) {
        owner_set(game, x, y, nation);
    }
    let top = top_unit_in_square(game, host, controls, report, x, y, fonts);
    // With no unit on the square the original reads the owner of the record before the unit
    // table, but spot_stack does nothing for no unit, so what it reads decides nothing.
    let is_seen = !spots_only_europeans
        || (top >= 0 && game.units.records[top as usize].owner_nation() < EUROPEAN_NATION_COUNT);
    if is_seen {
        spot_stack(&mut game.units, top, nation);
    }
    let colony = find_colony(game, host, controls, report, x, y, fonts);
    if colony >= 0 {
        set_see(game, colony, nation);
    }
}

/// The original's `explore_around_square`: a European power explores the squares within
/// `radius` of a square on the map. The square's neighbours are always explored; farther
/// squares only where a ship could sail, or, for a unit on land, on the same land. The
/// first time a person's power sees the Pacific beside the square, its woodcut is shown.
#[allow(clippy::too_many_arguments)]
pub fn explore_around_square(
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
    x: i16,
    y: i16,
    nation: i16,
    radius: i16,
    is_by_ship: bool,
    fonts: PopupFonts,
) {
    if !on_map(game.map_size, x, y) || nation >= i16::from(EUROPEAN_NATION_COUNT) {
        return;
    }
    let region = land_region_at(game, x, y);
    for row_step in radius.wrapping_neg()..=radius {
        for column_step in radius.wrapping_neg()..=radius {
            let square_x = x.wrapping_add(column_step);
            let square_y = y.wrapping_add(row_step);
            if !on_map(game.map_size, square_x, square_y) {
                continue;
            }
            let is_beyond_the_neighbours = row_step.wrapping_abs() > NEIGHBOURS_REACH
                || column_step.wrapping_abs() > NEIGHBOURS_REACH;
            if is_beyond_the_neighbours {
                if terrain_is_ocean(game, square_x, square_y) != is_by_ship {
                    continue;
                }
                if !is_by_ship && land_region_at(game, square_x, square_y) != region {
                    continue;
                }
            } else if is_the_pacific_first_seen(game, square_x, square_y, nation) {
                game.is_pacific_woodcut_called = true;
                woodcut(game, host, clock, controls, DISCOVERY_OF_THE_PACIFIC_OCEAN);
            }
            explore_map_square(
                game,
                host,
                controls,
                report,
                square_x,
                square_y,
                nation,
                is_beyond_the_neighbours,
                fonts,
            );
        }
    }
}

fn is_the_pacific_first_seen(game: &Game, x: i16, y: i16, nation: i16) -> bool {
    !game.is_pacific_woodcut_called
        && is_played_by_a_person(&game.nation_texts, nation, ROUTINE)
        && terrain_is_ocean(game, x, y)
        && feature_get(game, x, y) & PACIFIC_FEATURE != 0
}

/// The original's `explore_area`: the unit's power explores the squares within `radius` of
/// the unit, as a ship or as a unit on land.
#[allow(clippy::too_many_arguments)]
pub fn explore_area(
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
    unit: i16,
    radius: i16,
    fonts: PopupFonts,
) {
    let record = game.units.records[unit as usize];
    explore_around_square(
        game,
        host,
        clock,
        controls,
        report,
        i16::from(record.x()),
        i16::from(record.y()),
        i16::from(record.owner_nation()),
        radius,
        is_ship(record.kind()),
        fonts,
    );
}

/// The original's `explore_square`: the unit's power explores around the unit as far as
/// the unit sees: two squares for a galleon, a privateer, a frigate, or a unit on land of a
/// power with Hernando de Soto, else one; a scout sees one square farther.
#[allow(clippy::too_many_arguments)]
pub fn explore_square(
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
    unit: i16,
    fonts: PopupFonts,
) {
    let radius = sight_radius(game, unit);
    explore_area(game, host, clock, controls, report, unit, radius, fonts);
}

fn sight_radius(game: &Game, unit: i16) -> i16 {
    let record = &game.units.records[unit as usize];
    let kind = record.kind();
    let nation = i16::from(record.owner_nation());
    let is_far_sighted_ship = matches!(
        kind,
        UnitKind::GALLEON | UnitKind::PRIVATEER | UnitKind::FRIGATE
    );
    let is_led_by_de_soto = has_father(&game.nations, nation, HERNANDO_DE_SOTO) && !is_ship(kind);
    let radius = if is_far_sighted_ship || is_led_by_de_soto {
        FAR_RADIUS
    } else {
        NEAR_RADIUS
    };
    if kind == UnitKind::SCOUTS {
        radius + 1
    } else {
        radius
    }
}

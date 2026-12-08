//! Where each of a colony's buildings is drawn on the colony screen.

use crate::building::{self, Building};
use crate::colony_facts::{has_building, BUILDING_COUNT};
use crate::construction::reset_building_sequence;
use crate::game::{Game, SITE_COUNT};
use crate::host::TickClock;
use crate::random::rand_range;
use crate::record::{field_position, table_byte};

const ROUTINE: &str = "make_building_table";

/// The fifteen places come in five kinds, by the size of the building that fits.
const SITE_KIND_BAND_COUNT: usize = 5;
/// The first place of each kind.
const FIRST_SITE_OF_KIND: [u8; SITE_KIND_BAND_COUNT] = [0, 7, 11, 13, 14];
const SITE_COUNT_OF_KIND: [u8; SITE_KIND_BAND_COUNT] = [7, 4, 2, 1, 1];

const NOTHING: i8 = -1;
const BUILDING_ALWAYS_DRAWN: i16 = 0;

fn signed_building_byte(game: &Game, building: i16, offset: usize) -> i8 {
    let position = field_position::<Building>(building, offset);
    table_byte(&game.buildings, position, ROUTINE) as i8
}

fn checked_index(number: i16, count: usize, what: &str) -> usize {
    assert!(
        (0..count as i16).contains(&number),
        "{ROUTINE} uses {what} {number}, and there are {count}"
    );
    number as usize
}

fn mark_site_kinds(game: &mut Game) {
    for kind in 0..SITE_KIND_BAND_COUNT {
        for place_in_band in 0..SITE_COUNT_OF_KIND[kind] {
            let site = FIRST_SITE_OF_KIND[kind] + place_in_band;
            game.site_kinds[usize::from(site)] = kind as u8;
        }
    }
}

/// Gives every line a place of its own kind, drawn at random among the places of that kind
/// still free.
fn shuffle_lines_over_sites(game: &mut Game) {
    for line in 0..SITE_COUNT {
        let kind = checked_index(
            i16::from(game.site_kinds[line]),
            SITE_KIND_BAND_COUNT,
            "kind of place",
        );
        let first_site = i16::from(FIRST_SITE_OF_KIND[kind]);
        let last_place_in_band = i16::from(SITE_COUNT_OF_KIND[kind]) - 1;
        loop {
            let drawn =
                rand_range(&mut game.random, 0, last_place_in_band).wrapping_add(first_site);
            let site = checked_index(drawn, SITE_COUNT, "place");
            if game.site_slots[site] < 0 {
                game.site_slots[site] = line as i8;
                break;
            }
        }
    }
}

/// The line each family of buildings uses: the lines of a kind in the order the families
/// first appear among the buildings.
fn lines_of_families(game: &Game) -> [i16; SITE_COUNT] {
    let mut lines_of_families = [i16::from(NOTHING); SITE_COUNT];
    let mut lines_used_of_kind = [0i16; SITE_KIND_BAND_COUNT];
    for building in 0..BUILDING_COUNT {
        let family = signed_building_byte(game, building, building::FAMILY_OFFSET);
        let line_of_family =
            &mut lines_of_families[checked_index(i16::from(family), SITE_COUNT, "family")];
        if *line_of_family >= 0 {
            continue;
        }
        let kind = signed_building_byte(game, building, building::KIND_OFFSET);
        let kind = checked_index(i16::from(kind), SITE_KIND_BAND_COUNT, "kind of building");
        *line_of_family = lines_used_of_kind[kind] + i16::from(FIRST_SITE_OF_KIND[kind]);
        lines_used_of_kind[kind] += 1;
    }
    lines_of_families
}

/// The original's `make_building_table`: lays out the colony screen for the current colony.
/// The places are shuffled within their kinds from the colony's own seed, so a colony looks
/// the same each time, and each building the colony has, and always the first building, is
/// put at the place its family drew. Of a family's buildings the last one the colony has is
/// the one drawn.
pub fn make_building_table(game: &mut Game, clock: &mut dyn TickClock) {
    reset_building_sequence(game, clock);
    game.site_slots = [NOTHING; SITE_COUNT];
    game.site_buildings = [NOTHING; SITE_COUNT];
    mark_site_kinds(game);
    shuffle_lines_over_sites(game);
    let lines_of_families = lines_of_families(game);
    for building in 0..BUILDING_COUNT {
        if has_building(game, building) == 0 && building != BUILDING_ALWAYS_DRAWN {
            continue;
        }
        let family = signed_building_byte(game, building, building::FAMILY_OFFSET);
        let line = lines_of_families[checked_index(i16::from(family), SITE_COUNT, "family")];
        let site = game.site_slots[checked_index(line, SITE_COUNT, "line")];
        game.site_buildings[checked_index(i16::from(site), SITE_COUNT, "place")] = building as i8;
    }
}

/// The original's `compute_colony_screen`: lays out the colony screen for the current
/// colony, as [`make_building_table`] does.
pub fn compute_colony_screen(game: &mut Game, clock: &mut dyn TickClock) {
    make_building_table(game, clock);
}

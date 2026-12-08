//! What the game counts for each tribe: its settlements, its people and how strong its
//! units are, in all and on each body of land.

use crate::arithmetic::plus;
use crate::combat_strength::get_combat;
use crate::current::set_village;
use crate::game::Game;
use crate::map_planes::land_region_at;
use crate::nation::EUROPEAN_NATION_COUNT;
use crate::regions::REGION_COUNT;
use crate::tribe::TRIBE_COUNT;
use crate::unit_facts::get_unit_region;

const ROUTINE: &str = "collect_indian_stats";

fn forget_what_was_counted(game: &mut Game, tribe: usize) {
    game.tribe_strengths[tribe] = 0;
    game.tribe_populations[tribe] = 0;
    game.tribe_settlement_counts[tribe] = 0;
    game.tribe_region_strengths[tribe] = [0; REGION_COUNT];
    game.regions.settlement_counts = [0; REGION_COUNT];
}

fn count_settlements(game: &mut Game, tribe: usize, tribe_nation: u8) {
    for settlement in 0..game.header.settlement_count() {
        set_village(game, settlement);
        let village = game.settlements[game.current.settlement_record];
        if village.owner() != tribe_nation {
            continue;
        }
        game.tribe_settlement_counts[tribe] = game.tribe_settlement_counts[tribe].wrapping_add(1);
        game.tribe_populations[tribe] = game.tribe_populations[tribe].wrapping_add(village.size());

        let (x, y) = (i16::from(village.x()), i16::from(village.y()));
        let region = land_region_at(game, x, y);
        assert!(
            region >= 0,
            "{ROUTINE} counts settlement {settlement} at ({x}, {y}), which is on no body of \
             land, in the byte before the table of settlements on each"
        );
        let settlements_there = &mut game.regions.settlement_counts[region as usize];
        *settlements_there = settlements_there.wrapping_add(1);
    }
}

fn count_strength(game: &mut Game, tribe: usize, tribe_nation: u8) {
    for unit in 0..game.header.unit_count() {
        if game.units.records[unit as usize].owner_nation() != tribe_nation {
            continue;
        }
        let strength = get_combat(game, unit, true);
        plus(&mut game.tribe_strengths[tribe], strength);
        let region = get_unit_region(game, unit);
        if region >= 0 {
            plus(
                &mut game.tribe_region_strengths[tribe][region as usize],
                strength,
            );
        }
    }
}

/// The original's `collect_indian_stats`: counts a tribe afresh: its settlements and the
/// people in them, and the attack strength of its units, in all and on each body of land.
/// A unit on no body of land counts in the total alone, and no strength is counted past
/// 255.
///
/// The count of settlements on each body of land, which belongs to no tribe, is started
/// afresh too, so it holds only the settlements of the tribe counted last.
///
/// Panics for a tribe that is not one of the eight, and for a settlement of the tribe on
/// no body of land, where the original writes outside its tables.
pub fn collect_indian_stats(game: &mut Game, tribe: i16) {
    assert!(
        (0..TRIBE_COUNT as i16).contains(&tribe),
        "{ROUTINE} counts tribe {tribe} of {TRIBE_COUNT}"
    );
    let tribe_nation = (tribe + i16::from(EUROPEAN_NATION_COUNT)) as u8;
    let tribe = tribe as usize;
    forget_what_was_counted(game, tribe);
    count_settlements(game, tribe, tribe_nation);
    count_strength(game, tribe, tribe_nation);
}

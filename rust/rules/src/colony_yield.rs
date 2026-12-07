//! What one of a colony's people makes at a job done in a building.

use crate::arithmetic::max_int_1018_b34f;
use crate::building::{self, Building};
use crate::colonist::{
    BLACKSMITH, CARPENTER, CONVERT, CRIMINAL, DISTILLER, FUR_TRADER, GUNSMITH, INDENTURED_SERVANT,
    PREACHER, STATESMAN, TOBACCONIST, WEAVER,
};
use crate::colony::Colony;
use crate::colony_facts::{
    best_building, building_level, building_of_job, colony_rebel, has_building,
};
use crate::colony_people::{get_job, get_specialty};
use crate::game::Game;
use crate::nation::{self, has_father, Nation, NationControl, EUROPEAN_NATION_COUNT};
use crate::nation_words::TribeWords;
use crate::record::{field_position, table_byte, Record};

const ROUTINE: &str = "compute_colonist_yield";

pub const NO_GOOD: i16 = -1;
const HAMMERS: i16 = 16;
const CROSSES: i16 = 17;
const BELLS: i16 = 18;

const LUMBER_MILL: i16 = 36;
const CATHEDRAL: i16 = 38;
const WILLIAM_PENN: i16 = 21;

const REBELS_ARE_UNANIMOUS: u8 = 0x02;
const REBELS_ARE_A_MAJORITY: u8 = 0x04;
const NATION_HALVES_UPKEPT_BUILDINGS_FLAG: u8 = 0x10;

/// How much one person makes in a turn, and of which good: one of the sixteen kinds of
/// cargo, hammers, crosses, bells, or [`NO_GOOD`] for a job done in no building.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColonistYield {
    pub amount: i16,
    pub good: i16,
}

/// The original's `compute_colonist_yield`: what one of the current colony's people makes
/// at the job they do, if it is done in a building, and 3 for an expert or 1 for anyone
/// else at any other job.
///
/// The original hands the good back only to a caller that asks for it; this one always
/// does.
pub fn compute_colonist_yield(game: &Game, colonist: i16) -> ColonistYield {
    let job = get_job(game, colonist);
    let specialty = get_specialty(game, colonist);
    let is_expert = specialty == job;
    let penalty = tory_penalty(game);
    let workshop = building_of_job(&game.building_of_job, job);
    let is_halved = is_output_halved(game, workshop);
    let rate = rate_of_specialty(specialty);
    let rate_after_penalty = rate.wrapping_add(penalty);

    let (good, made) = match job {
        CARPENTER => (HAMMERS, made_by_carpenter(game, is_expert, rate, penalty)),
        PREACHER => (CROSSES, made_by_preacher(game, is_expert, rate, penalty)),
        DISTILLER | TOBACCONIST | WEAVER | FUR_TRADER | BLACKSMITH | GUNSMITH => {
            let level = building_level(game, workshop);
            (job, made_in_workshop(level, is_expert, rate, penalty))
        }
        STATESMAN => (BELLS, doubled_for_expert(rate_after_penalty, is_expert)),
        _ => (NO_GOOD, made_outside_buildings(is_expert)),
    };
    let kept = if is_halved { made >> 1 } else { made };
    ColonistYield {
        amount: max_int_1018_b34f(0, kept),
        good,
    }
}

fn rate_of_specialty(specialty: i16) -> i16 {
    match specialty {
        CRIMINAL | CONVERT => 1,
        INDENTURED_SERVANT => 2,
        _ => 3,
    }
}

fn made_outside_buildings(is_expert: bool) -> i16 {
    if is_expert {
        3
    } else {
        1
    }
}

fn made_by_hand(is_expert: bool, rate: i16, penalty: i16) -> i16 {
    const MADE_BY_EXPERT: i16 = 6;

    let before_penalty = if is_expert { MADE_BY_EXPERT } else { rate };
    before_penalty.wrapping_add(penalty)
}

fn made_by_carpenter(game: &Game, is_expert: bool, rate: i16, penalty: i16) -> i16 {
    let made = made_by_hand(is_expert, rate, penalty);
    if has_building(game, LUMBER_MILL) != 0 {
        doubled(made)
    } else {
        made
    }
}

fn made_by_preacher(game: &Game, is_expert: bool, rate: i16, penalty: i16) -> i16 {
    let owner = i16::from(current_colony(game).nation());
    let mut made = made_by_hand(is_expert, rate, penalty);
    if has_building(game, CATHEDRAL) != 0 {
        made = doubled(made);
    }
    if has_father(&game.nations, owner, WILLIAM_PENN) {
        made = with_half_again(made);
    }
    made
}

/// `level` is how many buildings of the workshop's line stand in the colony.
fn made_in_workshop(level: i16, is_expert: bool, rate: i16, penalty: i16) -> i16 {
    let mut made = rate.wrapping_add(penalty);
    if level > 1 {
        made = made.wrapping_add(rate);
    }
    if level > 2 {
        made = with_half_again(made);
    }
    doubled_for_expert(made, is_expert)
}

fn doubled_for_expert(made: i16, is_expert: bool) -> i16 {
    if is_expert {
        doubled(made)
    } else {
        made
    }
}

fn doubled(amount: i16) -> i16 {
    amount.wrapping_mul(2)
}

fn with_half_again(amount: i16) -> i16 {
    amount.wrapping_add(amount >> 1)
}

fn current_colony(game: &Game) -> &Colony {
    &game.colonies[game.current.colony_record]
}

/// What the colony's Tories take from each worker, less one for each of the two marks of
/// rebel support the colony has. Only a nation led by a person has Tories to count.
fn tory_penalty(game: &Game) -> i16 {
    const DIVISOR_FOR_COMPUTER: i16 = 10;

    let colony = current_colony(game);
    let rebel_percent = colony_rebel(game);
    let owner = colony.nation();
    let is_led_by_a_person = owner < EUROPEAN_NATION_COUNT
        && game.nation_texts[usize::from(owner)].control() == NationControl::HUMAN;
    let (tories, divisor) = if is_led_by_a_person {
        let difficulty = i16::from(game.header.difficulty());
        (
            tories_among(colony.population(), rebel_percent),
            DIVISOR_FOR_COMPUTER.wrapping_sub(difficulty),
        )
    } else {
        (0, DIVISOR_FOR_COMPUTER)
    };
    assert!(
        divisor != 0,
        "{ROUTINE} divides by zero at difficulty {}",
        game.header.difficulty()
    );

    let mut penalty = tories.wrapping_div(divisor).wrapping_neg();
    if colony.status() & REBELS_ARE_A_MAJORITY != 0 {
        penalty = penalty.wrapping_add(1);
    }
    if colony.status() & REBELS_ARE_UNANIMOUS != 0 {
        penalty = penalty.wrapping_add(1);
    }
    penalty
}

/// The people who do not back independence, rounded to the nearest person.
fn tories_among(population: i8, rebel_percent: i16) -> i16 {
    const WHOLE: i16 = 100;
    const HALF_A_PERSON: i16 = 50;

    let tory_percent = WHOLE.wrapping_sub(rebel_percent);
    i16::from(population)
        .wrapping_mul(tory_percent)
        .wrapping_add(HALF_A_PERSON)
        .wrapping_div(WHOLE)
}

/// Whether the best building of the workshop's line that stands in the colony costs upkeep
/// and the colony's nation is marked as halving what such buildings make.
fn is_output_halved(game: &Game, workshop: i16) -> bool {
    let best_standing = best_building(game, workshop);
    if upkeep_of(game, best_standing) <= 0 {
        return false;
    }
    let owner = i16::from(current_colony(game).nation());
    let flags_position = field_position::<Nation>(owner, nation::FLAGS_OFFSET);
    table_byte(&game.nations, flags_position, ROUTINE) & NATION_HALVES_UPKEPT_BUILDINGS_FLAG != 0
}

fn upkeep_of(game: &Game, building_number: i16) -> i8 {
    let position = field_position::<Building>(building_number, building::UPKEEP_OFFSET);
    if position >= 0 {
        return table_byte(&game.buildings, position, ROUTINE) as i8;
    }
    // BUG(1995) B27: with no building of the line standing, or a job done in no building,
    // the upkeep is read from the record before the first building. The table of the
    // tribes' words ends where the buildings' begins, so that byte is one of its last.
    let tribe_words_bytes = (game.tribe_words.len() * TribeWords::BYTE_COUNT) as i32;
    table_byte(&game.tribe_words, tribe_words_bytes + position, ROUTINE) as i8
}

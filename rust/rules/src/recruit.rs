//! Which colonist next appears on a European power's docks.

use crate::colonist::{
    any_spec, CARPENTER, COLONIST, COLONIST_FROM_DOCKS, CRIMINAL, DRAGOON, INDENTURED_SERVANT,
};
use crate::game::Game;
use crate::nation::{self, has_father, is_played_by_a_person, Nation};
use crate::random::{crc, rand_range};
use crate::record::{field_position, table_byte, table_byte_mut};

const ROUTINE: &str = "fill_docks";

const FARMER: i16 = 0;
const SUGAR_PLANTER: i16 = 1;
const TOBACCO_PLANTER: i16 = 2;
const COTTON_PLANTER: i16 = 3;
const FUR_TRAPPER: i16 = 4;
const LUMBERJACK: i16 = 5;
const ORE_MINER: i16 = 6;
const FISHERMAN: i16 = 8;
const TEACHER: i16 = 18;
const SCOUT: i16 = 22;

const WILLIAM_BREWSTER: i16 = 20;
const DOCKS_PLACE_COUNT: i32 = 3;
const DIFFICULTY_OF_A_COMPUTER_POWER: i16 = 1;
const CRIMINAL_ROLL_SIDES: i16 = 15;
const SERVANT_ROLL_SIDES: i16 = 10;
const COLONIST_ROLL_SIDES: i16 = 8;
const GENERATOR_TAPS: i16 = 0x14;
const DRAW_MASK: i16 = 0x1f;
const MOST_DRAWS: i16 = 100;

fn docks_position(game: &Game, place: i32) -> i32 {
    field_position::<Nation>(game.current.nation, nation::DOCKS_OFFSET) + place
}

fn specialties_on_docks(game: &Game) -> impl Iterator<Item = i16> + '_ {
    (0..DOCKS_PLACE_COUNT).map(|place| {
        i16::from(table_byte(
            &game.nations,
            docks_position(game, place),
            ROUTINE,
        ))
    })
}

/// Steps the current power's generator and gives the next speciality below an indentured
/// servant that it draws.
fn draw_from_pool(game: &mut Game) -> i16 {
    let current_nation = game.current.nation;
    let generator_position =
        field_position::<Nation>(current_nation, nation::RECRUIT_GENERATOR_OFFSET);
    let shift_position = field_position::<Nation>(current_nation, nation::RECRUIT_SHIFT_OFFSET);
    let shift = i16::from(table_byte(&game.nations, shift_position, ROUTINE));
    loop {
        let generator = table_byte_mut(&mut game.nations, generator_position, ROUTINE);
        *generator = crc(i16::from(*generator), GENERATOR_TAPS) as u8;
        let drawn = i16::from(*generator).wrapping_add(shift) & DRAW_MASK;
        if drawn < INDENTURED_SERVANT {
            return drawn;
        }
    }
}

/// Some specialities never come from the pool; a draw of one becomes another.
fn specialty_given_for(drawn: i16) -> i16 {
    match drawn {
        TEACHER | DRAGOON => CARPENTER,
        COLONIST => SCOUT,
        SUGAR_PLANTER => FISHERMAN,
        TOBACCO_PLANTER => LUMBERJACK,
        COTTON_PLANTER => FARMER,
        FUR_TRAPPER => ORE_MINER,
        other => other,
    }
}

/// A speciality from the pool that is not already on the docks. When all three people on
/// the docks are trained the answer is a plain colonist, and after a hundred draws the last
/// one is taken whether it is on the docks or not.
fn recruit_from_pool(game: &mut Game) -> i16 {
    let mut draws: i16 = 0;
    loop {
        let is_anyone_untrained = specialties_on_docks(game).any(|specialty| !any_spec(specialty));
        if !is_anyone_untrained {
            return COLONIST_FROM_DOCKS;
        }
        let specialty = specialty_given_for(draw_from_pool(game));
        draws = draws.wrapping_add(1);
        let is_on_docks = specialties_on_docks(game).any(|waiting| waiting == specialty);
        if draws > MOST_DRAWS || !is_on_docks {
            return specialty;
        }
    }
}

/// The original's `fill_docks`: the speciality of the colonist who next appears on the
/// current European power's docks. With `is_from_pool` it is drawn from the power's pool of
/// trained people; otherwise three rolls, likelier to succeed the harder the game, can first
/// make it a criminal, an indentured servant or a plain colonist. William Brewster turns
/// the first two into plain colonists.
pub fn fill_docks(game: &mut Game, is_from_pool: bool) -> u8 {
    if is_from_pool {
        return recruit_from_pool(game) as u8;
    }
    let current_nation = game.current.nation;
    let difficulty = if is_played_by_a_person(&game.nation_texts, current_nation, ROUTINE) {
        i16::from(game.header.difficulty())
    } else {
        DIFFICULTY_OF_A_COMPUTER_POWER
    };
    let highest_roll_that_succeeds = (difficulty + 3) >> 1;
    let unless_brewster_forbids = |game: &Game, specialty: i16| {
        if has_father(&game.nations, current_nation, WILLIAM_BREWSTER) {
            COLONIST_FROM_DOCKS
        } else {
            specialty
        }
    };
    let specialty = if rand_range(&mut game.random, 1, CRIMINAL_ROLL_SIDES)
        <= highest_roll_that_succeeds
    {
        unless_brewster_forbids(game, CRIMINAL)
    } else if rand_range(&mut game.random, 1, SERVANT_ROLL_SIDES) <= highest_roll_that_succeeds {
        unless_brewster_forbids(game, INDENTURED_SERVANT)
    } else if rand_range(&mut game.random, 1, COLONIST_ROLL_SIDES) <= highest_roll_that_succeeds {
        COLONIST_FROM_DOCKS
    } else {
        recruit_from_pool(game)
    };
    specialty as u8
}

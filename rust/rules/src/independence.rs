//! How many liberty bells a nation needs for its next founding father, and what declaring
//! independence sets up.

use crate::game::Game;
use crate::nation::{is_played_by_a_person, Nation, FATHER_COUNT_OFFSET};
use crate::record::{field_position, table_byte};

const PLAYER_BASE: i16 = 6;
const PLAYER_STEP_PER_DIFFICULTY: i16 = 2;
const COMPUTER_BASE: i16 = 14;
const EIGHTS_SHIFT: u32 = 3;
/// From each of these years on the bells needed are half as many again.
const YEARS_THAT_RAISE_THE_NEED: [i16; 4] = [1600, 1650, 1700, 1750];
const BELLS_PER_DIFFICULTY_AFTER_INDEPENDENCE: i16 = 1500;
const BELLS_AFTER_INDEPENDENCE: i16 = 2000;

/// The original's `freedom_level`: the liberty bells a nation needs for its next founding
/// father. They grow with the fathers it has and with the years; a person's nation needs
/// more on a harder level and a computer's fewer; a nation with no father yet needs half.
/// Once independence is declared the number depends on the level of difficulty alone.
///
/// Every step is kept in 16 bits.
pub fn freedom_level(game: &Game, nation: i16) -> i16 {
    const ROUTINE: &str = "freedom_level";

    let difficulty = i16::from(game.header.difficulty());
    let base = if is_played_by_a_person(&game.nation_texts, nation, ROUTINE) {
        difficulty * PLAYER_STEP_PER_DIFFICULTY + PLAYER_BASE
    } else {
        COMPUTER_BASE - difficulty
    };
    let mut bells_per_father = base << EIGHTS_SHIFT;
    for year in YEARS_THAT_RAISE_THE_NEED {
        if game.header.year() >= year {
            bells_per_father = bells_per_father.wrapping_add(bells_per_father >> 1);
        }
    }
    let father_count_position = field_position::<Nation>(nation, FATHER_COUNT_OFFSET);
    let father_count = i16::from(table_byte(&game.nations, father_count_position, ROUTINE));
    let bells_for_next_father = (father_count + 1)
        .wrapping_mul(bells_per_father)
        .wrapping_add(1);
    if game.header.is_independence_declared() {
        return difficulty
            .wrapping_mul(BELLS_PER_DIFFICULTY_AFTER_INDEPENDENCE)
            .wrapping_add(BELLS_AFTER_INDEPENDENCE);
    }
    if father_count == 0 {
        bells_for_next_father >> 1
    } else {
        bells_for_next_father
    }
}

const COLOUR_OF_THE_CROWN: u8 = 14;

/// The original's `revolution_setup`: gives the mother country the colour its forces are
/// drawn in during the war of independence.
pub fn revolution_setup(game: &mut Game) {
    let mother_country = game.header.mother_country();
    assert!(
        (0..game.nation_colours.len() as i16).contains(&mother_country),
        "revolution_setup colours nation {mother_country} of a table that holds {}",
        game.nation_colours.len()
    );
    game.nation_colours[mother_country as usize] = COLOUR_OF_THE_CROWN;
}

const FIRST_COLOUR_OF_THE_POWERS: u8 = 10;

/// The original's `anti_revolution`: gives the four European powers back the colours they
/// are drawn in outside a war of independence.
pub fn anti_revolution(game: &mut Game) {
    for (nation, colour) in game.nation_colours.iter_mut().enumerate() {
        *colour = FIRST_COLOUR_OF_THE_POWERS + nation as u8;
    }
}

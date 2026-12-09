//! The founding fathers a nation can still be offered.

use crate::calendar::century;
use crate::game::Game;
use crate::nation::{has_father, Nation, FATHER_COUNT_OFFSET};
use crate::record::{field_position, table_byte, Record};

pub const FATHER_RECORD_BYTES: usize = 6;
pub const FATHER_COUNT: usize = 25;

pub const NAME_OFFSET: usize = 0;
pub const CATEGORY_OFFSET: usize = 2;
/// One byte for each century of the game: how likely the father is to be offered in it.
pub const WEIGHTS_OFFSET: usize = 3;
/// How many centuries the game's weights are given for.
pub const CENTURY_COUNT: usize = 3;

/// What the game's files say of a founding father.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Father(pub [u8; FATHER_RECORD_BYTES]);

impl Record for Father {
    const BYTE_COUNT: usize = FATHER_RECORD_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl Father {
    pub const BLANK: Father = Father([0; FATHER_RECORD_BYTES]);

    fn category(&self) -> u8 {
        self.0[CATEGORY_OFFSET]
    }

    fn weight_in_century(&self, century: i16) -> u8 {
        self.0[WEIGHTS_OFFSET + century as usize]
    }
}

pub type FatherTable = [Father; FATHER_COUNT];

/// The original's `avail_of_father`: how many founding fathers of a category a nation does
/// not have yet and can be offered in the present century. Only the low byte of the
/// category is compared.
pub fn avail_of_father(game: &Game, nation: i16, category: i16) -> i16 {
    let present_century = century(game);
    let available_fathers = game.fathers.iter().zip(0i16..).filter(|(father, number)| {
        !has_father(&game.nations, nation, *number)
            && father.category() == category as u8
            && father.weight_in_century(present_century) != 0
    });
    available_fathers.count() as i16
}

const CATEGORY_COUNT: i16 = 5;
const NO_CATEGORY_LEFT: i16 = 5;

/// The original's `best_freedom`: the category with the most founding fathers a nation can
/// still be offered, the last of those that tie; 5 when the nation has every father.
pub fn best_freedom(game: &Game, nation: i16) -> i16 {
    let position = field_position::<Nation>(nation, FATHER_COUNT_OFFSET);
    let fathers_joined = table_byte(&game.nations, position, "best_freedom");
    if usize::from(fathers_joined) >= FATHER_COUNT {
        return NO_CATEGORY_LEFT;
    }
    (0..CATEGORY_COUNT)
        .max_by_key(|category| avail_of_father(game, nation, *category))
        .expect("there are categories")
}

/// The original's `count_fathers_owned`: how many founding fathers of a category a nation
/// has. Only the low byte of the category is compared.
pub fn count_fathers_owned(game: &Game, nation: i16, category: i16) -> i16 {
    let owned_fathers = game.fathers.iter().zip(0i16..).filter(|(father, number)| {
        has_father(&game.nations, nation, *number) && father.category() == category as u8
    });
    owned_fathers.count() as i16
}

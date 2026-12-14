//! The word the game's texts use for a European power or a native tribe.
//!
//! A word is the number of a stored text, as `text::strings` takes it.

use crate::game::Game;
use crate::nation::EUROPEAN_NATION_COUNT;
use crate::record::{field_position, table_i16, Record};
use crate::tribe::TRIBE_COUNT;

pub const TRIBE_WORDS_RECORD_BYTES: usize = 6;

const TRIBE_PLURAL_NOUN_OFFSET: usize = 0;
const TRIBE_ADJECTIVE_OFFSET: usize = 2;
/// The three words of a tribe, in the order the game's files list them.
pub const TRIBE_WORD_OFFSETS: [usize; 3] = [TRIBE_PLURAL_NOUN_OFFSET, TRIBE_ADJECTIVE_OFFSET, 4];

/// The words for one tribe: its plural noun, its adjective and its kind of treasure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TribeWords(pub [u8; TRIBE_WORDS_RECORD_BYTES]);

impl Record for TribeWords {
    const BYTE_COUNT: usize = TRIBE_WORDS_RECORD_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl TribeWords {
    pub const BLANK: TribeWords = TribeWords([0; TRIBE_WORDS_RECORD_BYTES]);

    /// The word for things of the tribe's, "Inca" and so on.
    pub fn adjective(&self) -> i16 {
        i16::from_le_bytes([
            self.0[TRIBE_ADJECTIVE_OFFSET],
            self.0[TRIBE_ADJECTIVE_OFFSET + 1],
        ])
    }
}

pub type TribeWordsTable = [TribeWords; TRIBE_COUNT];

/// The adjective for each European power, "English" and so on.
pub type NationAdjectives = [i16; EUROPEAN_NATION_COUNT as usize];

pub const MISC_WORD_COUNT: usize = 221;

/// The words the game's files list under no other heading, in the files' order.
pub type MiscWords = [i16; MISC_WORD_COUNT];

const MISC_REBEL: usize = 69;
const MISC_TORY: usize = 70;
const MISC_REBELS: usize = 86;
const MISC_TORIES: usize = 87;

/// Which of each side's words one of the two routines gives.
struct WordForm {
    routine: &'static str,
    tribe_word_offset: usize,
    player_after_independence: usize,
    mother_country_after_independence: usize,
}

const PLURAL_NOUN: WordForm = WordForm {
    routine: "get_name",
    tribe_word_offset: TRIBE_PLURAL_NOUN_OFFSET,
    player_after_independence: MISC_REBELS,
    mother_country_after_independence: MISC_TORIES,
};

const ADJECTIVE: WordForm = WordForm {
    routine: "get_adjective",
    tribe_word_offset: TRIBE_ADJECTIVE_OFFSET,
    player_after_independence: MISC_REBEL,
    mother_country_after_independence: MISC_TORY,
};

/// The original's `get_name`: the word for the people of a nation: a tribe's plural noun,
/// "Rebels" and "Tories" for the two sides once independence is declared, and for any other
/// European power its adjective, which is the only word the game has for one.
pub fn get_name(game: &Game, nation: i16) -> i16 {
    word_for_nation(game, nation, &PLURAL_NOUN)
}

/// The original's `get_adjective`: the adjective for a nation: a tribe's own, "Rebel" and
/// "Tory" for the two sides once independence is declared, and otherwise a European power's.
pub fn get_adjective(game: &Game, nation: i16) -> i16 {
    word_for_nation(game, nation, &ADJECTIVE)
}

fn word_for_nation(game: &Game, nation: i16, form: &WordForm) -> i16 {
    if nation >= i16::from(EUROPEAN_NATION_COUNT) {
        return tribe_word(game, nation, form.tribe_word_offset, form.routine);
    }
    if game.header.is_independence_declared() {
        if game.header.player_nation() == nation {
            return game.misc_words[form.player_after_independence];
        }
        if game.header.mother_country() == nation {
            return game.misc_words[form.mother_country_after_independence];
        }
    }
    european_adjective(game, nation, form.routine)
}

/// The original's `get_true_adjective`: the adjective a nation had from the start, whatever
/// the war of independence has since made of it.
pub fn get_true_adjective(game: &Game, nation: i16) -> i16 {
    const ROUTINE: &str = "get_true_adjective";

    if nation >= i16::from(EUROPEAN_NATION_COUNT) {
        return tribe_word(game, nation, TRIBE_ADJECTIVE_OFFSET, ROUTINE);
    }
    european_adjective(game, nation, ROUTINE)
}

/// The original's `get_true_name`: the word for the people of a nation as it was from the
/// start: a tribe's plural noun, and a European power's adjective.
pub fn get_true_name(game: &Game, nation: i16) -> i16 {
    const ROUTINE: &str = "get_true_name";

    if nation >= i16::from(EUROPEAN_NATION_COUNT) {
        return tribe_word(game, nation, TRIBE_PLURAL_NOUN_OFFSET, ROUTINE);
    }
    european_adjective(game, nation, ROUTINE)
}

fn tribe_word(game: &Game, nation: i16, word_offset: usize, routine: &str) -> i16 {
    let tribe = nation - i16::from(EUROPEAN_NATION_COUNT);
    let position = field_position::<TribeWords>(tribe, word_offset);
    table_i16(&game.tribe_words, position, routine)
}

/// Panics, naming `routine`, for a negative nation: the original would read whatever lies
/// before the adjectives there, and no routine has been shown to ask for one.
fn european_adjective(game: &Game, nation: i16, routine: &str) -> i16 {
    assert!(
        nation >= 0,
        "{routine} reads adjective {nation} of a table that holds {}",
        game.nation_adjectives.len()
    );
    game.nation_adjectives[nation as usize]
}

/// The original's `get_america_name`: the name a European power gives its land in the New
/// World. Once independence is declared the mother country goes by the player's.
///
/// Panics for a nation that is no European power, whose name the original would read from
/// beside the table.
pub fn get_america_name(game: &Game, nation: i16) -> &[u8] {
    let named_nation =
        if game.header.is_independence_declared() && game.header.mother_country() == nation {
            game.header.player_nation()
        } else {
            nation
        };
    assert!(
        (0..i16::from(EUROPEAN_NATION_COUNT)).contains(&named_nation),
        "get_america_name reads the land of nation {named_nation} in a table that holds \
         {EUROPEAN_NATION_COUNT}"
    );
    game.nation_texts[named_nation as usize].country()
}

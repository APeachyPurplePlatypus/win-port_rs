//! The pictures the window about the game spells its credits with.

use crate::drawing::Sprite;
use crate::host::Drawing;

const LOGO_PICTURE: i16 = 1000;
const FIRST_LETTER_PICTURE: i16 = 2000;
const LETTERS_LOADED: i16 = 26;

/// How many letter pictures the window about the game holds.
pub const LETTER_COUNT: usize = 21;

/// The pictures the window about the game holds for its credits.
#[derive(Debug, PartialEq)]
pub struct AboutPictures {
    pub logo: Sprite,
    pub letters: [Sprite; LETTER_COUNT],
}

impl AboutPictures {
    /// The pictures as they are before they are loaded.
    pub const EMPTY: AboutPictures = AboutPictures {
        logo: Sprite::EMPTY,
        letters: [Sprite::EMPTY; LETTER_COUNT],
    };
}

/// The original's `init_letter_sprites`: loads the logo and the letter pictures of the
/// window about the game.
pub fn init_letter_sprites(host: &mut impl Drawing, pictures: &mut AboutPictures) {
    host.init_sprite(&mut pictures.logo, LOGO_PICTURE);
    for letter in 0..LETTERS_LOADED {
        let number = FIRST_LETTER_PICTURE + letter;
        match pictures.letters.get_mut(letter as usize) {
            Some(picture) => host.init_sprite(picture, number),
            None => load_letter_past_the_window(host, number),
        }
    }
}

// BUG(1995) B98: the original loads five letters more than the window holds, over what follows.
fn load_letter_past_the_window(host: &mut impl Drawing, number: i16) {
    let mut picture = Sprite::EMPTY;
    host.init_sprite(&mut picture, number);
    assert!(
        picture.handle == 0,
        "`init_letter_sprites` loads picture {number} past the window's {LETTER_COUNT} letters"
    );
}

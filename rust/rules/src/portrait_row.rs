//! Where each of the current colony's people stands in the colony screen's row of portraits.

use crate::arithmetic::max_int_1010_e632;
use crate::drawing::sprite_width_1010_e60f;
use crate::game::Game;
use crate::icon::get_icon;

/// The picture shown at half its width in the row.
const HALF_WIDTH_PICTURE: i16 = 0x5a;
/// Where the first portrait starts.
const ROW_START: i16 = 1;
/// The space between the colony's own people and the colonists on its square.
const GAP_AFTER_COLONY_PEOPLE: i16 = 8;
const NARROWEST_PORTRAIT: i16 = 1;

/// How far a portrait reaches before the next one starts, before any squeezing.
fn portrait_step(game: &Game, picture: i16) -> i16 {
    let sprite = usize::try_from(picture)
        .ok()
        .and_then(|picture| game.icon_sprites.get(picture))
        .unwrap_or_else(|| panic!("WhichColonist reads the width of picture {picture}"));
    let width = sprite_width_1010_e60f(sprite);
    let shown_width = if picture == HALF_WIDTH_PICTURE {
        width / 2
    } else {
        width
    };
    shown_width.wrapping_add(i16::from(game.portrait_gap))
}

/// The original's `WhichColonist`: which of the current colony's people, those inside and
/// then those on its square, has the portrait under the position `across`; the last of them
/// when the position is past every portrait. A portrait narrower than the narrowest is drawn
/// at the narrowest, and the room that takes is won back from the wider portraits after it.
pub fn which_colonist(game: &Game, across: i16) -> i16 {
    let population = i16::from(game.colonies[game.current.colony_record].population());
    let people_count = population.wrapping_add(game.colony_square_colonists);
    let mut portrait_end = ROW_START;
    let mut room_owed: i16 = 0;
    for person in 0..people_count {
        let step = portrait_step(game, get_icon(game, person));
        if step < NARROWEST_PORTRAIT {
            room_owed = room_owed.wrapping_add(NARROWEST_PORTRAIT.wrapping_sub(step));
        }
        let mut width = max_int_1010_e632(NARROWEST_PORTRAIT, step);
        if room_owed > 0 {
            let room_won_back = room_owed.min(width - NARROWEST_PORTRAIT);
            width -= room_won_back;
            room_owed -= room_won_back;
        }
        portrait_end = portrait_end.wrapping_add(width);
        if person == population.wrapping_sub(1) {
            portrait_end = portrait_end.wrapping_add(GAP_AFTER_COLONY_PEOPLE);
        }
        if across < portrait_end {
            return person;
        }
    }
    people_count.wrapping_sub(1)
}

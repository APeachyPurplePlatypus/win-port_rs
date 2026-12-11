//! One tick of the opening: each of its parts drawn in turn, then taken away again.

use crate::game::Game;
use crate::host::{CdPlayer, Drawing, SoundPlayer, TickClock, WindowSystem};
use crate::opening::{
    opening_do_pan, opening_un_do_ship, Opening, LAST_SCENE, SET, TITLE_SCREEN_SCENE,
};
use crate::opening_credits::{opening_do_credits, opening_un_do_credits};
use crate::opening_monsters::{opening_do_monsters, opening_un_do_monsters};
use crate::opening_ship::opening_do_ship;

/// The original's `Opening_TimerProc`: one tick of the opening, if there is one. Until the
/// title screen is up, the creatures, the ship and the credit due are drawn on the scene,
/// the scene is shown and scrolled on, and all three are taken away again; a skip asked
/// for then puts the title screen up at once. Once the title screen is up, the tick only
/// waits for its time to run out.
pub fn opening_timer_proc(
    game: &mut Game,
    opening: Option<&mut Opening>,
    host: &mut (impl Drawing + WindowSystem + CdPlayer + SoundPlayer),
    clock: &mut impl TickClock,
) {
    let Some(opening) = opening else {
        return;
    };
    if opening.state != LAST_SCENE {
        opening_do_monsters(opening, host);
    }
    opening_do_ship(game, opening, host, clock);
    if opening.state == LAST_SCENE {
        return;
    }
    opening_do_credits(opening, host);
    opening_do_pan(opening, host);
    opening_un_do_ship(opening, host);
    opening_un_do_monsters(opening, host);
    opening_un_do_credits(opening, host);
    if opening.skip == SET {
        opening.state = TITLE_SCREEN_SCENE;
        opening_do_ship(game, opening, host, clock);
    }
}

//! The colony screen's ground under a building site that has nothing built on it.

use crate::current::set_colony;
use crate::drawing::{Port, Sprite};
use crate::game::Game;
use crate::host::Drawing;
use crate::screen_area::Rect;
use crate::screen_windows::ColonyWindow;

const ROUTINE: &str = "ColonyWin_DrawATree";
/// The program's picture of the ground for each kind of site, counted from
/// `FIRST_GROUND_PICTURE`; nought is a kind with no ground drawn.
const SITE_GROUNDS: [i16; 5] = [0x2d, 0x2c, 0x2b, 0, 0x2e];
const NO_GROUND: i16 = 0;
const FIRST_GROUND_PICTURE: i16 = 0x15e;

/// The original's `ColonyWin_DrawATree`: draws the ground of a kind of site at a place in
/// the colony window, unless the kind has none.
#[allow(clippy::too_many_arguments)]
pub fn colony_win_draw_a_tree(
    game: &mut Game,
    drawing: &mut impl Drawing,
    window_port: &Port,
    frame: &Rect,
    window: &ColonyWindow,
    x: i16,
    y: i16,
    kind: i16,
) {
    set_colony(game, window.colony);
    let ground = site_ground(kind);
    let mut picture = Sprite::EMPTY;
    if ground != NO_GROUND {
        drawing.init_sprite(&mut picture, ground.wrapping_add(FIRST_GROUND_PICTURE));
        let left = frame.left.wrapping_add(x);
        let top = frame.top.wrapping_add(y);
        drawing.draw_sprite(&picture, window_port, left, top);
    }
    drawing.dispose_sprite(&mut picture);
}

fn site_ground(kind: i16) -> i16 {
    usize::try_from(kind)
        .ok()
        .and_then(|kind| SITE_GROUNDS.get(kind))
        .copied()
        .unwrap_or_else(|| {
            panic!(
                "{ROUTINE} reads the ground of site kind {kind} of {}",
                SITE_GROUNDS.len()
            )
        })
}

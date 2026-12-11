//! Giving up the memory the game holds when it ends.

use crate::game::Game;
use crate::map_planes::MapPlanes;
use crate::text::strings_shutdown;

/// The original's `clean_up`: gives up the four planes of the map, the seam block and the
/// pool of texts.
pub fn clean_up(game: &mut Game) {
    // The original keeps the last plane's handle and clears the first plane's in its place;
    // the port keeps no handles, so that slip has nothing to act on.
    game.map = MapPlanes::empty();
    game.seam_block = None;
    strings_shutdown(&mut game.text_pool);
}

//! The commands of the game's menus that are switched off and on together.

use crate::host::WindowSystem;
use crate::window_object::Menu;
use crate::window_system::msenable_item_1008_cec2;

const FIRST_FROZEN_COMMAND: u32 = 0x190;
const LAST_FROZEN_COMMAND: u32 = 0x1a0;

/// The original's `FreezeMenus`: greys commands 400 to 416 of the game's menus.
pub fn freeze_menus(system: &mut impl WindowSystem, menu_owner: &Menu) {
    for command in FIRST_FROZEN_COMMAND..=LAST_FROZEN_COMMAND {
        msenable_item_1008_cec2(system, menu_owner, command, 0);
    }
}

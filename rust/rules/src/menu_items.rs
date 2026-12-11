//! The commands of the game's menus that are switched off and on together, and the cheat
//! menu, which is added and taken away.

use crate::game::Game;
use crate::host::WindowSystem;
use crate::window_object::{menu_insert_1048_e260, menu_insert_auto, win_redraw_menu_bar, Menu};
use crate::window_ref::EventWindow;
use crate::window_system::{msdelete_menu_item_1048_e2bb, msenable_item_1008_cec2};

const FIRST_FROZEN_COMMAND: u32 = 0x190;
const LAST_FROZEN_COMMAND: u32 = 0x1a0;

/// The original's `FreezeMenus`: greys commands 400 to 416 of the game's menus.
pub fn freeze_menus(system: &mut impl WindowSystem, menu_owner: &Menu) {
    for command in FIRST_FROZEN_COMMAND..=LAST_FROZEN_COMMAND {
        msenable_item_1008_cec2(system, menu_owner, command, 0);
    }
}

const CHEAT_MENU_TITLE: &[u8] = b"Cheat";
/// Where the cheat menu stands on the menu bar.
pub const CHEAT_MENU_POSITION: i16 = 7;
const END_OF_MENU_BAR: i16 = -1;
/// The item that stands for a whole menu.
pub const WHOLE_MENU: i16 = -1;
const FIRST_CHEAT_COMMAND: u16 = 0x320;
const CHEAT_COMMANDS: [&[u8]; 11] = [
    b"Create Unit",
    b"Debug Info Flags",
    b"Reveal Map",
    b"Set Human Player",
    b"Kill Indians",
    b"Advance Revolution Status",
    b"Sound Test",
    b"Memory Check",
    b"Show Strategy",
    b"Show Colony Sites",
    b"Test Routine",
];

/// The original's `StartCheat`: adds the cheat menu and its commands to the menu bar when
/// the game does not have it, takes it away when the game does, and draws the bar again.
pub fn start_cheat(
    game: &mut Game,
    system: &mut impl WindowSystem,
    menu_owner: &Menu,
    main_event_window: &EventWindow,
) {
    if game.header.is_cheat_menu_shown() {
        msdelete_menu_item_1048_e2bb(system, menu_owner, CHEAT_MENU_POSITION, WHOLE_MENU);
    } else {
        menu_insert_auto(
            system,
            menu_owner,
            END_OF_MENU_BAR,
            END_OF_MENU_BAR,
            CHEAT_MENU_TITLE,
        );
        for (item, (name, command)) in (1..).zip(CHEAT_COMMANDS.iter().zip(FIRST_CHEAT_COMMAND..)) {
            menu_insert_1048_e260(system, menu_owner, CHEAT_MENU_POSITION, item, name, command);
        }
    }
    win_redraw_menu_bar(system, &game.main_window, main_event_window);
    game.header.toggle_cheat_menu();
}

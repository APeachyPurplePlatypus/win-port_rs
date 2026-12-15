//! The window about the game, as the game's menu opens it.

use crate::about_credits::about_win_do_credits;
use crate::about_window_making::{about_win_ctor, about_win_dtor};
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, TickClock, WindowSystem};
use crate::system_object_copies::{resource_file_ctor_1060_8409, resource_file_dtor_1060_8452};
use crate::system_objects::ResourceFile;
use crate::window_ref::WindowRef;

/// The file of resources the credits' pictures are loaded from.
const CREDITS_RESOURCES: &[u8] = b"coldata5.dll";
/// The pictures of the credits are drawn at their own size.
const UNSCALED: (i16, i16) = (1, 1);

/// The original's `AboutBox`: makes the window about the game, opens the file of resources
/// the credits' pictures come from, and runs the credits with pictures drawn at their own
/// size. Then it shows the menu bar again, puts the size pictures are drawn at back, closes
/// the file and lets go of the window.
pub fn about_box(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + TickClock + Resources),
    controls: &Controls,
) {
    let mut about = about_win_ctor(game, host, WindowRef::ON_THE_STACK);
    let mut credits_resources = ResourceFile::default();
    resource_file_ctor_1060_8409(host, &mut credits_resources, CREDITS_RESOURCES);
    let (numerator, denominator) = host.sprite_scale();
    host.set_sprite_scale(UNSCALED.0, UNSCALED.1);
    about_win_do_credits(game, host, controls, &mut about);
    host.show_menu_bar();
    host.set_sprite_scale(numerator, denominator);
    resource_file_dtor_1060_8452(host, &credits_resources);
    about_win_dtor(host, &mut about);
}

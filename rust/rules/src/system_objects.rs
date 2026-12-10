//! Making and letting go of the objects that hold something the system made for the game:
//! fonts, mouse pointers, menus and files of resources.

use crate::drawing::Font;
use crate::host::{Resources, WindowSystem};
use crate::window_object::{Cursor, Menu};

const NO_HANDLE: i16 = 0;
const NO_CURSOR_ID: i16 = -1;

/// The original's `Font_ctor_1008_d478`: makes a font object that holds no font yet. Its
/// height is left as it was.
pub fn font_ctor_1008_d478(font: &mut Font) {
    font.handle = NO_HANDLE;
}

/// The original's `Font_ctor_1008_d9c4`: makes a font object that holds a font of one of
/// the game's kinds at a height, and the height of its letters.
pub fn font_ctor_1008_d9c4(
    system: &mut impl WindowSystem,
    font: &mut Font,
    kind: i16,
    height: i16,
) {
    font.handle = system.type_font(kind, height);
    font.height = system.text_height(font.handle);
}

/// The original's `game_font_set_1008_cfe5`: lets go of the font the object holds, if it
/// holds one, and makes it hold a font of a kind and height instead.
pub fn game_font_set_1008_cfe5(
    system: &mut impl WindowSystem,
    font: &mut Font,
    kind: i16,
    height: i16,
) {
    font_dtor_1008_d4b5(system, font);
    font_ctor_1008_d9c4(system, font, kind, height);
}

/// The original's `Font_dtor_1008_d4b5`: lets go of the font the object holds, if it holds
/// one.
pub fn font_dtor_1008_d4b5(system: &mut impl WindowSystem, font: &Font) {
    if font.handle != NO_HANDLE {
        system.release_font(font.handle);
    }
}

/// The original's `CursorClass_ctor`: makes a pointer object that holds no pointer.
pub fn cursor_class_ctor(cursor: &mut Cursor) {
    cursor.id = NO_CURSOR_ID;
    cursor.handle = NO_HANDLE;
}

/// The original's `CursorClass_dtor`: lets go of the pointer the object holds, whether it
/// holds one or not.
pub fn cursor_class_dtor(system: &mut impl WindowSystem, cursor: &Cursor) {
    system.destroy_cursor(cursor.handle);
}

/// The original's `MenuClass_ctor`: makes a menu object that holds no menu.
pub fn menu_class_ctor(menu: &mut Menu) {
    menu.handle = NO_HANDLE;
}

/// The original's `MenuClass_dtor`: lets go of the menu the object holds, whether it holds
/// one or not.
pub fn menu_class_dtor(system: &mut impl WindowSystem, menu: &Menu) {
    system.destroy_menu(menu.handle);
}

/// A file of resources the game opens for a while.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResourceFile {
    /// The file's handle in the system.
    pub handle: i16,
}

/// The original's `ResourceFile_ctor_1008_cf5a`: opens the file of resources of a name.
pub fn resource_file_ctor_1008_cf5a(
    resources: &mut impl Resources,
    file: &mut ResourceFile,
    name: &[u8],
) {
    file.handle = resources.open_resource_file(name);
}

/// The original's `ResourceFile_dtor_1008_cfa3`: closes the file of resources, whether it
/// opened or not.
pub fn resource_file_dtor_1008_cfa3(resources: &mut impl Resources, file: &ResourceFile) {
    resources.close_resource_file(file.handle);
}

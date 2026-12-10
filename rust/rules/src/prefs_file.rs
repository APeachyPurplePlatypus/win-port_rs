//! Reading the preferences from the file they are saved in, and saving them there.

use crate::files::{
    disk_file_dtor, file_msopen_file_1040_a922, msclose_file_1040_a956, mscreate_file_1040_aa10,
    msfile_size_1040_aa60, read_file_1040_a84d, write_file_1040_aa36, DiskFile,
};
use crate::host::{FileSystem, WindowSystem};
use crate::screen_area::{rect_height_1040_aa80, rect_width_1040_a903};
use crate::window_placement::{game_prefs_default, GamePrefs, PREFS_BYTES};

const PREFS_FILE_NAME: &[u8] = b"COLWIN.PRF";
const NOT_OPENED: i16 = 0;

/// The original's `GamePrefs_LoadPrefs`: the preferences saved in their file, where it
/// opens, is exactly as long as the preferences and was saved on a desktop of the size the
/// desktop has now; the preferences as `GamePrefs_Default` makes them otherwise.
pub fn game_prefs_load_prefs(host: &mut (impl FileSystem + WindowSystem), prefs: &mut GamePrefs) {
    let mut file = DiskFile::default();
    let is_whole_file_open = file_msopen_file_1040_a922(host, &mut file, PREFS_FILE_NAME)
        != NOT_OPENED
        && msfile_size_1040_aa60(host, &file) == PREFS_BYTES as i32;
    if is_whole_file_open {
        let mut bytes = [0; PREFS_BYTES];
        read_file_1040_a84d(host, &file, &mut bytes);
        *prefs = GamePrefs::from_bytes(&bytes);
        let desktop = host.desktop_size();
        let was_saved_on_this_desktop = rect_width_1040_a903(&desktop) == prefs.desktop_width
            && rect_height_1040_aa80(&desktop) == prefs.desktop_height;
        if was_saved_on_this_desktop {
            msclose_file_1040_a956(host, &mut file);
            disk_file_dtor(host, &mut file);
            return;
        }
        let leading_number = prefs.leading_number;
        game_prefs_default(host, prefs);
        prefs.leading_number = leading_number;
    }
    msclose_file_1040_a956(host, &mut file);
    // BUG(1995) B68: the preferences are reset again, and the number put back is lost.
    game_prefs_default(host, prefs);
    disk_file_dtor(host, &mut file);
}

/// The original's `GamePrefs_SavePrefs`: notes that the windows are not laid out as the
/// game lays them out, and saves the preferences in a new file of their own, whether or
/// not that file could be made.
pub fn game_prefs_save_prefs(files: &mut impl FileSystem, prefs: &mut GamePrefs) {
    let mut file = DiskFile::default();
    prefs.use_default_layout = 0;
    mscreate_file_1040_aa10(files, &mut file, PREFS_FILE_NAME);
    write_file_1040_aa36(files, &file, &prefs.to_bytes());
    disk_file_dtor(files, &mut file);
}

/// The original's `GamePrefs_ctor`: makes the preferences by loading them, as
/// [`game_prefs_load_prefs`] does.
pub fn game_prefs_ctor(host: &mut (impl FileSystem + WindowSystem), prefs: &mut GamePrefs) {
    game_prefs_load_prefs(host, prefs);
}

/// The original's `GamePrefs_dtor`: lets go of the preferences by saving them, as
/// [`game_prefs_save_prefs`] does.
pub fn game_prefs_dtor(files: &mut impl FileSystem, prefs: &mut GamePrefs) {
    game_prefs_save_prefs(files, prefs);
}

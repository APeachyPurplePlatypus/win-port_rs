//! A child window's title, set in the system, kept in the window's own copy, and drawn on
//! its title bar.

use crate::drawing::Port;
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::text::{append_text, TERMINATOR};
use crate::title_bar::col_child_draw_title_bar;
use crate::window_object::ChildWindow;
use crate::window_ref::Screen;
use crate::window_system::{
    msset_win_title_of_1008_dbb3, msset_win_title_of_1010_edd2, msset_win_title_of_1038_e517,
    msset_win_title_of_1058_c555, win_set_title,
};

/// How many bytes a child window keeps its title in, its end included.
pub const CHILD_TITLE_BYTES: usize = 0x80;

/// A child window, with the title it keeps.
pub struct TitledWindow<'window> {
    pub port: &'window Port,
    pub screen: &'window Screen,
    pub child: &'window ChildWindow,
    pub title: &'window mut [u8; CHILD_TITLE_BYTES],
}

impl TitledWindow<'_> {
    /// The same window and title, lent for one call.
    pub fn reborrow(&mut self) -> TitledWindow<'_> {
        TitledWindow {
            port: self.port,
            screen: self.screen,
            child: self.child,
            title: &mut *self.title,
        }
    }
}

/// The original's `win_set_caption_1048_d48b`: gives a child window a new title, given
/// without the zero byte that ends it in the original.
pub fn win_set_caption_1048_d48b(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    window: TitledWindow,
    caption: &[u8],
) {
    win_set_title(host, window.screen, caption);
    keep_and_draw_title(game, host, window, caption, "win_set_caption_1048_d48b");
}

/// The original's `set_window_caption`: as `win_set_caption_1048_d48b` does.
pub fn set_window_caption(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    window: TitledWindow,
    caption: &[u8],
) {
    msset_win_title_of_1058_c555(host, window.screen, caption);
    keep_and_draw_title(game, host, window, caption, "set_window_caption");
}

/// The original's `win_set_caption_1008_cf0f`: as `win_set_caption_1048_d48b` does.
pub fn win_set_caption_1008_cf0f(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    window: TitledWindow,
    caption: &[u8],
) {
    msset_win_title_of_1008_dbb3(host, window.screen, caption);
    keep_and_draw_title(game, host, window, caption, "win_set_caption_1008_cf0f");
}

/// The original's `game_win_set_text_1010_e756`: as `win_set_caption_1048_d48b` does.
pub fn game_win_set_text_1010_e756(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    window: TitledWindow,
    caption: &[u8],
) {
    msset_win_title_of_1010_edd2(host, window.screen, caption);
    keep_and_draw_title(game, host, window, caption, "game_win_set_text_1010_e756");
}

/// The original's `game_win_set_text_1038_dffc`: as `win_set_caption_1048_d48b` does.
pub fn game_win_set_text_1038_dffc(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    window: TitledWindow,
    caption: &[u8],
) {
    msset_win_title_of_1038_e517(host, window.screen, caption);
    keep_and_draw_title(game, host, window, caption, "game_win_set_text_1038_dffc");
}

/// The map window's own title, which it shows while it shows no message.
const AREA_MAP_CAPTION: &[u8] = b"Area Map";

/// The original's `set_map_caption_area_map`: gives the game's map window its own title.
pub fn set_map_caption_area_map(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    map_window: TitledWindow,
) {
    game_win_set_text_1038_dffc(game, host, map_window, AREA_MAP_CAPTION);
}

fn keep_and_draw_title(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    window: TitledWindow,
    caption: &[u8],
    routine: &str,
) {
    window.title[0] = TERMINATOR;
    append_text(window.title, caption, routine);
    col_child_draw_title_bar(
        game,
        host,
        window.port,
        window.screen,
        window.child,
        window.title,
    );
}

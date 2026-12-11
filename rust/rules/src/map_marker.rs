//! A picture of the game's icons drawn on the map window at the window's zoom, with a
//! shadow on either side where asked for.

use crate::child_window::{MapWindow, EIGHTHS_AT_NO_ZOOM, EIGHTHS_IN_A_WHOLE};
use crate::drawing::{Port, Sprite};
use crate::game::Game;
use crate::host::Drawing;
use crate::window_object::ChildWindow;

/// What `draw_marker` draws, a bit each: the shadow on the left, the picture itself, the
/// shadow dark rather than in the colour drawn with, and the shadow on the right.
pub const SHADOW_ON_THE_LEFT: i16 = 1;
pub const WITH_THE_PICTURE: i16 = 2;
pub const DARK_SHADOW: i16 = 4;
pub const SHADOW_ON_THE_RIGHT: i16 = 8;

const DARK_SHADOW_COLOR: u8 = 0x5f;
/// How far a shadow lies from the picture, across.
const SHADOW_OFFSET: i16 = 2;

/// The original's `draw_marker`: draws the icon `picture` on the map window, kept within
/// the window's frame, at `x` and `y` from the frame's corner and at the window's zoom: the
/// shadows that `marks` asks for first, then the picture itself if it asks for it.
///
/// Panics for a picture past the game's icons, which the original reads from whatever
/// follows them.
#[allow(clippy::too_many_arguments)]
pub fn draw_marker(
    game: &Game,
    drawing: &mut impl Drawing,
    window_port: &Port,
    frame: &ChildWindow,
    map_window: &MapWindow,
    picture: i16,
    x: i16,
    y: i16,
    marks: i16,
) {
    let icon = icon_at(game, picture);
    let left = frame.rect.left.wrapping_add(x);
    let top = frame.rect.top.wrapping_add(y);
    let shadow_color = if marks & DARK_SHADOW != 0 {
        DARK_SHADOW_COLOR
    } else {
        game.draw_color
    };
    drawing.set_sprite_scale(
        map_window.zoom.wrapping_add(EIGHTHS_AT_NO_ZOOM),
        EIGHTHS_IN_A_WHOLE,
    );
    drawing.set_clip(window_port, &frame.rect);
    if marks & SHADOW_ON_THE_RIGHT != 0 {
        let right = left.wrapping_add(SHADOW_OFFSET);
        drawing.draw_sprite_shape(icon, window_port, right, top, shadow_color);
    }
    if marks & SHADOW_ON_THE_LEFT != 0 {
        let shadow_left = left.wrapping_sub(SHADOW_OFFSET);
        drawing.draw_sprite_shape(icon, window_port, shadow_left, top, shadow_color);
    }
    if marks & WITH_THE_PICTURE != 0 {
        drawing.draw_sprite(icon, window_port, left, top);
    }
    drawing.reset_clip(window_port);
    drawing.set_sprite_scale(1, 1);
}

fn icon_at(game: &Game, picture: i16) -> &Sprite {
    usize::try_from(picture)
        .ok()
        .and_then(|index| game.icon_sprites.get(index))
        .unwrap_or_else(|| {
            panic!(
                "draw_marker draws icon {picture} of the {} the game has",
                game.icon_sprites.len()
            )
        })
}

/// The original's `map_draw_marker`: [`draw_marker`] on the game's map window.
pub fn map_draw_marker(
    game: &Game,
    drawing: &mut impl Drawing,
    picture: i16,
    x: i16,
    y: i16,
    marks: i16,
) {
    let window = &game.map_window;
    draw_marker(
        game,
        drawing,
        &window.port,
        &window.child,
        &window.map,
        picture,
        x,
        y,
        marks,
    );
}

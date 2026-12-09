//! Cutting the game's sprites out of the picture that holds them all.

use crate::drawing::Sprite;
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::window_system::call_message_pump;

/// Where on the sheet a sprite is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SheetPlace {
    pub x: i16,
    pub y: i16,
    pub width: i16,
    pub height: i16,
}

/// The original's `sprite_extract_from_sheet`: lets the system handle one waiting event,
/// then cuts a sprite out of the sheet, leaving out the colour that is the low eight bits
/// of `transparent`.
pub fn sprite_extract_from_sheet(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    sprite: &mut Sprite,
    transparent: i16,
    place: SheetPlace,
) {
    call_message_pump(host);
    host.extract_sprite(
        sprite,
        &game.sprite_sheet,
        transparent as u8,
        place.x,
        place.y,
        place.width,
        place.height,
    );
}

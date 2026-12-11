//! The king's animated picture in a message from the crown.

use crate::drawing::{Port, Sprite};
use crate::host::{Drawing, WindowSystem};
use crate::screen_area::Rect;
use crate::window_ref::Screen;
use crate::window_system::copy_rect_to_screen_1050_8bfa;

/// The picture of the animation's first frame, among the program's resources.
const FIRST_FRAME_PICTURE: i16 = 0x7d;
/// Where each frame is drawn in the popup's port.
const FRAME_PLACE: (i16, i16) = (10, 10);
/// The part of the popup copied to the screen after each frame.
const SHOWN_AREA: Rect = Rect {
    left: 10,
    top: 0x40,
    right: 0x5a,
    bottom: 0xd2,
};

/// The original's `DrawKingo`: draws one frame of the king's animation in a popup and
/// shows part of the popup on the screen.
pub fn draw_kingo(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
    frame: i16,
) {
    let mut picture = Sprite::EMPTY;
    host.init_sprite(&mut picture, frame.wrapping_add(FIRST_FRAME_PICTURE));
    let (x, y) = FRAME_PLACE;
    host.draw_sprite(&picture, port, x, y);
    copy_rect_to_screen_1050_8bfa(host, port, screen, Some(&SHOWN_AREA));
    host.dispose_sprite(&mut picture);
}

//! Loading the founding fathers' pictures once at the start, so that they are at hand later.

use crate::color_tables::{ctable_ctor, ctable_dtor};
use crate::drawing::Port;
use crate::far_pointer::FarPointer;
use crate::fathers::FATHER_COUNT;
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::port_making::grport_ctor;
use crate::window_system::call_message_pump;

/// The picture of the first founding father; the others follow it in order.
const FIRST_FATHER_PICTURE: i16 = 0x2bc;
const FIRST_COLOR_LOADED: i16 = 0x10;
const COLORS_LOADED: i16 = 0xcc;
/// Where the port keeps the colour table that the original keeps on its stack while it
/// loads: a segment far above those of the original's own data.
pub const PRELOAD_COLORS_AT: FarPointer = FarPointer(0x8300_0000);

/// The original's `preload_pictures`: loads each founding father's picture in turn into a
/// drawing port of its own, letting the system run between one and the next, and keeps
/// none of them.
pub fn preload_pictures(game: &mut Game, host: &mut (impl Drawing + WindowSystem)) {
    let mut port = Port::default();
    grport_ctor(&mut port);
    let colors = ctable_ctor(&mut game.random, host);
    for father in 0..FATHER_COUNT as i16 {
        host.load_picture(
            &mut port,
            FIRST_FATHER_PICTURE + father,
            FIRST_COLOR_LOADED,
            COLORS_LOADED,
            PRELOAD_COLORS_AT,
        );
        call_message_pump(host);
    }
    ctable_dtor(host, &colors);
    host.dispose_port(&mut port);
}

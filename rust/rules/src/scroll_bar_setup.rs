//! Setting a window's scroll bars up.

use crate::control::ScrollBar;
use crate::control_chain::{dlg_control_init_1060_6b92, ControlSetup, Controls};
use crate::far_pointer::FarPointer;
use crate::host::{SystemControls, WindowSystem};
use crate::screen_area::Rect;
use crate::window_object::DialogWindow;
use crate::window_ref::WindowRef;

/// The kind every scroll bar is set up as.
pub const SCROLL_BAR_KIND: i16 = 8;
const SHOWN: i16 = 1;
const LEAST_PLACE: i16 = 1;
const GREATEST_PLACE: i16 = 100;
const FLAG_OF_A_BAR_SET_UP: i16 = 1;

/// What a scroll bar is set up with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScrollBarSetup {
    /// Where the original keeps the window the bar is in.
    pub window: WindowRef,
    pub id: i16,
    pub area: Rect,
    /// The style the system makes the bar in.
    pub style: i32,
}

/// The original's `scrollbar_init`: sets the scroll bar the original keeps at `address`
/// up as a control of `window` at the end of its chain, has the system make the bar, and
/// has its thumb go from 1 to 100.
pub fn scrollbar_init(
    controls: &mut Controls,
    host: &mut (impl SystemControls + WindowSystem),
    address: FarPointer,
    bar: &mut ScrollBar,
    window: &mut DialogWindow,
    setup: &ScrollBarSetup,
) {
    let control_setup = ControlSetup {
        window: setup.window,
        kind: SCROLL_BAR_KIND,
        id: setup.id,
        area: setup.area,
    };
    dlg_control_init_1060_6b92(controls, address, window, &control_setup);
    let handle = host.init_scroll_bar(&setup.area, address, setup.style as u32, SHOWN) as i16;
    let mut control = *controls
        .get(address)
        .expect("the control was set up just now");
    control.system_window = handle;
    controls.keep_at(address, control);
    host.set_scroll_bar_range(handle, LEAST_PLACE, GREATEST_PLACE);
    bar.unread_flag = FLAG_OF_A_BAR_SET_UP;
}

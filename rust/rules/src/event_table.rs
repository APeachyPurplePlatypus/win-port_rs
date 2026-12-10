//! The routines a window calls for each thing that happens to it.
//!
//! The original keeps a far pointer to a routine for each event. The port keeps the 32 bits
//! of such a pointer as a number that stands for the routine, and nought for no routine.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Handler(pub u32);

impl Handler {
    pub const NONE: Handler = Handler(0);
}

/// What can happen to a window, in the order the original keeps the routines for them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    MouseMove,
    LeftButtonDown,
    LeftButtonUp,
    LeftClick,
    RightButtonDown,
    RightButtonUp,
    RightClick,
    LeftDoubleClick,
    KeyDown,
    KeyUp,
    KeyDownAfter,
    Char,
    Close,
    Minimize,
    Restore,
    SetFocus,
    Size,
    Move,
    CommNotify,
    HorizontalScroll,
    HorizontalThumb,
    VerticalScroll,
    VerticalThumb,
}

pub const EVENT_COUNT: usize = 23;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventTable {
    pub handlers: [Handler; EVENT_COUNT],
}

impl EventTable {
    pub const EMPTY: EventTable = EventTable {
        handlers: [Handler::NONE; EVENT_COUNT],
    };

    fn replace_handler(&mut self, event: Event, handler: Handler) -> Handler {
        std::mem::replace(&mut self.handlers[event as usize], handler)
    }
}

/// The original's `set_on_char`: names the routine a window calls when a character is typed, and
/// gives the one named before.
pub fn set_on_char(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::Char, handler)
}

/// The original's `set_on_close_1010_e883`: names the routine a window calls when the window is closed, and
/// gives the one named before.
pub fn set_on_close_1010_e883(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::Close, handler)
}

/// The original's `set_on_close_1040_a7bc`: names the routine a window calls when the window is closed, and
/// gives the one named before.
pub fn set_on_close_1040_a7bc(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::Close, handler)
}

/// The original's `set_on_close_1048_df3e`: names the routine a window calls when the window is closed, and
/// gives the one named before.
pub fn set_on_close_1048_df3e(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::Close, handler)
}

/// The original's `set_on_close_1050_8ef2`: names the routine a window calls when the window is closed, and
/// gives the one named before.
pub fn set_on_close_1050_8ef2(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::Close, handler)
}

/// The original's `set_on_close_1058_b9cf`: names the routine a window calls when the window is closed, and
/// gives the one named before.
pub fn set_on_close_1058_b9cf(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::Close, handler)
}

/// The original's `set_on_close_1060_6726`: names the routine a window calls when the window is closed, and
/// gives the one named before.
pub fn set_on_close_1060_6726(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::Close, handler)
}

/// The original's `set_on_keydown_1010_2a1b`: names the routine a window calls when a key goes down, and
/// gives the one named before.
pub fn set_on_keydown_1010_2a1b(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::KeyDown, handler)
}

/// The original's `set_on_keydown_1010_e36f`: names the routine a window calls when a key goes down, and
/// gives the one named before.
pub fn set_on_keydown_1010_e36f(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::KeyDown, handler)
}

/// The original's `set_on_keydown_1020_ab92`: names the routine a window calls when a key goes down, and
/// gives the one named before.
pub fn set_on_keydown_1020_ab92(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::KeyDown, handler)
}

/// The original's `set_on_keydown_1038_e240`: names the routine a window calls when a key goes down, and
/// gives the one named before.
pub fn set_on_keydown_1038_e240(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::KeyDown, handler)
}

/// The original's `set_on_keydown_1040_abfe`: names the routine a window calls when a key goes down, and
/// gives the one named before.
pub fn set_on_keydown_1040_abfe(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::KeyDown, handler)
}

/// The original's `set_on_keydown_1048_dceb`: names the routine a window calls when a key goes down, and
/// gives the one named before.
pub fn set_on_keydown_1048_dceb(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::KeyDown, handler)
}

/// The original's `set_on_keydown_1058_c307`: names the routine a window calls when a key goes down, and
/// gives the one named before.
pub fn set_on_keydown_1058_c307(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::KeyDown, handler)
}

/// The original's `set_on_keydown_1060_629f`: names the routine a window calls when a key goes down, and
/// gives the one named before.
pub fn set_on_keydown_1060_629f(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::KeyDown, handler)
}

/// The original's `set_on_keydown_1060_867d`: names the routine a window calls when a key goes down, and
/// gives the one named before.
pub fn set_on_keydown_1060_867d(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::KeyDown, handler)
}

/// The original's `set_on_keydown_after_1008_da94`: names the routine a window calls when a key has gone down and been handled, and
/// gives the one named before.
pub fn set_on_keydown_after_1008_da94(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::KeyDownAfter, handler)
}

/// The original's `set_on_keydown_after_1010_2cdd`: names the routine a window calls when a key has gone down and been handled, and
/// gives the one named before.
pub fn set_on_keydown_after_1010_2cdd(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::KeyDownAfter, handler)
}

/// The original's `set_on_keydown_after_1040_ab75`: names the routine a window calls when a key has gone down and been handled, and
/// gives the one named before.
pub fn set_on_keydown_after_1040_ab75(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::KeyDownAfter, handler)
}

/// The original's `set_on_keydown_after_1050_8544`: names the routine a window calls when a key has gone down and been handled, and
/// gives the one named before.
pub fn set_on_keydown_after_1050_8544(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::KeyDownAfter, handler)
}

/// The original's `set_on_keydown_after_1058_bc70`: names the routine a window calls when a key has gone down and been handled, and
/// gives the one named before.
pub fn set_on_keydown_after_1058_bc70(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::KeyDownAfter, handler)
}

/// The original's `set_on_keydown_after_1060_675f`: names the routine a window calls when a key has gone down and been handled, and
/// gives the one named before.
pub fn set_on_keydown_after_1060_675f(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::KeyDownAfter, handler)
}

/// The original's `set_on_lbutton_down_1010_29e2`: names the routine a window calls when the left button goes down, and
/// gives the one named before.
pub fn set_on_lbutton_down_1010_29e2(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::LeftButtonDown, handler)
}

/// The original's `set_on_lbutton_down_1010_e7d8`: names the routine a window calls when the left button goes down, and
/// gives the one named before.
pub fn set_on_lbutton_down_1010_e7d8(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::LeftButtonDown, handler)
}

/// The original's `set_on_lbutton_down_1020_ab20`: names the routine a window calls when the left button goes down, and
/// gives the one named before.
pub fn set_on_lbutton_down_1020_ab20(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::LeftButtonDown, handler)
}

/// The original's `set_on_lbutton_down_1030_e522`: names the routine a window calls when the left button goes down, and
/// gives the one named before.
pub fn set_on_lbutton_down_1030_e522(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::LeftButtonDown, handler)
}

/// The original's `set_on_lbutton_down_1038_e060`: names the routine a window calls when the left button goes down, and
/// gives the one named before.
pub fn set_on_lbutton_down_1038_e060(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::LeftButtonDown, handler)
}

/// The original's `set_on_lbutton_down_1040_ac37`: names the routine a window calls when the left button goes down, and
/// gives the one named before.
pub fn set_on_lbutton_down_1040_ac37(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::LeftButtonDown, handler)
}

/// The original's `set_on_lbutton_down_1048_decc`: names the routine a window calls when the left button goes down, and
/// gives the one named before.
pub fn set_on_lbutton_down_1048_decc(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::LeftButtonDown, handler)
}

/// The original's `set_on_lbutton_down_1050_8eb9`: names the routine a window calls when the left button goes down, and
/// gives the one named before.
pub fn set_on_lbutton_down_1050_8eb9(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::LeftButtonDown, handler)
}

/// The original's `set_on_lbutton_down_1058_c2ce`: names the routine a window calls when the left button goes down, and
/// gives the one named before.
pub fn set_on_lbutton_down_1058_c2ce(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::LeftButtonDown, handler)
}

/// The original's `set_on_lbutton_down_1060_6203`: names the routine a window calls when the left button goes down, and
/// gives the one named before.
pub fn set_on_lbutton_down_1060_6203(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::LeftButtonDown, handler)
}

/// The original's `set_on_lbutton_down_1060_8644`: names the routine a window calls when the left button goes down, and
/// gives the one named before.
pub fn set_on_lbutton_down_1060_8644(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::LeftButtonDown, handler)
}

/// The original's `set_on_lbutton_up_1038_e099`: names the routine a window calls when the left button comes up, and
/// gives the one named before.
pub fn set_on_lbutton_up_1038_e099(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::LeftButtonUp, handler)
}

/// The original's `set_on_lbutton_up_1048_d9fc`: names the routine a window calls when the left button comes up, and
/// gives the one named before.
pub fn set_on_lbutton_up_1048_d9fc(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::LeftButtonUp, handler)
}

/// The original's `set_on_lclick_1008_da22`: names the routine a window calls when the left button clicks, and
/// gives the one named before.
pub fn set_on_lclick_1008_da22(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::LeftClick, handler)
}

/// The original's `set_on_lclick_1010_2c6b`: names the routine a window calls when the left button clicks, and
/// gives the one named before.
pub fn set_on_lclick_1010_2c6b(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::LeftClick, handler)
}

/// The original's `set_on_lclick_1040_ab03`: names the routine a window calls when the left button clicks, and
/// gives the one named before.
pub fn set_on_lclick_1040_ab03(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::LeftClick, handler)
}

/// The original's `set_on_lclick_1048_da6c`: names the routine a window calls when the left button clicks, and
/// gives the one named before.
pub fn set_on_lclick_1048_da6c(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::LeftClick, handler)
}

/// The original's `set_on_lclick_1050_8f80`: names the routine a window calls when the left button clicks, and
/// gives the one named before.
pub fn set_on_lclick_1050_8f80(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::LeftClick, handler)
}

/// The original's `set_on_lclick_1058_bdb7`: names the routine a window calls when the left button clicks, and
/// gives the one named before.
pub fn set_on_lclick_1058_bdb7(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::LeftClick, handler)
}

/// The original's `set_on_ldblclk`: names the routine a window calls when the left button clicks twice, and
/// gives the one named before.
pub fn set_on_ldblclk(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::LeftDoubleClick, handler)
}

/// The original's `set_on_mousemove_1010_e7a1`: names the routine a window calls when the mouse moves, and
/// gives the one named before.
pub fn set_on_mousemove_1010_e7a1(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::MouseMove, handler)
}

/// The original's `set_on_mousemove_1038_e126`: names the routine a window calls when the mouse moves, and
/// gives the one named before.
pub fn set_on_mousemove_1038_e126(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::MouseMove, handler)
}

/// The original's `set_on_mousemove_1048_da35`: names the routine a window calls when the mouse moves, and
/// gives the one named before.
pub fn set_on_mousemove_1048_da35(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::MouseMove, handler)
}

/// The original's `set_on_mousemove_1058_bf13`: names the routine a window calls when the mouse moves, and
/// gives the one named before.
pub fn set_on_mousemove_1058_bf13(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::MouseMove, handler)
}

/// The original's `set_on_move`: names the routine a window calls when the window moves, and
/// gives the one named before.
pub fn set_on_move(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::Move, handler)
}

/// The original's `set_on_rbutton_down_1010_e811`: names the routine a window calls when the right button goes down, and
/// gives the one named before.
pub fn set_on_rbutton_down_1010_e811(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::RightButtonDown, handler)
}

/// The original's `set_on_rbutton_down_1020_ab59`: names the routine a window calls when the right button goes down, and
/// gives the one named before.
pub fn set_on_rbutton_down_1020_ab59(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::RightButtonDown, handler)
}

/// The original's `set_on_rbutton_down_1038_e0d2`: names the routine a window calls when the right button goes down, and
/// gives the one named before.
pub fn set_on_rbutton_down_1038_e0d2(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::RightButtonDown, handler)
}

/// The original's `set_on_rbutton_down_1048_df05`: names the routine a window calls when the right button goes down, and
/// gives the one named before.
pub fn set_on_rbutton_down_1048_df05(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::RightButtonDown, handler)
}

/// The original's `set_on_rbutton_down_1060_623c`: names the routine a window calls when the right button goes down, and
/// gives the one named before.
pub fn set_on_rbutton_down_1060_623c(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::RightButtonDown, handler)
}

/// The original's `set_on_rclick_1008_da5b`: names the routine a window calls when the right button clicks, and
/// gives the one named before.
pub fn set_on_rclick_1008_da5b(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::RightClick, handler)
}

/// The original's `set_on_rclick_1010_2ca4`: names the routine a window calls when the right button clicks, and
/// gives the one named before.
pub fn set_on_rclick_1010_2ca4(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::RightClick, handler)
}

/// The original's `set_on_rclick_1040_ab3c`: names the routine a window calls when the right button clicks, and
/// gives the one named before.
pub fn set_on_rclick_1040_ab3c(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::RightClick, handler)
}

/// The original's `set_on_rclick_1050_8fb9`: names the routine a window calls when the right button clicks, and
/// gives the one named before.
pub fn set_on_rclick_1050_8fb9(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::RightClick, handler)
}

/// The original's `set_on_rclick_1058_bdf0`: names the routine a window calls when the right button clicks, and
/// gives the one named before.
pub fn set_on_rclick_1058_bdf0(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::RightClick, handler)
}

/// The original's `set_on_restore`: names the routine a window calls when the window is restored from an icon, and
/// gives the one named before.
pub fn set_on_restore(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::Restore, handler)
}

/// The original's `set_on_size`: names the routine a window calls when the window changes size, and
/// gives the one named before.
pub fn set_on_size(table: &mut EventTable, handler: Handler) -> Handler {
    table.replace_handler(Event::Size, handler)
}

/// The original's `EventTable_ctor_1008_e46f`: makes a window's table with no routine for
/// any event.
pub fn event_table_ctor_1008_e46f(table: &mut EventTable) {
    clear_event_table_1008_ea88(table);
}

/// The original's `EventTable_dtor_1008_e4b1`: lets go of a window's table, which holds
/// nothing to let go of.
pub fn event_table_dtor_1008_e4b1(_table: &mut EventTable) {}

/// The original's `ClearEventTable_1008_ea88`: leaves a window with no routine for any event.
pub fn clear_event_table_1008_ea88(table: &mut EventTable) {
    *table = EventTable::EMPTY;
}

/// The original's `ClearEventTable_1010_3036`: leaves a window with no routine for any event.
pub fn clear_event_table_1010_3036(table: &mut EventTable) {
    *table = EventTable::EMPTY;
}

/// The original's `ClearEventTable_1010_f196`: leaves a window with no routine for any event.
pub fn clear_event_table_1010_f196(table: &mut EventTable) {
    *table = EventTable::EMPTY;
}

/// The original's `ClearEventTable_1020_b1d2`: leaves a window with no routine for any event.
pub fn clear_event_table_1020_b1d2(table: &mut EventTable) {
    *table = EventTable::EMPTY;
}

/// The original's `ClearEventTable_1030_f353`: leaves a window with no routine for any event.
pub fn clear_event_table_1030_f353(table: &mut EventTable) {
    *table = EventTable::EMPTY;
}

/// The original's `ClearEventTable_1038_8c71`: leaves a window with no routine for any event.
pub fn clear_event_table_1038_8c71(table: &mut EventTable) {
    *table = EventTable::EMPTY;
}

/// The original's `ClearEventTable_1040_b461`: leaves a window with no routine for any event.
pub fn clear_event_table_1040_b461(table: &mut EventTable) {
    *table = EventTable::EMPTY;
}

/// The original's `ClearEventTable_1048_ee9c`: leaves a window with no routine for any event.
pub fn clear_event_table_1048_ee9c(table: &mut EventTable) {
    *table = EventTable::EMPTY;
}

/// The original's `ClearEventTable_1050_967e`: leaves a window with no routine for any event.
pub fn clear_event_table_1050_967e(table: &mut EventTable) {
    *table = EventTable::EMPTY;
}

/// The original's `ClearEventTable_1058_c8a5`: leaves a window with no routine for any event.
pub fn clear_event_table_1058_c8a5(table: &mut EventTable) {
    *table = EventTable::EMPTY;
}

/// The original's `ClearEventTable_1060_6d0a`: leaves a window with no routine for any event.
pub fn clear_event_table_1060_6d0a(table: &mut EventTable) {
    *table = EventTable::EMPTY;
}

/// The original's `ClearEventTable_1060_8b2b`: leaves a window with no routine for any event.
pub fn clear_event_table_1060_8b2b(table: &mut EventTable) {
    *table = EventTable::EMPTY;
}

/// The original's `ClearEventTable_1060_acb2`: leaves a window with no routine for any event.
pub fn clear_event_table_1060_acb2(table: &mut EventTable) {
    *table = EventTable::EMPTY;
}

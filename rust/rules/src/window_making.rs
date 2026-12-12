//! Making and letting go of the parts every window object has.

use crate::drawing::Port;
use crate::event_table::{
    clear_event_table_1060_acb2, event_table_ctor_1008_e46f, event_table_dtor_1008_e4b1,
    EventTable, Handler,
};
use crate::far_pointer::FarPointer;
use crate::host::{Drawing, WindowSystem};
use crate::port_making::grport_ctor;
use crate::window_object::{
    build_window_owned, eventwin_set_menu, screen_init, DialogWindow, GameWindow, Menu,
    WindowMaking,
};
use crate::window_ref::{get_win_1060_ab6e, ColorTable, EventWindow, Screen, WindowRef};
use crate::window_system::screen_dtor;

/// How far a window lets itself be dragged out, either way, before it is given a limit.
const LARGEST_TRACK_SIZE: i16 = 0x4000;
const SCROLL_PAGE: i16 = 1;
const KEYS_MOVE_BETWEEN_CONTROLS: i8 = 1;
/// How far into a game window object the original keeps its dialog part.
const DIALOG_PART_OFFSET: u16 = 0x26;
const SEGMENT_BITS: u32 = 0xffff_0000;

/// The original's `Screen_ctor`: a window object's part that holds no window.
pub fn screen_ctor(screen: &mut Screen) {
    *screen = Screen {
        style: 0,
        window: WindowRef::NONE,
        color_table: FarPointer::NONE,
        disabled: 0,
        unread_word: 0,
    };
}

/// The original's `EventWin_ctor_1008_d500`: a window object's parts that take events,
/// calling no routine for any event, with no menu and no limit to its size.
pub fn event_win_ctor_1008_d500(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
) {
    screen_ctor(screen);
    event_table_ctor_1008_e46f(table);
    *events = EventWindow {
        running: 0,
        min_track_width: 0,
        min_track_height: 0,
        max_track_width: LARGEST_TRACK_SIZE,
        max_track_height: LARGEST_TRACK_SIZE,
        horizontal_page: SCROLL_PAGE,
        vertical_page: SCROLL_PAGE,
        command_handler: Handler::NONE,
        menu: FarPointer::NONE,
        menu_handler: Handler::NONE,
        left_button_word: 0,
        right_button_word: 0,
    };
}

/// The parts of a window object that is an event window and nothing more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventWindowParts {
    pub screen: Screen,
    pub table: EventTable,
    pub events: EventWindow,
}

/// The original's `EventWin_dtor_1008_d632`: lets go of a window object's parts that take
/// events, closing its window.
pub fn event_win_dtor_1008_d632(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    event_table_dtor_1008_e4b1(table);
    screen_dtor(system, screen);
}

/// The original's `EventWin_Init`: makes a window object's window anew as `screen_init`
/// does, has the window's messages pass through the object kept at `object`, and leaves
/// the object answering no event.
pub fn event_win_init(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
    object: WindowRef,
    making: &WindowMaking,
    colors_at: FarPointer,
    colors: &ColorTable,
) {
    screen_init(system, screen, object, making, colors_at, colors);
    hand_messages_to_object(system, screen, table, object);
}

/// The original's `init_and_set_1060_9e4d`: as `event_win_init` does, then gives the
/// window the menu kept at `menu_object`.
#[allow(clippy::too_many_arguments)]
pub fn init_and_set_1060_9e4d(
    system: &mut impl WindowSystem,
    window: &mut EventWindowParts,
    object: WindowRef,
    making: &WindowMaking,
    colors_at: FarPointer,
    colors: &ColorTable,
    menu_object: FarPointer,
    menu: &Menu,
) {
    event_win_init(
        system,
        &mut window.screen,
        &mut window.table,
        object,
        making,
        colors_at,
        colors,
    );
    eventwin_set_menu(
        system,
        &window.screen,
        &mut window.events,
        menu_object,
        menu,
    );
}

/// The original's `init_and_set_1060_988e`: as `build_window_1060_983a` does, then gives
/// the window the menu kept at `menu_object`.
#[allow(clippy::too_many_arguments)]
pub fn init_and_set_1060_988e(
    system: &mut impl WindowSystem,
    window: &mut EventWindowParts,
    object: WindowRef,
    making: &WindowMaking,
    colors_at: FarPointer,
    colors: &ColorTable,
    menu_object: FarPointer,
    menu: &Menu,
) {
    build_window_1060_983a(
        system,
        &mut window.screen,
        &mut window.table,
        object,
        making,
        colors_at,
        colors,
    );
    eventwin_set_menu(
        system,
        &window.screen,
        &mut window.events,
        menu_object,
        menu,
    );
}

/// The original's `init_and_set_1060_9931`: as `build_window_1060_98d7` does, then gives
/// the window the menu kept at `menu_object`.
#[allow(clippy::too_many_arguments)]
pub fn init_and_set_1060_9931(
    system: &mut impl WindowSystem,
    window: &mut EventWindowParts,
    object: WindowRef,
    making: &WindowMaking,
    colors_at: FarPointer,
    colors: &ColorTable,
    owner: &Screen,
    menu_object: FarPointer,
    menu: &Menu,
) {
    build_window_1060_98d7(
        system,
        &mut window.screen,
        &mut window.table,
        object,
        making,
        colors_at,
        colors,
        owner,
    );
    eventwin_set_menu(
        system,
        &window.screen,
        &mut window.events,
        menu_object,
        menu,
    );
}

/// The original's `init_and_set_1060_9f01`: as `build_window_1060_9e96` does, then gives
/// the window the menu kept at `menu_object`.
#[allow(clippy::too_many_arguments)]
pub fn init_and_set_1060_9f01(
    system: &mut impl WindowSystem,
    window: &mut EventWindowParts,
    object: WindowRef,
    making: &WindowMaking,
    colors_at: FarPointer,
    colors: &ColorTable,
    owner: &Screen,
    menu_object: FarPointer,
    menu: &Menu,
) {
    build_window_1060_9e96(
        system,
        &mut window.screen,
        &mut window.table,
        object,
        making,
        colors_at,
        colors,
        owner,
    );
    eventwin_set_menu(
        system,
        &window.screen,
        &mut window.events,
        menu_object,
        menu,
    );
}

/// The original's `build_window_1060_9e96`: as `event_win_init` does, with the new window
/// inside the window of the object `owner`.
#[allow(clippy::too_many_arguments)]
pub fn build_window_1060_9e96(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
    object: WindowRef,
    making: &WindowMaking,
    colors_at: FarPointer,
    colors: &ColorTable,
    owner: &Screen,
) {
    build_window_owned(system, screen, object, making, colors_at, colors, owner);
    hand_messages_to_object(system, screen, table, object);
}

/// The original's `build_window_1060_983a`: as `event_win_init` does, then has the window's
/// messages pass through the handler of a dialog's messages.
pub fn build_window_1060_983a(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
    object: WindowRef,
    making: &WindowMaking,
    colors_at: FarPointer,
    colors: &ColorTable,
) {
    event_win_init(system, screen, table, object, making, colors_at, colors);
    system.subclass_dialog(get_win_1060_ab6e(screen), object);
}

/// The original's `build_window_1060_98d7`: as `build_window_1060_9e96` does, then has the
/// window's messages pass through the handler of a dialog's messages.
#[allow(clippy::too_many_arguments)]
pub fn build_window_1060_98d7(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
    object: WindowRef,
    making: &WindowMaking,
    colors_at: FarPointer,
    colors: &ColorTable,
    owner: &Screen,
) {
    build_window_1060_9e96(
        system, screen, table, object, making, colors_at, colors, owner,
    );
    system.subclass_dialog(get_win_1060_ab6e(screen), object);
}

/// The original's `GameWin_Init`: makes a game window object's window as
/// `build_window_1060_98d7` does, inside the window of the object `owner`, then makes its
/// drawing port the window's size, in the colours kept at `colors_at`, and has the window's
/// messages pass through the handler of a drawing port's messages. `object` is where the
/// original keeps the game window object.
pub fn game_win_init(
    host: &mut (impl WindowSystem + Drawing),
    window: &mut GameWindowParts,
    object: WindowRef,
    making: &WindowMaking,
    colors_at: FarPointer,
    colors: &ColorTable,
    owner: &Screen,
) {
    build_window_1060_98d7(
        host,
        &mut window.screen,
        &mut window.table,
        dialog_part_of(object),
        making,
        colors_at,
        colors,
        owner,
    );
    give_port_to_window(host, window, object, making, colors_at);
}

/// The original's `build_window_with_port`: as `game_win_init` does, with no owner: the
/// window is made as `build_window_1060_983a` makes it.
pub fn build_window_with_port(
    host: &mut (impl WindowSystem + Drawing),
    window: &mut GameWindowParts,
    object: WindowRef,
    making: &WindowMaking,
    colors_at: FarPointer,
    colors: &ColorTable,
) {
    build_window_1060_983a(
        host,
        &mut window.screen,
        &mut window.table,
        dialog_part_of(object),
        making,
        colors_at,
        colors,
    );
    give_port_to_window(host, window, object, making, colors_at);
}

/// The original's `init_and_set_1060_a1f6`: as `game_win_init` does, then gives the
/// window the menu kept at `menu_object`.
#[allow(clippy::too_many_arguments)]
pub fn init_and_set_1060_a1f6(
    host: &mut (impl WindowSystem + Drawing),
    window: &mut GameWindowParts,
    object: WindowRef,
    making: &WindowMaking,
    colors_at: FarPointer,
    colors: &ColorTable,
    owner: &Screen,
    menu_object: FarPointer,
    menu: &Menu,
) {
    game_win_init(host, window, object, making, colors_at, colors, owner);
    eventwin_set_menu(host, &window.screen, &mut window.events, menu_object, menu);
}

/// The original's `init_and_set_1060_a11e`: as `build_window_with_port` does, then gives
/// the window the menu kept at `menu_object`.
#[allow(clippy::too_many_arguments)]
pub fn init_and_set_1060_a11e(
    host: &mut (impl WindowSystem + Drawing),
    window: &mut GameWindowParts,
    object: WindowRef,
    making: &WindowMaking,
    colors_at: FarPointer,
    colors: &ColorTable,
    menu_object: FarPointer,
    menu: &Menu,
) {
    build_window_with_port(host, window, object, making, colors_at, colors);
    eventwin_set_menu(host, &window.screen, &mut window.events, menu_object, menu);
}

/// Where the original keeps the dialog part of the game window object kept at
/// `game_window`: the same segment, further on in it.
pub(crate) fn dialog_part_of(game_window: WindowRef) -> WindowRef {
    part_of(game_window, DIALOG_PART_OFFSET)
}

/// Where the original keeps the part `offset` bytes into the object kept at `object`: the
/// same segment, further on in it.
pub(crate) fn part_of(object: WindowRef, offset: u16) -> WindowRef {
    let segment = object.0 & SEGMENT_BITS;
    let offset = (object.0 as u16).wrapping_add(offset);
    WindowRef(segment | u32::from(offset))
}

fn give_port_to_window(
    host: &mut (impl WindowSystem + Drawing),
    window: &mut GameWindowParts,
    object: WindowRef,
    making: &WindowMaking,
    colors_at: FarPointer,
) {
    host.init_port_sized(&mut window.port, making.place.width, making.place.height);
    host.sync_port_colors(&mut window.port, colors_at);
    host.subclass_port(get_win_1060_ab6e(&window.screen), object);
}

fn hand_messages_to_object(
    system: &mut impl WindowSystem,
    screen: &Screen,
    table: &mut EventTable,
    object: WindowRef,
) {
    system.subclass_window(get_win_1060_ab6e(screen), object);
    clear_event_table_1060_acb2(table);
}

/// The original's `DialogWin_ctor_1008_e502`: a dialog window object with no controls,
/// whose keys move between the controls it is given.
pub fn dialog_win_ctor_1008_e502(
    screen: &mut Screen,
    table: &mut EventTable,
    events: &mut EventWindow,
    dialog: &mut DialogWindow,
) {
    event_win_ctor_1008_d500(screen, table, events);
    *dialog = DialogWindow {
        first_control: FarPointer::NONE,
        keyboard_nav: KEYS_MOVE_BETWEEN_CONTROLS,
        ok_button: FarPointer::NONE,
        cancel_button: FarPointer::NONE,
    };
}

/// The original's `DialogWin_dtor_1008_e575`: lets go of a dialog window object, closing
/// its window.
pub fn dialog_win_dtor_1008_e575(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    table: &mut EventTable,
) {
    event_win_dtor_1008_d632(system, screen, table);
}

/// The parts of a game window object: its drawing port, then the parts of its dialog
/// window, then its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameWindowParts {
    pub port: Port,
    pub screen: Screen,
    pub table: EventTable,
    pub events: EventWindow,
    pub dialog: DialogWindow,
    pub game: GameWindow,
}

impl Default for GameWindowParts {
    /// The parts of a game window object that has not been made.
    fn default() -> GameWindowParts {
        GameWindowParts {
            port: Port::default(),
            screen: Screen::default(),
            table: EventTable::EMPTY,
            events: EventWindow::default(),
            dialog: DialogWindow::default(),
            game: GameWindow::default(),
        }
    }
}

/// The original's `GameWin_ctor_1008_d8ee`: a game window object with a drawing port of no
/// size, no controls and no routine to lay it out.
pub fn game_win_ctor_1008_d8ee(window: &mut GameWindowParts) {
    grport_ctor(&mut window.port);
    dialog_win_ctor_1008_e502(
        &mut window.screen,
        &mut window.table,
        &mut window.events,
        &mut window.dialog,
    );
    window.game.relayout = Handler::NONE;
}

/// The original's `GameWin_dtor_1008_d965`: lets go of a game window object, closing its
/// window, then of its drawing port.
pub fn game_win_dtor_1008_d965(
    host: &mut (impl Drawing + WindowSystem),
    window: &mut GameWindowParts,
) {
    dialog_win_dtor_1008_e575(host, &mut window.screen, &mut window.table);
    host.dispose_port(&mut window.port);
}

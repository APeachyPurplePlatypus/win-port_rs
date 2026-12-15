//! What the game's window objects keep besides which window they are: the colours they
//! draw with, the sizes they may be dragged to, and the routines they call.

use crate::control::{ctl_move, range_is_at_least, Button, Control};
use crate::drawing::{port_height_1048_d7c5, port_width_1048_d4f6, Port};
use crate::event_table::Handler;
use crate::far_pointer::FarPointer;
use crate::host::{Handlers, WindowKind, WindowSystem};
use crate::screen_area::{rect_height_1048_d6ba, rect_width_1048_d69b, Rect, ScreenBox};
use crate::window_ref::{
    get_win_1008_e4e5, get_win_1038_e372, get_win_1048_e6d0, get_win_1060_ab6e, ColorTable,
    EventWindow, Screen, WindowRef,
};
use crate::window_system::{
    scroll_get_range_ex_1060_adea, scroll_get_range_ex_1060_ae1d, submenu_of_1038_e55f,
    submenu_of_1048_e8c1, win_center_1048_d80b,
};

/// The part of a window object that holds its controls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DialogWindow {
    /// Where the first of the window's controls is, each holding where the next is.
    pub first_control: FarPointer,
    /// Not nought while the keys move between the window's controls.
    pub keyboard_nav: i8,
    /// Where the window's OK button is.
    pub ok_button: FarPointer,
    /// Where the window's Cancel button is.
    pub cancel_button: FarPointer,
}

/// The part of a window object every window of the game has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GameWindow {
    pub relayout: Handler,
}

/// The frame of a child window: the map, a colony, Europe.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChildWindow {
    /// The size of the pictures the window cuts out of its sheet.
    pub tile_width: i16,
    pub tile_height: i16,
    /// Not nought while the preferences keep where the window was left.
    pub saves_placement: i8,
    pub repaint: Handler,
    /// The routine the window calls when its size has changed.
    pub resize: Handler,
    pub rect: Rect,
    /// The number the preferences keep the window's placement under.
    pub placement_window: i16,
    /// The timer of the message the title bar shows, or -1 while it shows none.
    pub message_timer: i16,
    /// Not nought once a picture dragged over the window has been let go of.
    pub dropped: i16,
    /// Not nought for a window without a button that makes it small, which may then be
    /// inside a window other than the main one.
    pub without_minimize_button: i8,
    /// How many messages wait to be shown on the title bar.
    pub queued_messages: i16,
}

/// A film being played.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flic {
    /// The routine called each time the film starts over.
    pub loop_hook: Handler,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Menu {
    pub handle: i16,
}

/// A pointer the mouse can show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cursor {
    pub handle: i16,
    /// The number the pointer is kept under.
    pub id: i16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReportWindow {
    pub kind: i16,
    /// The page of a report that runs over more than one.
    pub page: i16,
    /// Not nought while the report runs as a modal window.
    pub is_modal: u8,
    pub previous: Button,
    pub next: Button,
    pub made_buttons: ReportButtons,
    /// The power the report is about.
    pub nation: i16,
    pub labor_rows: LaborRows,
}

/// How many rows the labour report has: one for each speciality and one for the docks'
/// colonists.
pub const LABOR_ROW_COUNT: usize = 29;

/// The labour report's rows: where each is drawn, by its left and top, and how many
/// colonists it counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LaborRows {
    pub lefts: [i16; LABOR_ROW_COUNT],
    pub tops: [i16; LABOR_ROW_COUNT],
    pub counts: [i16; LABOR_ROW_COUNT],
}

/// What a report window shows when it shows no report.
pub const NO_REPORT: i16 = -1;

/// Where the buttons a report made with `new` are, nought for one it has not made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReportButtons {
    pub previous: FarPointer,
    pub next: FarPointer,
    pub extra: FarPointer,
}

impl ReportButtons {
    /// The buttons in the order the report holds them.
    pub fn in_order(&self) -> [FarPointer; 3] {
        [self.previous, self.next, self.extra]
    }
}

/// The original's `get_ctable_1010_ee6f`: the colours a window object draws with.
pub fn get_ctable_1010_ee6f(screen: &Screen) -> FarPointer {
    screen.color_table
}

/// The original's `get_ctable_1040_b1ea`: the colours a window object draws with.
pub fn get_ctable_1040_b1ea(screen: &Screen) -> FarPointer {
    screen.color_table
}

/// The original's `get_ctable_1048_e5f6`: the colours a window object draws with.
pub fn get_ctable_1048_e5f6(screen: &Screen) -> FarPointer {
    screen.color_table
}

/// The original's `get_ctable_1058_c3d9`: the colours a window object draws with.
pub fn get_ctable_1058_c3d9(screen: &Screen) -> FarPointer {
    screen.color_table
}

/// The original's `get_ctable_1060_6b75`: the colours a window object draws with.
pub fn get_ctable_1060_6b75(screen: &Screen) -> FarPointer {
    screen.color_table
}

/// The original's `get_ctable_1060_aa47`: the colours a window object draws with.
pub fn get_ctable_1060_aa47(screen: &Screen) -> FarPointer {
    screen.color_table
}

/// The original's `get_ctable_1060_af34`: the colours a window object draws with.
pub fn get_ctable_1060_af34(screen: &Screen) -> FarPointer {
    screen.color_table
}

/// The original's `get_max_track_size_1060_af79`: the greatest width and height a window may
/// be dragged to.
pub fn get_max_track_size_1060_af79(window: &EventWindow) -> (i16, i16) {
    (window.max_track_width, window.max_track_height)
}

/// The original's `get_min_track_size_1060_af51`: the least width and height a window may be
/// dragged to.
pub fn get_min_track_size_1060_af51(window: &EventWindow) -> (i16, i16) {
    (window.min_track_width, window.min_track_height)
}

/// The original's `set_max_track_size_1038_e1f7`: sets the greatest width and height a window
/// may be dragged to.
pub fn set_max_track_size_1038_e1f7(window: &mut EventWindow, width: i16, height: i16) {
    window.max_track_width = width;
    window.max_track_height = height;
}

/// The original's `set_max_track_size_1050_0d1f`: sets the greatest width and height a window
/// may be dragged to.
pub fn set_max_track_size_1050_0d1f(window: &mut EventWindow, width: i16, height: i16) {
    window.max_track_width = width;
    window.max_track_height = height;
}

/// The original's `set_max_track_size_1060_6197`: sets the greatest width and height a window
/// may be dragged to.
pub fn set_max_track_size_1060_6197(window: &mut EventWindow, width: i16, height: i16) {
    window.max_track_width = width;
    window.max_track_height = height;
}

/// The original's `set_min_track_size_1038_e1d5`: sets the least width and height a window may
/// be dragged to.
pub fn set_min_track_size_1038_e1d5(window: &mut EventWindow, width: i16, height: i16) {
    window.min_track_width = width;
    window.min_track_height = height;
}

/// The original's `set_min_track_size_1048_e130`: sets the least width and height a window may
/// be dragged to.
pub fn set_min_track_size_1048_e130(window: &mut EventWindow, width: i16, height: i16) {
    window.min_track_width = width;
    window.min_track_height = height;
}

/// The original's `set_min_track_size_1060_6175`: sets the least width and height a window may
/// be dragged to.
pub fn set_min_track_size_1060_6175(window: &mut EventWindow, width: i16, height: i16) {
    window.min_track_width = width;
    window.min_track_height = height;
}

/// The original's `set_command_handler_1038_e1ba`: names the routine a window calls for a
/// command of its controls.
pub fn set_command_handler_1038_e1ba(window: &mut EventWindow, handler: Handler) {
    window.command_handler = handler;
}

/// The original's `set_command_handler_1048_e176`: names the routine a window calls for a
/// command of its controls.
pub fn set_command_handler_1048_e176(window: &mut EventWindow, handler: Handler) {
    window.command_handler = handler;
}

/// The original's `set_keyboard_nav_1010_eb29`: says whether the keys move between a window's
/// controls.
pub fn set_keyboard_nav_1010_eb29(window: &mut DialogWindow, keyboard_nav: i8) {
    window.keyboard_nav = keyboard_nav;
}

/// The original's `set_keyboard_nav_1038_e047`: says whether the keys move between a window's
/// controls.
pub fn set_keyboard_nav_1038_e047(window: &mut DialogWindow, keyboard_nav: i8) {
    window.keyboard_nav = keyboard_nav;
}

/// The original's `set_keyboard_nav_1048_deb3`: says whether the keys move between a window's
/// controls.
pub fn set_keyboard_nav_1048_deb3(window: &mut DialogWindow, keyboard_nav: i8) {
    window.keyboard_nav = keyboard_nav;
}

/// The original's `set_keyboard_nav_1058_b992`: says whether the keys move between a window's
/// controls.
pub fn set_keyboard_nav_1058_b992(window: &mut DialogWindow, keyboard_nav: i8) {
    window.keyboard_nav = keyboard_nav;
}

/// The original's `set_keyboard_nav_1060_615c`: says whether the keys move between a window's
/// controls.
pub fn set_keyboard_nav_1060_615c(window: &mut DialogWindow, keyboard_nav: i8) {
    window.keyboard_nav = keyboard_nav;
}

/// The original's `set_relayout_handler_1048_d738`: names the routine a window calls to lay
/// itself out again.
pub fn set_relayout_handler_1048_d738(window: &mut GameWindow, handler: Handler) {
    window.relayout = handler;
}

/// The original's `set_relayout_handler_1050_857d`: names the routine a window calls to lay
/// itself out again.
pub fn set_relayout_handler_1050_857d(window: &mut GameWindow, handler: Handler) {
    window.relayout = handler;
}

/// The original's `call_relayout_handler`: calls the routine a window lays itself out
/// again with, if it has one.
pub fn call_relayout_handler(handlers: &mut impl Handlers, window: &GameWindow) {
    if window.relayout != Handler::NONE {
        handlers.call(window.relayout);
    }
}

/// The original's `call_repaint_handler`: calls the routine a child window paints itself
/// with, if it has one.
pub fn call_repaint_handler(handlers: &mut impl Handlers, window: &ChildWindow) {
    if window.repaint != Handler::NONE {
        handlers.call(window.repaint);
    }
}

/// The original's `call_handler_slot_1894`: tells the routine a child window has for a
/// change of its size, if it has one, how the size changed.
pub fn call_handler_slot_1894(handlers: &mut impl Handlers, window: &ChildWindow, size_code: i16) {
    if window.resize != Handler::NONE {
        handlers.call_with_number(window.resize, size_code);
    }
}

/// The original's `set_repaint_handler_1038_e10b`: names the routine a child window calls to
/// paint itself.
pub fn set_repaint_handler_1038_e10b(window: &mut ChildWindow, handler: Handler) {
    window.repaint = handler;
}

/// The original's `set_repaint_handler_1058_ba08`: names the routine a child window calls to
/// paint itself.
pub fn set_repaint_handler_1058_ba08(window: &mut ChildWindow, handler: Handler) {
    window.repaint = handler;
}

/// The original's `get_window_rect_1058_bcd5`: a child window's area.
pub fn get_window_rect_1058_bcd5(window: &ChildWindow) -> Rect {
    window.rect
}

/// The original's `get_window_rect_1060_61dd`: a child window's area.
pub fn get_window_rect_1060_61dd(window: &ChildWindow) -> Rect {
    window.rect
}

/// The original's `set_handler_574`: names the routine a film calls each time it starts over.
pub fn set_handler_574(flic: &mut Flic, handler: Handler) {
    flic.loop_hook = handler;
}

/// The original's `get_w_0`: the system's handle of a menu.
pub fn get_w_0(menu: &Menu) -> i16 {
    menu.handle
}

/// The original's `get_w_77a`: which report a report window shows.
pub fn get_w_77a(window: &ReportWindow) -> i16 {
    window.kind
}

/// The original's `set_hpage`: sets how far a click beside the thumb of the window's
/// horizontal scroll bar scrolls, unless that is further than the bar's whole range.
pub fn set_hpage(
    system: &mut impl WindowSystem,
    screen: &Screen,
    window: &mut EventWindow,
    page: i16,
) {
    if range_is_at_least(scroll_get_range_ex_1060_adea(system, screen), page) {
        window.horizontal_page = page;
    }
}

/// The original's `eventwin_set_menu`: gives a window object's window a menu, and notes
/// where the menu's object is.
pub fn eventwin_set_menu(
    system: &mut impl WindowSystem,
    screen: &Screen,
    window: &mut EventWindow,
    menu_object: FarPointer,
    menu: &Menu,
) {
    system.set_window_menu(get_win_1060_ab6e(screen), get_w_0(menu));
    window.menu = menu_object;
}

/// The original's `set_vpage`: sets how far a click beside the thumb of the window's
/// vertical scroll bar scrolls, unless that is further than the bar's whole range.
pub fn set_vpage(
    system: &mut impl WindowSystem,
    screen: &Screen,
    window: &mut EventWindow,
    page: i16,
) {
    if range_is_at_least(scroll_get_range_ex_1060_ae1d(system, screen), page) {
        window.vertical_page = page;
    }
}

/// The original's `win_set_client_size_1060_aecf`: resizes a window object's window so
/// that its inside is of a size.
pub fn win_set_client_size_1060_aecf(
    system: &mut impl WindowSystem,
    screen: &Screen,
    width: i16,
    height: i16,
) {
    system.set_client_size(screen.window, width, height);
}

/// The original's `win_set_cursor_1038_e30a`: has the mouse show a pointer over a window
/// object's window.
pub fn win_set_cursor_1038_e30a(system: &mut impl WindowSystem, screen: &Screen, cursor: &Cursor) {
    system.set_window_cursor(screen.window, cursor.handle);
}

/// The original's `win_client_height_1048_e5aa`: how high the inside of a window object's
/// window is.
pub fn win_client_height_1048_e5aa(system: &mut impl WindowSystem, screen: &Screen) -> i16 {
    system.client_height(screen.window)
}

/// The original's `win_client_width_1048_e585`: how wide the inside of a window object's
/// window is.
pub fn win_client_width_1048_e585(system: &mut impl WindowSystem, screen: &Screen) -> i16 {
    system.client_width(screen.window)
}

/// The original's `win_minimize_of`: makes a window object's window an icon.
pub fn win_minimize_of(system: &mut impl WindowSystem, screen: &Screen) {
    system.minimize_window(screen.window);
}

/// The original's `win_move_to_1048_d7e4`: moves a window object's window, keeping its
/// size.
pub fn win_move_to_1048_d7e4(system: &mut impl WindowSystem, screen: &Screen, left: i16, top: i16) {
    system.move_window(screen.window, left, top);
}

/// The original's `port_set_capture`: sends every move and click of the mouse to a window
/// object's window.
pub fn port_set_capture(system: &mut impl WindowSystem, screen: &Screen) {
    system.capture_mouse(get_win_1048_e6d0(screen));
}

/// The original's `port_release_capture`: lets the mouse go again. The system is handed
/// the window object's window and reads nothing of it.
pub fn port_release_capture(system: &mut impl WindowSystem, _screen: &Screen) {
    system.release_mouse();
}

/// The original's `win_redraw_menu_bar`: draws the menu bar of a window that has a menu.
pub fn win_redraw_menu_bar(system: &mut impl WindowSystem, screen: &Screen, window: &EventWindow) {
    if window.menu != FarPointer::NONE {
        system.draw_menu_bar(get_win_1048_e6d0(screen));
    }
}

/// The original's `win_redraw_menu_bar_1008_d7b3`: draws the menu bar of a window that has
/// a menu.
pub fn win_redraw_menu_bar_1008_d7b3(
    system: &mut impl WindowSystem,
    screen: &Screen,
    window: &EventWindow,
) {
    if window.menu != FarPointer::NONE {
        system.draw_menu_bar(get_win_1008_e4e5(screen));
    }
}

/// A size kept within bounds. Where the least is above the greatest, the greatest wins.
fn within_track_bounds(size: i16, least: i16, greatest: i16) -> i16 {
    let at_least = if size < least { least } else { size };
    if at_least > greatest {
        greatest
    } else {
        at_least
    }
}

/// The original's `win_clamp_client_size`: resizes a game window so that its inside is of
/// the size asked for, kept within the sizes the window may be dragged to.
pub fn win_clamp_client_size(
    system: &mut impl WindowSystem,
    screen: &Screen,
    window: &EventWindow,
    width: i16,
    height: i16,
) {
    let (least_width, least_height) = get_min_track_size_1060_af51(window);
    let (greatest_width, greatest_height) = get_max_track_size_1060_af79(window);
    win_set_client_size_1060_aecf(
        system,
        screen,
        within_track_bounds(width, least_width, greatest_width),
        within_track_bounds(height, least_height, greatest_height),
    );
}

/// The original's `win_set_cursor_1060_6275`: keeps a pointer for the mouse to show over a
/// window object's window; `now` not nought shows it at once.
pub fn win_set_cursor_1060_6275(
    system: &mut impl WindowSystem,
    screen: &Screen,
    cursor: &Cursor,
    now: i16,
) {
    system.keep_cursor(screen.window, cursor.handle, now);
}

/// The original's `win_select_palette_1060_b07f`: has a window object's window draw with
/// the palette of a set of colours.
pub fn win_select_palette_1060_b07f(
    system: &mut impl WindowSystem,
    screen: &Screen,
    colors: &ColorTable,
) {
    system.select_palette(screen.window, colors.palette);
}

/// The original's `screen_set_ctable`: has a window object keep where its table of
/// colours is, and has its window draw with the palette of those colours.
pub fn screen_set_ctable(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    colors_at: FarPointer,
    colors: &ColorTable,
) {
    screen.color_table = colors_at;
    win_select_palette_1060_b07f(system, screen, colors);
}

/// What a window of the system is made with: its title, without the zero byte that ends it
/// in the original, its style and its place on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowMaking<'a> {
    pub title: &'a [u8],
    pub style: i16,
    pub place: ScreenBox,
}

/// The original's `Screen_Init`: makes a window object's window anew, closing the one it
/// had, has the new window's events go to the object the original keeps at `object`, and
/// has it draw with the table of colours kept at `colors_at`.
pub fn screen_init(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    object: WindowRef,
    making: &WindowMaking,
    colors_at: FarPointer,
    colors: &ColorTable,
) {
    remake_window(
        system,
        screen,
        object,
        making,
        WindowKind::Drawn,
        WindowRef::NONE,
    );
    screen_set_ctable(system, screen, colors_at, colors);
}

/// The original's `build_window_owned`: as `screen_init` does, with the new window inside
/// the window of the object `owner`.
pub fn build_window_owned(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    object: WindowRef,
    making: &WindowMaking,
    colors_at: FarPointer,
    colors: &ColorTable,
    owner: &Screen,
) {
    let parent = get_win_1060_ab6e(owner);
    remake_window(system, screen, object, making, WindowKind::Drawn, parent);
    screen_set_ctable(system, screen, colors_at, colors);
}

/// The original's `build_movie_window_1060_a56b`: makes a window object's window anew as one
/// that plays films, closing the one it had, and has the new window's events go to the
/// object the original keeps at `object`.
pub fn build_movie_window_1060_a56b(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    object: WindowRef,
    making: &WindowMaking,
) {
    remake_window(
        system,
        screen,
        object,
        making,
        WindowKind::Film,
        WindowRef::NONE,
    );
}

/// The original's `build_movie_window_1060_a5ef`: as `build_movie_window_1060_a56b` does,
/// with the new window inside the window of the object `owner`.
pub fn build_movie_window_1060_a5ef(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    object: WindowRef,
    making: &WindowMaking,
    owner: &Screen,
) {
    let parent = get_win_1060_ab6e(owner);
    remake_window(system, screen, object, making, WindowKind::Film, parent);
}

fn remake_window(
    system: &mut impl WindowSystem,
    screen: &mut Screen,
    object: WindowRef,
    making: &WindowMaking,
    kind: WindowKind,
    parent: WindowRef,
) {
    screen.style = making.style;
    if screen.window != WindowRef::NONE {
        screen.window = system.dispose_window(screen.window);
    }
    screen.window = system.create_window(kind, making.title, making.style, &making.place, parent);
    system.attach_object(screen.window, object);
}

const CHILD_TILE_WIDTH: i16 = 0x3e;
const CHILD_TILE_HEIGHT: i16 = 0x2f;

/// The original's `ColChild_ExtractSprite`: sets the size of the pictures a child window
/// cuts out of its sheet.
pub fn col_child_extract_sprite(child: &mut ChildWindow) {
    child.tile_width = CHILD_TILE_WIDTH;
    child.tile_height = CHILD_TILE_HEIGHT;
}

/// How much wider and higher than its inside a child window is.
const CHILD_FRAME_WIDTH: i16 = 0x14;
const CHILD_FRAME_HEIGHT: i16 = 0x2a;
/// How far left of the window's right edge its title button starts.
const TITLE_BUTTON_WIDTH: i16 = 0x20;
const TITLE_BUTTON_TOP: i16 = 0;
/// Where the inside of a child window starts, and how far it ends from the right and the
/// bottom.
const CHILD_INSIDE_LEFT: i16 = 0xa;
const CHILD_INSIDE_TOP: i16 = 0x20;
const CHILD_INSIDE_MARGIN: i16 = 0xa;

/// The original's `ColChild_ResizeCWin`: resizes a child window to hold an inside of the
/// size asked for, and moves its title button to its new right edge.
pub fn col_child_resize_cwin(
    system: &mut impl WindowSystem,
    screen: &Screen,
    window: &EventWindow,
    child: &mut ChildWindow,
    title_button: &Control,
    inside_width: i16,
    inside_height: i16,
) {
    let width = inside_width.wrapping_add(CHILD_FRAME_WIDTH);
    let height = inside_height.wrapping_add(CHILD_FRAME_HEIGHT);
    ctl_move(
        system,
        title_button,
        width.wrapping_sub(TITLE_BUTTON_WIDTH),
        TITLE_BUTTON_TOP,
    );
    child.rect = Rect {
        left: CHILD_INSIDE_LEFT,
        top: CHILD_INSIDE_TOP,
        right: width.wrapping_sub(CHILD_INSIDE_MARGIN),
        bottom: height.wrapping_sub(CHILD_INSIDE_MARGIN),
    };
    win_clamp_client_size(system, screen, window, width, height);
}

/// The menu a popup opens from where no place is asked for.
const FIRST_SUBMENU: i16 = 0;

/// The original's `menu_init`: loads the menu kept under a number into a menu object.
pub fn menu_init(system: &mut impl WindowSystem, menu: &mut Menu, id: i16) {
    menu.handle = system.init_menu(id);
}

/// The original's `cursor_load`: loads the pointer kept under a number into a pointer
/// object, which keeps the number too.
pub fn cursor_load(system: &mut impl WindowSystem, cursor: &mut Cursor, id: i16) {
    cursor.handle = system.load_cursor(id);
    cursor.id = id;
}

/// The original's `menu_insert_1048_e260`: puts an item with an id into a menu at a place.
pub fn menu_insert_1048_e260(
    system: &mut impl WindowSystem,
    menu: &Menu,
    position: i16,
    item: i16,
    text: &[u8],
    id: u16,
) {
    system.insert_menu_item(menu.handle, position, item, text, id);
}

/// The original's `menu_insert_auto`: puts an item into a menu at a place, with the next
/// id the system keeps for such items.
pub fn menu_insert_auto(
    system: &mut impl WindowSystem,
    menu: &Menu,
    position: i16,
    item: i16,
    text: &[u8],
) {
    system.insert_menu_item_with_next_id(menu.handle, position, item, text);
}

/// The original's `track_popup_submenu`: opens the first menu that opens from a menu, at a
/// point of a window object's window.
pub fn track_popup_submenu(
    system: &mut impl WindowSystem,
    screen: &Screen,
    menu: &Menu,
    x: i16,
    y: i16,
) {
    let submenu = submenu_of_1048_e8c1(system, menu, FIRST_SUBMENU);
    system.track_popup_menu(submenu, get_win_1048_e6d0(screen), x, y);
}

/// The original's `track_popup_submenu_1038_e2b5`: opens the menu that opens from a place
/// in a menu, at a point of a window object's window.
pub fn track_popup_submenu_1038_e2b5(
    system: &mut impl WindowSystem,
    screen: &Screen,
    menu: &Menu,
    submenu_position: i16,
    x: i16,
    y: i16,
) {
    let submenu = submenu_of_1038_e55f(system, menu, submenu_position);
    system.track_popup_menu(submenu, get_win_1038_e372(screen), x, y);
}

const SMALL_DESKTOP_WIDTH: i16 = 0x280;
const SMALL_DESKTOP_HEIGHT: i16 = 0x1e0;
const TALLEST_FRAME_KEPT_ON_SCREEN: i16 = 0x1ca;
const TALLEST_FRAME_NOT_RAISED: i16 = 0x1c0;
const RAISED_TOP: i16 = -10;

/// The original's `ColChild_Center`: puts a child window in the middle of the screen. On
/// the small desktop a window larger than the desktop is instead moved so that its frame
/// begins at the screen's left edge, and at the top edge where the frame is taller than
/// fits; a frame that fits is put at the top, or a little above it if it is nearly too
/// tall.
pub fn col_child_center(
    system: &mut impl WindowSystem,
    port: &Port,
    screen: &Screen,
    frame: &ChildWindow,
) {
    let desktop = system.desktop_size();
    let is_larger_than_small_desktop = rect_width_1048_d69b(&desktop) == SMALL_DESKTOP_WIDTH
        && (port_width_1048_d4f6(port) > SMALL_DESKTOP_WIDTH
            || port_height_1048_d7c5(port) > SMALL_DESKTOP_HEIGHT);
    if !is_larger_than_small_desktop {
        win_center_1048_d80b(system, screen);
        return;
    }
    let frame_height = rect_height_1048_d6ba(&frame.rect);
    let top = if frame_height > TALLEST_FRAME_KEPT_ON_SCREEN {
        frame.rect.top.wrapping_neg()
    } else if frame_height > TALLEST_FRAME_NOT_RAISED {
        RAISED_TOP
    } else {
        0
    };
    win_move_to_1048_d7e4(system, screen, frame.rect.left.wrapping_neg(), top);
}

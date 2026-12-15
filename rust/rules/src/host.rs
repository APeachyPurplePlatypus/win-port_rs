//! What the rules ask of the program around them.

use crate::control::{Hotkey, ImageButtonLook};
use crate::control_chain::Controls;
use crate::drawing::{Font, Port, Sprite};
use crate::event_table::{EventTable, Handler};
use crate::far_pointer::FarPointer;
use crate::files::DiskFile;
use crate::game::Game;
use crate::game_setup_dialogs::ChoiceWindow;
use crate::modal_loop::ModalWindow;
use crate::opening::Opening;
use crate::popup::Popup;
use crate::row_wipe::WipePass;
use crate::screen_area::{Rect, ScreenBox};
use crate::system_resources::{ResourceKind, ResourceRef};
use crate::window_classes::ChildWindowParts;
use crate::window_ref::{ColorTable, Screen, WindowRef};

/// The kinds of window the game makes in the system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowKind {
    /// A window that the game draws in itself.
    Drawn,
    /// A window that plays films.
    Film,
}

/// Shows the player one of the game's messages and returns the player's answer.
pub trait MessageBoard {
    /// `text_key` names an entry of the game's text file. `original_argument` is the second
    /// argument the 1995 code gives its message routine; what it selects is not established
    /// yet, so it is passed through unchanged.
    fn show_message(&mut self, text_key: &str, original_argument: i16) -> i16;
}

/// How long the program has been running.
pub trait TickClock {
    /// The count the original reads when it reseeds its random numbers from elapsed time.
    fn ticks(&mut self) -> i32;
}

/// Asks [`WindowSystem::is_key_pressed`] whether the shift key is down.
pub const KEY_KIND_SHIFT: i16 = 0x100;
/// Asks [`WindowSystem::is_key_pressed`] whether the control key is down.
pub const KEY_KIND_CONTROL: i16 = 0x200;
/// Asks [`WindowSystem::is_key_pressed`] whether a key is among the waiting events, which
/// are all handled in the asking.
pub const KEY_KIND_WAITING: i16 = 0x400;

/// The windows, menus, fonts, keys and mouse of the system the game runs on, and the events
/// waiting for them.
pub trait WindowSystem {
    /// Handles every event that is waiting.
    fn do_all_tasks(&mut self);
    /// Handles one waiting event. What the number given back says is not established yet.
    fn do_task(&mut self) -> i16;
    /// Handles one waiting event while a window's modal loop runs, giving whatever the event
    /// calls the game and that window, through which a handler ends the loop.
    fn do_modal_task(&mut self, game: &mut Game, window: &mut impl ModalWindow) -> i16;
    /// Handles one waiting event while a popup waits for its answer, giving whatever the
    /// event calls the game, the controls and the popup, through which a handler answers it.
    fn do_popup_task(&mut self, game: &mut Game, controls: &mut Controls, popup: &mut Popup)
        -> i16;
    /// Handles one waiting event while a dialog that sets a game up waits for one of its
    /// buttons, giving whatever the event calls the game and that dialog, through which a
    /// button ends the dialog.
    fn do_choice_task(&mut self, game: &mut Game, dialog: &mut impl ChoiceWindow) -> i16;
    /// Handles one waiting event while a picture is dragged over a child window, giving
    /// whatever the event calls the game and that window, through which a handler ends the
    /// drag.
    fn do_drag_task(&mut self, game: &mut Game, window: &mut ChildWindowParts) -> i16;
    /// Handles one waiting event while the game waits for a window to be sent away, giving
    /// whatever the event calls the game, with the handlers of that window in `table` and
    /// those of the backdrop in the game, through which a handler says the dialog is done.
    fn do_dialog_task(&mut self, game: &mut Game, table: &EventTable) -> i16;
    /// Handles one waiting event while the opening plays, giving whatever the event calls,
    /// the opening's timer among them, the game and the opening, through which the timer
    /// ends it.
    fn do_opening_task(&mut self, game: &mut Game, opening: &mut Opening) -> i16;
    /// Stops the window that owns a system's window from taking input, where there is one.
    fn disable_parent(&mut self, window: WindowRef);
    /// Lets the window that owns a system's window take input again, where there is one.
    fn enable_parent(&mut self, window: WindowRef);
    /// Throws away the keys and clicks that are waiting.
    fn flush_input(&mut self);
    fn wait_ticks(&mut self, ticks: i16);
    fn show_window(&mut self, window: WindowRef);
    fn hide_window(&mut self, window: WindowRef);
    /// Gives the keyboard to a window.
    fn set_focus(&mut self, window: WindowRef);
    /// Puts a window in the middle of the screen, shifted by the two numbers.
    fn center_window(&mut self, window: WindowRef, x_shift: i16, y_shift: i16);
    fn enable_window(&mut self, window: WindowRef, takes_input: bool);
    /// Sets the colour behind a window by its number in the palette.
    fn set_background(&mut self, window: WindowRef, color: u8);
    /// `title` is the text without the zero byte that ends it in the original.
    fn set_window_title(&mut self, window: WindowRef, title: &[u8]);
    /// Says that an area of a window needs no painting. `area` is `None` where the
    /// original hands the system no area.
    fn validate_rect(&mut self, window: WindowRef, area: Option<&Rect>);
    /// Closes a window, and gives what the original keeps in its place afterwards.
    fn dispose_window(&mut self, window: WindowRef) -> WindowRef;
    /// Makes a window of a kind, with a title given without the zero byte that ends it in the
    /// original, in a style of the game's, over a place on the screen, inside `parent` or
    /// none. Gives the window.
    fn create_window(
        &mut self,
        kind: WindowKind,
        title: &[u8],
        style: i16,
        place: &ScreenBox,
        parent: WindowRef,
    ) -> WindowRef;
    /// Has a window's events go to the window object the original keeps at `object`.
    fn attach_object(&mut self, window: WindowRef, object: WindowRef);
    /// Has a window's messages pass through the game's own handler of a window object's
    /// messages, to the window object the original keeps at `object`.
    fn subclass_window(&mut self, window: WindowRef, object: WindowRef);
    /// Has a window's messages pass through the game's own handler of a dialog's messages,
    /// to the window object the original keeps at `object`.
    fn subclass_dialog(&mut self, window: WindowRef, object: WindowRef);
    /// Has a window's messages pass through the game's own handler of a drawing port's
    /// messages, to the game window object the original keeps at `object`.
    fn subclass_port(&mut self, window: WindowRef, object: WindowRef);
    fn set_window_icon(&mut self, window: WindowRef, icon: i16);
    /// Sets how much of the top of a window the mouse drags it by.
    fn set_drag_height(&mut self, window: WindowRef, drag_height: i16);
    /// Not nought for a window that is shown as an icon.
    fn is_window_minimized(&mut self, window: WindowRef) -> i16;
    /// Shows a control by the handle of its own window.
    fn show_control(&mut self, control_window: i16);
    fn hide_control(&mut self, control_window: i16);
    /// Asks for a control to be painted again.
    fn invalidate_control(&mut self, control_window: i16);
    /// The handle of the menu that opens from a place in a menu.
    fn sub_menu(&mut self, menu: i16, position: i16) -> u16;
    fn delete_menu_item(&mut self, menu: i16, position: i16, item: i16);
    /// Lets an item of a menu be chosen where `enable` is not nought.
    fn enable_menu_item(&mut self, menu: i16, item_id: u32, enable: i8);
    /// Answers for one of the `KEY_KIND` numbers; what it answers for another is not
    /// established.
    fn is_key_pressed(&mut self, kind: i16) -> i16;
    /// Where the mouse is in a window: across, then down.
    fn mouse_position(&mut self, window: WindowRef) -> (i16, i16);
    /// Whether the left or the right mouse button was let go, among the events waiting
    /// for a window or, for no window, among them all. `remove` not nought takes the
    /// mouse events looked at out of those waiting; `wait` not nought keeps looking until
    /// the button is let go.
    fn wait_mouse_button(&mut self, window: WindowRef, left: bool, remove: i8, wait: i8) -> i16;
    /// The least and the greatest place of one of a window's two scroll bars.
    fn scroll_range(&mut self, window: WindowRef, is_vertical: bool) -> (i16, i16);
    /// How wide a text is in a font. `text` is without the zero byte that ends it in the
    /// original.
    fn text_length(&mut self, font: i16, text: &[u8]) -> i16;
    fn line_height(&mut self, font: i16) -> i16;
    /// Makes a font of one of the game's kinds at a height, and gives its handle.
    fn type_font(&mut self, kind: i16, height: i16) -> i16;
    /// How tall the letters of a font are.
    fn text_height(&mut self, font: i16) -> i16;
    /// Lets go of a font the system made.
    fn release_font(&mut self, font: i16);
    /// Lets go of a mouse pointer the system made.
    fn destroy_cursor(&mut self, cursor: i16);
    /// Lets go of a menu the system made.
    fn destroy_menu(&mut self, menu: i16);
    /// Closes the window of a control of the given kind.
    fn close_control(&mut self, kind: i16, control_window: i16);
    /// Lets go of a push button's window.
    fn dispose_button(&mut self, control_window: i16);
    /// Lets go of a check box's window.
    fn dispose_check_box(&mut self, control_window: i16);
    /// Lets go of a region's window.
    fn dispose_region(&mut self, control_window: i16);
    /// Lets go of a scroll bar's window.
    fn release_scroll_bar(&mut self, control_window: i16);
    /// Lets go of an edit box's window.
    fn release_edit_box(&mut self, control_window: i16);
    /// Lets go of a list box's window.
    fn release_list_box(&mut self, control_window: i16);
    /// Lets go of the window of a button that shows pictures.
    fn release_image_button(&mut self, control_window: i16);
    fn desktop_size(&mut self) -> Rect;
    /// Not nought while the left mouse button is held down.
    fn is_left_button_down(&mut self) -> i16;
    /// Not nought while the right mouse button is held down.
    fn is_right_button_down(&mut self) -> i16;
    /// Not nought for a window that fills the screen.
    fn is_window_maximized(&mut self, window: WindowRef) -> i16;
    fn maximize_window(&mut self, window: WindowRef);
    /// Gives a window that fills the screen or is shown as an icon its own size back.
    fn restore_window(&mut self, window: WindowRef);
    /// Moves and sizes a window to an area. `area` is `None` where the original hands
    /// the system no area.
    fn fit_window(&mut self, window: WindowRef, area: Option<&Rect>);
    /// The inside of the window a window is in.
    fn parent_size(&mut self, window: WindowRef) -> Rect;
    fn window_size(&mut self, window: WindowRef) -> Rect;
    /// Sets the pointer the mouse shows over a window; `now` not nought shows it at once.
    fn set_cursor(&mut self, window: WindowRef, cursor: i16, now: i16);
    /// Sets the pointer the mouse shows over a window to the one the program keeps under
    /// a number.
    fn set_cursor_by_id(&mut self, window: WindowRef, cursor_id: i16);
    /// Gives an item of a menu a new text. `text` is without the zero byte that ends it
    /// in the original.
    fn set_menu_item_text(&mut self, menu: i16, item_id: i32, text: &[u8]);
    /// Gives the keyboard to the control at `control`, or to the first after it in
    /// `controls` that can take it. `window` is the window of the controls' window object.
    fn focus_at_or_after(&mut self, window: WindowRef, controls: &Controls, control: FarPointer);
    /// Sets the least and the greatest place of a scroll bar that is a control.
    fn set_scroll_bar_range(&mut self, control_window: i16, least: i16, greatest: i16);
    /// Sets the place the thumb of a scroll bar that is a control shows.
    fn set_scroll_bar_place(&mut self, control_window: i16, place: i16);
    /// Moves a control that has a window of its own, keeping its size.
    fn move_control(&mut self, control_window: i16, x: i16, y: i16);
    /// Gives a window a menu.
    fn set_window_menu(&mut self, window: WindowRef, menu: i16);
    /// Shows the menu bar again where the system hides it behind a screen.
    fn show_menu_bar(&mut self);
    /// Hides the menu bar behind a screen, where the system can.
    fn hide_menu_bar(&mut self);
    /// Resizes a window so that its inside is of a size.
    fn set_client_size(&mut self, window: WindowRef, width: i16, height: i16);
    /// Keeps a pointer for the mouse to show over a window and shows it now, unless the
    /// pointer is none.
    fn set_window_cursor(&mut self, window: WindowRef, cursor: i16);
    /// Keeps a pointer for the mouse to show over a window, unless the pointer is none;
    /// `now` not nought shows it at once.
    fn keep_cursor(&mut self, window: WindowRef, cursor: i16, now: i16);
    /// Has a window draw with a palette, where the screen draws through one.
    fn select_palette(&mut self, window: WindowRef, palette: u16);
    /// Sets the text of a control's own window, given without the zero byte that ends
    /// it in the original.
    fn set_control_text(&mut self, control_window: i16, text: &[u8]);
    /// The area a line of text takes in the font of the system's controls, from a place
    /// on.
    fn text_row_area(&mut self, text: &[u8], x: i16, y: i16) -> Rect;
    /// Copies the text of a control's own window into `text`, ended by a zero byte.
    fn copy_window_text(&mut self, control_window: i16, text: &mut [u8]);
    /// Copies a line of a list box's own window into `text`, ended by a zero byte.
    fn copy_list_line(&mut self, list_window: i16, line: i16, text: &mut [u8]);
    /// Copies the line picked in a list box's own window into `text`, ended by a zero
    /// byte.
    fn copy_picked_list_line(&mut self, list_window: i16, text: &mut [u8]);
    /// Adds a line to the end of a list box's own window.
    fn add_list_line(&mut self, list_window: i16, text: &[u8]);
    /// Sets how many letters an edit box that is a control takes.
    fn set_edit_limit(&mut self, control_window: i16, limit: i16);
    /// How high the inside of a window is.
    fn client_height(&mut self, window: WindowRef) -> i16;
    /// How wide the inside of a window is.
    fn client_width(&mut self, window: WindowRef) -> i16;
    fn minimize_window(&mut self, window: WindowRef);
    /// Moves a window, keeping its size.
    fn move_window(&mut self, window: WindowRef, left: i16, top: i16);
    /// Sends every move and click of the mouse to a window, wherever the mouse is.
    fn capture_mouse(&mut self, window: WindowRef);
    /// Ends what `capture_mouse` began, whichever window it was for.
    fn release_mouse(&mut self);
    fn draw_menu_bar(&mut self, window: WindowRef);
    /// Loads the menu kept under a number and gives its handle.
    fn init_menu(&mut self, id: i16) -> i16;
    /// Loads the pointer kept under a number and gives its handle.
    fn load_cursor(&mut self, id: i16) -> i16;
    /// Puts an item with an id into a menu at a place.
    fn insert_menu_item(&mut self, menu: i16, position: i16, item: i16, text: &[u8], id: u16);
    /// Puts an item into a menu at a place, with the next id the system keeps for such
    /// items.
    fn insert_menu_item_with_next_id(&mut self, menu: i16, position: i16, item: i16, text: &[u8]);
    /// Puts an item with an id at the end of a menu.
    fn append_menu_item(&mut self, menu: i16, text: &[u8], id: u16);
    /// Puts an item with an id at the end of the menu that opens from a place in a menu,
    /// the places counted from one.
    fn append_sub_menu_item(&mut self, menu: i16, position: i16, text: &[u8], id: u16);
    /// Takes the item with an id out of a menu.
    fn delete_menu_item_by_id(&mut self, menu: i16, id: u16);
    /// Opens a menu at a point of a window and waits for a choice.
    fn track_popup_menu(&mut self, menu: u16, window: WindowRef, x: i16, y: i16);
    /// The least and the greatest place of a scroll bar's thumb.
    fn scroll_bar_range(&mut self, control_window: i16) -> (i16, i16);
    /// Stops the timer that watches for the system running low on memory.
    fn disable_low_memory_check(&mut self);
    /// Stops one of the game's timers.
    fn reset_timer(&mut self, timer: i16);
    /// Starts one of the game's timers, which calls `routine` every `interval` milliseconds,
    /// `count` times or, for a count below nought, until it is stopped, and gives which
    /// timer it is.
    fn start_timer(&mut self, routine: Handler, interval: i16, count: i16) -> i16;
}

/// The routines a window object names to be called back: for laying itself out, painting
/// itself, and the like.
pub trait Handlers {
    fn call(&mut self, handler: Handler);
    /// Calls a routine that is given one number.
    fn call_with_number(&mut self, handler: Handler, number: i16);
}

/// What the game's drawing ports are copied to and from.
pub trait Drawing {
    /// Copies the `source` area of a drawing port onto a window object's window, to where
    /// `destination` begins.
    fn copy_to_screen(&mut self, port: &Port, screen: &Screen, source: &Rect, destination: &Rect);
    /// Copies the `source` area of one drawing port onto the `destination` area of
    /// another.
    fn copy_to_port(&mut self, from: &Port, onto: &Port, source: &Rect, destination: &Rect);
    /// Makes `color` the colour that text and lines are drawn in from now on.
    fn set_text_color(&mut self, color: u8);
    /// Writes `text`, given without the zero byte that ends it in the original, on a
    /// drawing port at a place the `alignment` says how to read.
    fn draw_text(&mut self, port: &Port, font: &Font, text: &[u8], x: i16, y: i16, alignment: i16);
    /// Fills an area of a drawing port with one colour.
    fn fill_area(&mut self, port: &Port, area: &Rect, color: i16);
    /// Draws a line on a drawing port from one point to another, given as an area's
    /// left and top and its right and bottom.
    fn draw_line(&mut self, port: &Port, ends: &Rect);
    /// Sets one dot of a drawing port to a colour.
    fn set_pixel(&mut self, port: &Port, x: i16, y: i16, color: i16);
    /// The colour of one dot of a drawing port whose surface is held.
    fn color_at(&mut self, port: &Port, x: i16, y: i16) -> u8;
    /// Draws a picture on a drawing port at a place, and gives the area it drew on.
    fn draw_sprite(&mut self, sprite: &Sprite, port: &Port, x: i16, y: i16) -> Rect;
    /// Draws the shape of a picture on a drawing port at a place, all in one colour that
    /// `mode` chooses, and gives the area it drew on.
    fn draw_sprite_shape(&mut self, sprite: &Sprite, port: &Port, x: i16, y: i16, mode: u8)
        -> Rect;
    /// Draws a raised or sunken edge around an area of a drawing port, `depth` deep, in a
    /// light and a dark colour.
    fn frame_info_rect(&mut self, port: &Port, area: &Rect, depth: i16, light: i16, dark: i16);
    /// Draws the outline of an area on a drawing port.
    fn draw_rect(&mut self, port: &Port, area: &Rect);
    /// Draws the outline of an area on a drawing port with a raised edge inside it, and
    /// leaves the colour lines are drawn in as it was.
    fn draw_raised_rect(&mut self, port: &Port, area: &Rect);
    /// Draws the outline of an area on a drawing port with a sunken edge inside it, and
    /// leaves the colour lines are drawn in as it was.
    fn draw_inset_rect(&mut self, port: &Port, area: &Rect);
    /// Keeps what is drawn on a drawing port inside an area, until the clip is reset.
    fn set_clip(&mut self, port: &Port, area: &Rect);
    /// Lets what is drawn on a drawing port reach all of it again.
    fn reset_clip(&mut self, port: &Port);
    /// Sets `count` colours of the game's palette from the one numbered `first`, from
    /// `colors`, three bytes to a colour: red, green and blue. Colours past the palette's
    /// last are not set.
    fn fill_game_palette(&mut self, first: i16, count: i16, colors: &[u8]);
    /// Sets the colour of the game's palette numbered `index` from its red, green and blue.
    fn set_game_palette_color(&mut self, index: i16, red: u8, green: u8, blue: u8);
    /// Copies `count` colours of the palette of `colors` from the one numbered `first` into
    /// `into`, three bytes to a colour: red, green and blue.
    fn copy_palette_colors(&mut self, colors: &ColorTable, first: i16, count: i16, into: &mut [u8]);
    /// Shows on a window, from the middle of an area outwards and `step` pixels a side at a
    /// time, the area of the surface `uncovered` in place of the surface `covering`, whose
    /// two halves are pushed aside. The area is placed on the window at `offset`.
    fn open_curtain(
        &mut self,
        covering: WindowRef,
        uncovered: WindowRef,
        window: WindowRef,
        area: &Rect,
        offset: (i16, i16),
        step: i16,
    );
    /// Draws pictures from now on at `numerator` parts in `denominator` of their size.
    fn set_sprite_scale(&mut self, numerator: i16, denominator: i16);
    /// Lets go of the surface a drawing port has and makes the port anew over an area;
    /// with no area, or one without width or height, the port is left without a surface.
    /// Gives 1, or 0 when the system has no surface for the area.
    fn init_port(&mut self, port: &mut Port, area: Option<&Rect>) -> i16;
    /// As `init_port` does over an area of a width and a height that starts at the
    /// origin.
    fn init_port_sized(&mut self, port: &mut Port, width: i16, height: i16) -> i16;
    /// Holds a drawing port's surface in place and gives the port where its pixels and its
    /// rows are, so that they can be read and written directly, as the original's
    /// `MSLockGraf` does. A port already held is left as it is.
    fn lock_port(&mut self, port: &mut Port);
    /// Lets a surface held by `lock_port` go, as the original's `MSUnlockGraf` does.
    fn unlock_port(&mut self, port: &mut Port);
    /// Loads one of the game's pictures into a drawing port, which gets a surface of the
    /// picture's size, and puts `color_count` of the picture's colours from `first_color`
    /// on into the colours kept at `colors`. Gives 0 when the picture cannot be loaded.
    fn load_picture(
        &mut self,
        port: &mut Port,
        picture: i16,
        first_color: i16,
        color_count: i16,
        colors: FarPointer,
    ) -> i16;
    /// Has a drawing port's surface take the colours kept at `colors`, where they are
    /// not the ones it took last.
    fn sync_port_colors(&mut self, port: &mut Port, colors: FarPointer);
    /// Lets go of all a drawing port holds, as the original does when a port ceases to
    /// be.
    fn dispose_port(&mut self, port: &mut Port);
    /// Cuts a picture out of a drawing port: what is at `x` and `y`, `width` wide and
    /// `height` high, with the colour `transparent` left out of it.
    #[allow(clippy::too_many_arguments)]
    fn extract_sprite(
        &mut self,
        sprite: &mut Sprite,
        from: &Port,
        transparent: u8,
        x: i16,
        y: i16,
        width: i16,
        height: i16,
    );
    /// The size pictures are drawn at now, as a numerator and a denominator.
    fn sprite_scale(&mut self) -> (i16, i16);
    /// Fills all of a drawing port with one colour.
    fn fill_port(&mut self, port: &Port, color: i16);
    /// Puts one picture over another at its origin: the other keeps its pixels where the
    /// picture is see-through, and its area grows to hold both.
    fn copy_sprite_onto(&mut self, from: &Sprite, onto: &mut Sprite);
    /// Puts one picture over another with its origin at `x` and `y` of the other, as
    /// `copy_sprite_onto` does at the other's origin.
    fn copy_sprite_onto_at(&mut self, from: &Sprite, onto: &mut Sprite, x: i16, y: i16);
    /// Loads one of the game's pictures, by its number among the program's resources.
    fn init_sprite(&mut self, sprite: &mut Sprite, resource: i16);
    /// Sets colours of the game's palette from one of the game's colour resources, by its
    /// number among the program's resources, as the original's `CTable_Init` does on it.
    fn load_game_palette(&mut self, resource: i16);
    /// Makes a picture `width` wide and `height` high, all of one colour.
    fn init_sprite_sized(&mut self, sprite: &mut Sprite, width: i16, height: i16, color: u8);
    /// Lets go of all a picture holds, as the original does when a picture of a routine's
    /// own ceases to be.
    fn dispose_sprite(&mut self, sprite: &mut Sprite);
    /// Changes every pixel of one colour in a picture into another colour.
    fn change_sprite_color(&mut self, sprite: &mut Sprite, from: u8, to: u8);
    /// Sets the point of a picture that lands on the place it is drawn at.
    fn set_hot_spot(&mut self, sprite: &mut Sprite, x: i16, y: i16);
    /// The area of a drawing port that what is drawn on it is kept inside.
    fn clip(&mut self, port: &Port) -> Rect;
    /// Makes a palette of the system's colours, as the original does for each colour
    /// table it makes, and gives its handle.
    fn make_palette(&mut self) -> u16;
    /// Lets go of a palette that `make_palette` made.
    fn delete_palette(&mut self, palette: u16);
    /// The point of a picture that lands on the place it is drawn at, across then down.
    fn hot_spot(&mut self, sprite: &Sprite) -> (i16, i16);
    /// Brings one pass of a wipe from one drawing port's pixels onto another's.
    fn wipe_rows_pass(&mut self, pass: &WipePass);
}

/// The maker of the controls that the system draws and runs itself.
pub trait SystemControls {
    /// Makes a push button over an area of the window that is being set up, for the
    /// button object the original keeps at `button`, with a title given without the zero
    /// byte that ends it in the original, shown where `shown` is not nought. Gives the
    /// handle of the button's own window in the system.
    fn init_button(&mut self, area: &Rect, button: FarPointer, title: &[u8], shown: i16) -> u16;
    /// Makes a button that shows pictures at a place of the window that is being set up,
    /// for the button object the original keeps at `button`, shown where `shown` is not
    /// nought. Gives the handle of the button's own window in the system.
    fn init_image_button(&mut self, button: FarPointer, look: &ImageButtonLook, shown: i16) -> u16;
    /// Makes a scroll bar over an area of the window that is being set up, for the bar
    /// object the original keeps at `bar`, in a style of the system's, shown where
    /// `shown` is not nought. Gives the handle of the bar's own window in the system.
    fn init_scroll_bar(&mut self, area: &Rect, bar: FarPointer, style: u32, shown: i16) -> u16;
    /// Makes a region that takes clicks over an area of the window that is being set up,
    /// for the region object the original keeps at `region`, and gives its handle.
    fn init_region(&mut self, area: &Rect, region: FarPointer) -> u16;
    /// Makes a check box with a text beside it, as `init_button` makes a button.
    fn init_check_box(
        &mut self,
        area: &Rect,
        check_box: FarPointer,
        text: &[u8],
        shown: i16,
    ) -> u16;
    /// Makes a box to type in, as `init_scroll_bar` makes a scroll bar.
    fn init_edit_box(&mut self, area: &Rect, edit_box: FarPointer, style: u32, shown: i16) -> u16;
    /// Makes a list of lines to pick from, for the list object the original keeps at
    /// `list_box`, shown where `shown` is not nought, and gives its handle.
    fn init_list_box(&mut self, area: &Rect, list_box: FarPointer, shown: i16) -> u16;
    /// Makes a button for each of `names` in `columns` columns over an area of the window
    /// that is being set up, for the set of buttons the original keeps at `radio_set`,
    /// shown where `shown` is not nought. `count` holds how many names there are, and the
    /// system writes back how many buttons it made. Gives the handle of the memory the
    /// buttons are kept in.
    #[allow(clippy::too_many_arguments)]
    fn build_radio_buttons(
        &mut self,
        count: &mut i16,
        area: &Rect,
        columns: i16,
        radio_set: FarPointer,
        names: &[&[u8]],
        shown: i16,
    ) -> i16;
    /// Where the memory of a handle of the system is, while it is held there; nowhere for
    /// no handle.
    fn lock_memory(&mut self, handle: i16) -> FarPointer;
    /// Lets go of the hold on the memory of a handle of the system.
    fn unlock_memory(&mut self, handle: i16);
    /// Lets go of a set of `count` buttons of which one is picked, kept in the memory of
    /// `handle`.
    fn dispose_radio_buttons(&mut self, count: i16, handle: i16);
    /// The handle of the window of the button at `place` of a set, read from the memory at
    /// `buttons` that the system keeps the set's buttons in.
    fn radio_button_window(&mut self, buttons: FarPointer, place: i16) -> i16;
    /// The key that picks the button at `place` of a set, read as `radio_button_window`
    /// reads its window.
    fn radio_button_hotkey(&mut self, buttons: FarPointer, place: i16) -> Hotkey;
    /// Presses the push button whose window is `button_window`, as a click on it does.
    fn push_button(&mut self, button_window: i16);
    /// Clicks the check box whose window is `check_box_window`, as a click on it does.
    fn click_check_box(&mut self, check_box_window: i16);
    /// Picks the button of a set whose window is `button_window`, as a click on it does.
    fn click_radio_button(&mut self, button_window: i16);
}

/// The player of the music on the game's disc.
pub trait CdPlayer {
    /// How far into the track the player is, in minutes and seconds, or nothing when it
    /// cannot say.
    fn cd_time(&mut self) -> Option<(i16, i16)>;
    /// How many tracks the disc in the drive has, or -1 when the player cannot say.
    fn cd_track_count(&mut self) -> i16;
    /// Plays a track of the disc in the drive; 1 when it started and 0 when it did not.
    fn play_cd_track(&mut self, track: u8) -> i32;
    /// Stops the disc.
    fn close_cd(&mut self);
    /// Pauses the track being played.
    fn pause_cd(&mut self);
    /// Goes on with a track paused.
    fn unpause_cd(&mut self);
    /// Opens the drive's tray.
    fn open_cd_tray(&mut self);
    /// Closes the drive's tray.
    fn close_cd_tray(&mut self);
    /// Has the player call the game's `LoadTray` each time a track it plays ends.
    fn call_load_tray_when_a_track_ends(&mut self);
}

/// The player of the sounds the game keeps in files.
pub trait SoundPlayer {
    /// Plays the sound a file of the game holds.
    fn play_sound(&mut self, file_name: &str);
}

/// The files the game reads and writes, as the original's own file calls reach them.
/// Each call but the size answers 1 when it worked and 0 when it did not.
pub trait FileSystem {
    /// Opens a file that exists, for writing too where that is allowed, and notes in
    /// `file` how it is open. `name` is without the zero byte that ends it in the
    /// original.
    fn open_file(&mut self, name: &[u8], file: &mut DiskFile) -> i16;
    /// Makes a new, empty file in place of any of that name, open for writing.
    fn create_file(&mut self, name: &[u8], file: &mut DiskFile) -> i16;
    fn close_file(&mut self, file: &mut DiskFile) -> i16;
    /// Fills `buffer` from where the file is at, and moves on by as much.
    fn read_file(&mut self, file: &DiskFile, buffer: &mut [u8]) -> i16;
    /// Puts `bytes` where the file is at, and moves on by as much.
    fn write_file(&mut self, file: &DiskFile, bytes: &[u8]) -> i16;
    /// Moves where the file is at by `offset` bytes, forwards or back.
    fn seek_file(&mut self, file: &DiskFile, offset: i32) -> i16;
    /// How many bytes the file has; 0 for a file that is not open.
    fn file_size(&mut self, file: &DiskFile) -> i32;
    /// Reads from a file of text into `line` up to the line's end, keeping no carriage
    /// return, at most `most` bytes, and puts a zero byte after them. Answers 0 for a file
    /// that is not open or a read that failed.
    fn read_text_line(&mut self, file: &DiskFile, line: &mut [u8], most: i16) -> i16;
}

/// The runtime library's streams of files, which the original opens by a path and a mode
/// such as `rb`.
pub trait Streams {
    /// Opens the file at `path` in `mode`, and gives where its stream is, or nowhere when it
    /// cannot be opened. Both are without the zero byte that ends them in the original.
    fn open_stream(&mut self, path: &[u8], mode: &[u8]) -> FarPointer;
    /// Closes a stream that `open_stream` gave.
    fn close_stream(&mut self, stream: FarPointer) -> i16;
}

/// The resources the system keeps for the game: pictures, texts and tables, each of a
/// kind and found by a number or a name.
pub trait Resources {
    /// Finds and loads the resource of a kind with a number; none where there is no such
    /// resource.
    fn resource(&mut self, kind: &ResourceKind, number: i16) -> ResourceRef;
    /// Finds and loads the resource of a kind with a name; none where there is no such
    /// resource. The system writes the name as it looks it up into the caller's own bytes.
    fn named_resource(&mut self, kind: &ResourceKind, name: &mut [u8]) -> ResourceRef;
    /// Holds a loaded resource in place and says where its bytes are.
    fn lock_resource(&mut self, resource: ResourceRef) -> FarPointer;
    fn unlock_resource(&mut self, resource: ResourceRef);
    fn release_resource(&mut self, resource: ResourceRef);
    /// How many bytes a loaded resource has.
    fn resource_size(&mut self, resource: ResourceRef) -> u32;
    /// Copies the bytes that start at a place the system gave into the game's own.
    fn copy_resource_bytes(&mut self, place: FarPointer, into: &mut [u8]);
    /// Opens a file of resources by its name, and gives its handle.
    fn open_resource_file(&mut self, name: &[u8]) -> i16;
    /// Closes a file of resources the system opened.
    fn close_resource_file(&mut self, file: i16);
}

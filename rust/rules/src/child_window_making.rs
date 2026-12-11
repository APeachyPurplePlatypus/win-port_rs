//! Making a child window: its window inside the main window or another, its button that
//! makes it small, its place among the preferences, and the routines it calls.

use crate::control::{set_control_action_1048_d65a, ImageButtonLook};
use crate::control_chain::Controls;
use crate::control_setups::{image_button_init_1048_d532, ControlPlace};
use crate::desktop_backdrop::GAME_PALETTE_AT;
use crate::drawing::port_width_1048_d4f6;
use crate::event_table::{set_on_move, set_on_size, Handler};
use crate::far_pointer::FarPointer;
use crate::game::Game;
use crate::host::{Drawing, SystemControls, WindowSystem};
use crate::screen_area::{Rect, ScreenBox};
use crate::text::{append_text, TERMINATOR};
use crate::window_caption::CHILD_TITLE_BYTES;
use crate::window_classes::ChildWindowParts;
use crate::window_making::{dialog_part_of, game_win_init};
use crate::window_object::{
    col_child_extract_sprite, set_relayout_handler_1048_d738, WindowMaking,
};
use crate::window_placement::{
    game_prefs_get_window, game_prefs_register_window, game_prefs_window_area,
};
use crate::window_ref::{Screen, WindowRef};
use crate::window_system::{
    msdo_all_tasks_1048_d701, msget_size_parent_of, mshide_window_of_1048_d4d5, win_move_to_rect,
    win_set_drag_height_1048_d714,
};

/// Where the original keeps the routines a child window names to be called back:
/// [`crate::placement_handlers::col_child_min_button`],
/// [`crate::placement_handlers::col_child_draw_all`],
/// [`crate::placement_handlers::col_child_on_move`] and
/// [`crate::placement_handlers::col_child_on_size`].
pub const COL_CHILD_MIN_BUTTON: Handler = Handler(0x1048_0c8f);
pub const COL_CHILD_DRAW_ALL: Handler = Handler(0x1048_0d14);
pub const COL_CHILD_ON_MOVE: Handler = Handler(0x1048_0b88);
pub const COL_CHILD_ON_SIZE: Handler = Handler(0x1048_0a3b);

const STYLE_WITH_MINIMIZE_BUTTON: i16 = 0x601;
const STYLE_WITHOUT_MINIMIZE_BUTTON: i16 = 0xc01;
/// How much wider and higher than its inside a child window is.
const FRAME_WIDTH: i16 = 0x14;
const FRAME_HEIGHT: i16 = 0x2a;
/// Where the inside of a child window starts.
const INSIDE_LEFT: i16 = 0xa;
const INSIDE_TOP: i16 = 0x20;
const TITLE_BAR_HEIGHT: i16 = 0x20;
const NO_MESSAGE_TIMER: i16 = -1;
const NEW_PLACEMENT_STATE: i16 = 0;
const NO_ADDED_STYLE: i16 = 0;
/// `without_minimize_button` for a window that keeps its minimize button.
const KEEPS_MINIMIZE_BUTTON: i8 = 0;
const MINIMIZE_BUTTON_ID: i16 = 5;
/// How far left of the window's right edge the button that makes it small starts.
const MINIMIZE_BUTTON_OFFSET: i16 = 0x20;
const MINIMIZE_BUTTON_LOOK: ImageButtonLook = ImageButtonLook {
    x: 0,
    y: 0,
    pressed_picture: 0xcd,
    released_picture: 0xcd,
    first_color: 0x10,
    color_count: 0x18,
};

/// A child window object being made, and where the original keeps it and its button that
/// makes it small.
pub struct NewChildWindow<'a> {
    pub parts: &'a mut ChildWindowParts,
    pub title: &'a mut [u8; CHILD_TITLE_BYTES],
    pub address: WindowRef,
    pub minimize_button_address: FarPointer,
}

/// What a child window is made with. `place` is where the window is and how large its
/// inside is; `style` adds to the style the window is made in.
#[derive(Clone, Copy)]
pub struct ChildWindowLook<'a> {
    pub title: &'a [u8],
    pub placement_window: i16,
    pub place: ScreenBox,
    pub style: i16,
    pub saves_placement: i8,
    pub without_minimize_button: i8,
}

/// The original's `ColChild_InitCWin_style_ncparent`: makes a child window's window, hidden,
/// inside the main window, or inside `parent` when the window has no button that makes it
/// small and a parent is given; gives it that button otherwise; puts it where the
/// preferences keep it, or keeps where it is among them; and names the routines it calls
/// when it is laid out, moved and resized.
///
/// Panics when the title does not fit the window's copy of it, where the original writes
/// past that copy.
pub fn col_child_init_cwin_style_ncparent(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing + SystemControls),
    controls: &mut Controls,
    child: NewChildWindow,
    look: &ChildWindowLook,
    parent: Option<&Screen>,
) {
    let has_minimize_button = look.without_minimize_button == 0;
    note_how_it_is_kept(child.parts, look);
    make_hidden_window(game, host, child.parts, child.address, look, parent);
    if has_minimize_button {
        add_minimize_button(
            host,
            controls,
            child.parts,
            child.address,
            child.minimize_button_address,
        );
    }
    if look.saves_placement != 0 {
        place_as_the_preferences_keep(game, host, &child.parts.window.screen, look);
    }
    msdo_all_tasks_1048_d701(host);
    child.title[0] = TERMINATOR;
    append_text(child.title, look.title, "ColChild_InitCWin_style_ncparent");
    win_set_drag_height_1048_d714(host, &child.parts.window.screen, TITLE_BAR_HEIGHT);
    child.parts.frame.rect = inside_of(&look.place);
    col_child_extract_sprite(&mut child.parts.frame);
    set_relayout_handler_1048_d738(&mut child.parts.window.game, COL_CHILD_DRAW_ALL);
    set_on_move(&mut child.parts.window.table, COL_CHILD_ON_MOVE);
    set_on_size(&mut child.parts.window.table, COL_CHILD_ON_SIZE);
}

/// The original's `ColChild_InitCWin_style_nc`: as `col_child_init_cwin_style_ncparent`
/// does, with no parent.
pub fn col_child_init_cwin_style_nc(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing + SystemControls),
    controls: &mut Controls,
    child: NewChildWindow,
    look: &ChildWindowLook,
) {
    col_child_init_cwin_style_ncparent(game, host, controls, child, look, None);
}

/// The original's `ColChild_InitCWin_nc_parent`: as `col_child_init_cwin_style_ncparent`
/// does, with nothing added to the style of the window's kind, whatever `look.style` is.
pub fn col_child_init_cwin_nc_parent(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing + SystemControls),
    controls: &mut Controls,
    child: NewChildWindow,
    look: &ChildWindowLook,
    parent: Option<&Screen>,
) {
    col_child_init_cwin_style_ncparent(
        game,
        host,
        controls,
        child,
        &without_added_style(look),
        parent,
    );
}

/// The original's `ColChild_InitCWin`: as `col_child_init_cwin_style_nc` does, with
/// nothing added to the style and a minimize button, whatever `look` says of them.
pub fn col_child_init_cwin(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing + SystemControls),
    controls: &mut Controls,
    child: NewChildWindow,
    look: &ChildWindowLook,
) {
    let plain = with_minimize_button(&without_added_style(look));
    col_child_init_cwin_style_nc(game, host, controls, child, &plain);
}

/// The original's `ColChild_InitCWin_nc`: as `col_child_init_cwin_style_nc` does, with
/// nothing added to the style, whatever `look.style` is.
pub fn col_child_init_cwin_nc(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing + SystemControls),
    controls: &mut Controls,
    child: NewChildWindow,
    look: &ChildWindowLook,
) {
    col_child_init_cwin_style_nc(game, host, controls, child, &without_added_style(look));
}

/// The original's `ColChild_InitCWin_style`: as `col_child_init_cwin_style_nc` does, with
/// a minimize button, whatever `look.without_minimize_button` is.
pub fn col_child_init_cwin_style(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing + SystemControls),
    controls: &mut Controls,
    child: NewChildWindow,
    look: &ChildWindowLook,
) {
    col_child_init_cwin_style_nc(game, host, controls, child, &with_minimize_button(look));
}

fn without_added_style<'a>(look: &ChildWindowLook<'a>) -> ChildWindowLook<'a> {
    ChildWindowLook {
        style: NO_ADDED_STYLE,
        ..*look
    }
}

fn with_minimize_button<'a>(look: &ChildWindowLook<'a>) -> ChildWindowLook<'a> {
    ChildWindowLook {
        without_minimize_button: KEEPS_MINIMIZE_BUTTON,
        ..*look
    }
}

fn note_how_it_is_kept(parts: &mut ChildWindowParts, look: &ChildWindowLook) {
    let frame = &mut parts.frame;
    frame.placement_window = look.placement_window;
    frame.saves_placement = look.saves_placement;
    frame.without_minimize_button = look.without_minimize_button;
    frame.message_timer = NO_MESSAGE_TIMER;
    frame.queued_messages = 0;
}

fn make_hidden_window(
    game: &Game,
    host: &mut (impl WindowSystem + Drawing),
    parts: &mut ChildWindowParts,
    address: WindowRef,
    look: &ChildWindowLook,
    parent: Option<&Screen>,
) {
    let (style, owner) = match parent {
        Some(parent) if look.without_minimize_button != 0 => {
            (STYLE_WITHOUT_MINIMIZE_BUTTON, *parent)
        }
        _ if look.without_minimize_button != 0 => (STYLE_WITHOUT_MINIMIZE_BUTTON, game.main_window),
        _ => (STYLE_WITH_MINIMIZE_BUTTON, game.main_window),
    };
    let making = WindowMaking {
        title: look.title,
        style: style | look.style,
        place: ScreenBox {
            width: look.place.width.wrapping_add(FRAME_WIDTH),
            height: look.place.height.wrapping_add(FRAME_HEIGHT),
            ..look.place
        },
    };
    game_win_init(
        host,
        &mut parts.window,
        address,
        &making,
        GAME_PALETTE_AT,
        &game.game_palette,
        &owner,
    );
    mshide_window_of_1048_d4d5(host, &parts.window.screen);
}

fn add_minimize_button(
    host: &mut (impl SystemControls + Drawing),
    controls: &mut Controls,
    parts: &mut ChildWindowParts,
    address: WindowRef,
    button_address: FarPointer,
) {
    let look = ImageButtonLook {
        x: port_width_1048_d4f6(&parts.window.port).wrapping_sub(MINIMIZE_BUTTON_OFFSET),
        ..MINIMIZE_BUTTON_LOOK
    };
    let place = ControlPlace {
        window: &mut parts.window.dialog,
        window_address: dialog_part_of(address),
        address: button_address,
    };
    image_button_init_1048_d532(
        controls,
        host,
        place,
        &parts.window.screen,
        &mut parts.minimize_button,
        MINIMIZE_BUTTON_ID,
        &look,
    );
    set_control_action_1048_d65a(&mut parts.minimize_button, COL_CHILD_MIN_BUTTON);
}

fn place_as_the_preferences_keep(
    game: &mut Game,
    system: &mut impl WindowSystem,
    screen: &Screen,
    look: &ChildWindowLook,
) {
    if game_prefs_get_window(&game.prefs, look.placement_window).is_some() {
        let mut area = Rect::default();
        game_prefs_window_area(&game.prefs, look.placement_window, &mut area);
        // The original also asks for the parent's size here, and compares it with the kept
        // area to no effect.
        msget_size_parent_of(system, screen);
        win_move_to_rect(system, screen, Some(&area));
    } else {
        let area = msget_size_parent_of(system, screen);
        game_prefs_register_window(
            &mut game.prefs,
            look.placement_window,
            &area,
            NEW_PLACEMENT_STATE,
        );
    }
}

fn inside_of(place: &ScreenBox) -> Rect {
    Rect {
        left: INSIDE_LEFT,
        top: INSIDE_TOP,
        right: place.width.wrapping_add(INSIDE_LEFT),
        bottom: place.height.wrapping_add(INSIDE_TOP),
    }
}

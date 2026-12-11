//! Setting up and closing the window of the game's encyclopedia.

use crate::child_window_making::{
    col_child_init_cwin, col_child_init_cwin_nc_parent, ChildWindowLook, NewChildWindow,
};
use crate::control::{set_control_action_1060_6584, ImageButtonLook};
use crate::control_chain::Controls;
use crate::control_setups::{image_button_init_1060_645c, ControlPlace};
use crate::drawing::Port;
use crate::drawn_text::PediaWindow;
use crate::event_table::Handler;
use crate::far_pointer::FarPointer;
use crate::game::Game;
use crate::game_window::{game_win_resize_port, grport_resize_port};
use crate::host::{Drawing, SystemControls, WindowSystem};
use crate::pedia_entries::{FIRST_PAGE, NONE_CHOSEN};
use crate::screen_area::{Rect, ScreenBox};
use crate::window_caption::CHILD_TITLE_BYTES;
use crate::window_classes::PediaWindowObject;
use crate::window_making::dialog_part_of;
use crate::window_object::set_keyboard_nav_1060_615c;
use crate::window_ref::{event_win_end_modal, EventWindow, Screen, WindowRef};
use crate::window_system::{
    mshide_window_of_1060_691b, win_center_1060_60e7, win_set_focus, win_set_icon_1060_61b9,
};

/// The encyclopedia's window as a routine that closes it takes it.
pub struct PediaWindowParts<'a> {
    pub window: &'a mut PediaWindow,
    pub screen: &'a Screen,
    pub event_window: &'a mut EventWindow,
    /// The drawing port of the window itself.
    pub window_port: &'a mut Port,
    /// The drawing port the list of entries is drawn on.
    pub list_port: &'a mut Port,
}

/// What the drawing ports of a hidden encyclopedia are made anew over.
const HIDDEN_AREA: Rect = Rect {
    left: 0,
    top: 0,
    right: 1,
    bottom: 1,
};
const NO_CATEGORY: i16 = -1;
const NO_KIND: i16 = -1;
const NOT_MODAL: i8 = 0;

/// Where the original keeps [`pedia_win_on_okclick`].
pub const PEDIA_WIN_ON_OKCLICK: Handler = Handler(0x1060_2b6b);

const KEYS_STAY_ON_THEIR_CONTROL: i8 = 0;
const PEDIA_ICON: i16 = 0x82;
/// How the encyclopedia's window looks. The window opened to be answered first has no
/// minimize button; the other is made by a routine that gives every window one.
const PEDIA_LOOK: ChildWindowLook<'static> = ChildWindowLook {
    title: b"Colonizopedia",
    placement_window: 7,
    place: ScreenBox {
        x: 0,
        y: 0,
        width: 600,
        height: 400,
    },
    style: 0,
    saves_placement: 0,
    without_minimize_button: 1,
};
const CLOSE_BUTTON_ID: i16 = 0x65;
const CLOSE_BUTTON_LOOK: ImageButtonLook = ImageButtonLook {
    x: 0,
    y: 0,
    pressed_picture: 0xce,
    released_picture: 0xce,
    first_color: 0x28,
    color_count: 0x60,
};

/// The encyclopedia's window object as `pedia_win_init` sets it up: the object, the title
/// its child window keeps, and where the original keeps the object and its two buttons.
pub struct NewPediaWindow<'a> {
    pub object: &'a mut PediaWindowObject,
    pub title: &'a mut [u8; CHILD_TITLE_BYTES],
    pub address: WindowRef,
    pub minimize_button_address: FarPointer,
    pub close_button_address: FarPointer,
}

/// The original's `PediaWin_Init`: sets the encyclopedia's window up showing no entries, as
/// a child window of the main window, or, `modal`, of `parent` and without a minimize
/// button. The window that is not modal is left hidden, its two drawing ports made over one
/// dot. The window's port is filled with the drawing colour, and it is given a button that
/// closes it.
pub fn pedia_win_init(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing + SystemControls),
    controls: &mut Controls,
    pedia: NewPediaWindow,
    modal: i8,
    parent: Option<&Screen>,
) {
    let object = pedia.object;
    show_no_entries(object, modal);
    let window = &mut object.child.window;
    set_keyboard_nav_1060_615c(&mut window.dialog, KEYS_STAY_ON_THEIR_CONTROL);
    win_set_icon_1060_61b9(host, &window.screen, PEDIA_ICON);
    let child = NewChildWindow {
        parts: &mut object.child,
        title: pedia.title,
        address: pedia.address,
        minimize_button_address: pedia.minimize_button_address,
    };
    let is_modal = modal != 0;
    if is_modal {
        col_child_init_cwin_nc_parent(game, host, controls, child, &PEDIA_LOOK, parent);
    } else {
        col_child_init_cwin(game, host, controls, child, &PEDIA_LOOK);
    }
    let window = &mut object.child.window;
    win_center_1060_60e7(host, &window.screen);
    if !is_modal {
        game_win_resize_port(host, &mut window.port, &window.screen, &HIDDEN_AREA);
        grport_resize_port(host, &mut object.list_port, Some(&HIDDEN_AREA));
    }
    host.fill_port(&window.port, i16::from(game.draw_color));
    let place = ControlPlace {
        window: &mut window.dialog,
        window_address: dialog_part_of(pedia.address),
        address: pedia.close_button_address,
    };
    image_button_init_1060_645c(
        controls,
        host,
        place,
        &window.screen,
        &mut object.close_button,
        CLOSE_BUTTON_ID,
        &CLOSE_BUTTON_LOOK,
    );
    set_control_action_1060_6584(&mut object.close_button, PEDIA_WIN_ON_OKCLICK);
}

/// The original's `PediaWin_Init_default`: sets the encyclopedia's window up as
/// `pedia_win_init` does, as a child window of the main window.
pub fn pedia_win_init_default(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing + SystemControls),
    controls: &mut Controls,
    pedia: NewPediaWindow,
) {
    pedia_win_init(game, host, controls, pedia, NOT_MODAL, None);
}

fn show_no_entries(object: &mut PediaWindowObject, modal: i8) {
    object.window.category = NO_CATEGORY;
    object.window.kind = NO_KIND;
    object.entries.chosen = NONE_CHOSEN;
    object.window.scroll_bar_made = 0;
    object.window.initialised = 1;
    object.window.modal = modal;
    object.entries.count = 0;
    object.entries.page = FIRST_PAGE;
}

/// The original's `PediaWin_Done`: closes the encyclopedia. Opened to be answered before
/// anything else, it ends its modal loop; otherwise it is hidden, its two drawing ports
/// are made anew over one dot, and the main window is given the keyboard. Either way it
/// shows no group of entries afterwards.
///
/// The original makes the list's port anew through the one routine it looks up in the
/// object; for a port that is not a window's that is `GRPort_ResizePort`.
pub fn pedia_win_done(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    pedia: PediaWindowParts,
) {
    let is_modal = pedia.window.modal != 0;
    if !is_modal {
        mshide_window_of_1060_691b(host, pedia.screen);
        game_win_resize_port(host, pedia.window_port, pedia.screen, &HIDDEN_AREA);
        grport_resize_port(host, pedia.list_port, Some(&HIDDEN_AREA));
    }
    pedia.window.category = NO_CATEGORY;
    if is_modal {
        pedia.window.initialised = 0;
        event_win_end_modal(game, pedia.event_window);
    } else {
        let main_window = game.main_window;
        win_set_focus(host, &main_window);
    }
}

/// The original's `PediaWin_OnOKClick`: a click on the encyclopedia's OK button closes
/// it. The original finds the encyclopedia as the window whose event is being handled,
/// and does nothing while there is none.
pub fn pedia_win_on_okclick(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    pedia: PediaWindowParts,
) {
    if game.event_window == WindowRef::NONE {
        return;
    }
    pedia_win_done(game, host, pedia);
}

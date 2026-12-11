//! Making and letting go of the window objects of the game's own classes, each made of the
//! parts every window object has and parts of its own.

use crate::child_window::OwnMessage;
use crate::control::{Button, Control, ImageButton, ScrollBar};
use crate::control_chain::Controls;
use crate::control_copies::{
    sbutton_ctor_1030_edda, sbutton_ctor_1048_ea17, sbutton_dtor_1030_ee2d, sbutton_dtor_1048_eaee,
    sbutton_dtor_1058_bbb9, simage_button_ctor_1048_e9a9, simage_button_dtor_1048_ea6a,
};
use crate::control_making::{
    sbutton_ctor_1008_e799, simage_button_ctor_1008_e6e9, sregion_ctor_1008_e757, sscroll_bar_ctor,
};
use crate::control_release::{
    sbutton_dtor_1008_e9d0, simage_button_dtor_1008_e8ee, sregion_dtor_1008_ea2c, sscroll_bar_dtor,
};
use crate::drawing::Port;
use crate::drawn_text::PediaWindow;
use crate::event_table::EventTable;
use crate::far_pointer::FarPointer;
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::pedia_entries::{
    linked_list_pedia_entry_ctor, pedia_win_empty_string_list, PediaEntries,
};
use crate::port_making::grport_ctor;
use crate::system_objects::{menu_class_ctor, menu_class_dtor};
use crate::vlist::vlist_dtor;
use crate::window_making::{game_win_ctor_1008_d8ee, game_win_dtor_1008_d965, GameWindowParts};
use crate::window_making_copies::{
    event_win_ctor_1020_af50, event_win_ctor_1038_8a1d, event_win_ctor_1060_6a56,
    event_win_dtor_1050_9013, game_win_ctor_1020_aa4a, game_win_ctor_1030_ed63,
    game_win_ctor_1038_89a6, game_win_ctor_1060_69df, game_win_dtor_1030_ee89,
    game_win_dtor_1050_8044,
};
use crate::window_object::{
    ChildWindow, DialogWindow, Menu, ReportButtons, ReportWindow, NO_REPORT,
};
use crate::window_ref::{event_win_end_modal, EventWindow, Screen};
use crate::window_release::win_release_1058_bca9;

/// The original's `DebugWin_ctor`: a window object for the debugging window, which has
/// nothing besides a game window's parts.
pub fn debug_win_ctor(window: &mut GameWindowParts) {
    game_win_ctor_1008_d8ee(window);
}

/// The original's `DebugWin_dtor`: lets go of the debugging window's object.
pub fn debug_win_dtor(host: &mut (impl Drawing + WindowSystem), window: &mut GameWindowParts) {
    game_win_dtor_1008_d965(host, window);
}

/// The first colour of the palette that the game may change; those before it, and as many
/// after the last it may change, are the system's.
pub const FIRST_GAME_COLOR: i16 = 10;
/// How many colours of the palette the game may change.
pub const GAME_COLOR_COUNT: i16 = 0xec;
/// The bytes of the colours the game may change, three to a colour.
pub const GAME_COLOR_BYTES: usize = GAME_COLOR_COUNT as usize * 3;

/// The parts of a window object that shows a picture over a window as large as the desktop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SuperWindowParts {
    /// The window the picture is shown in.
    pub window: GameWindowParts,
    /// The window as large as the desktop that the picture is shown over.
    pub backdrop_screen: Screen,
    pub backdrop_table: EventTable,
    pub backdrop_events: EventWindow,
    /// The colours the game may change, as they are to be once the window goes.
    pub saved_colors: [u8; GAME_COLOR_BYTES],
}

/// The original's `SuperWin_ctor_1020_ac8d`: module 1020's way of making a window object
/// that shows a picture over the desktop.
pub fn super_win_ctor_1020_ac8d(window: &mut SuperWindowParts) {
    game_win_ctor_1020_aa4a(&mut window.window);
    event_win_ctor_1020_af50(
        &mut window.backdrop_screen,
        &mut window.backdrop_table,
        &mut window.backdrop_events,
    );
}

/// The original's `SuperWin_ctor_1038_879e`: module 1038's way of making a window object
/// that shows a picture over the desktop.
pub fn super_win_ctor_1038_879e(window: &mut SuperWindowParts) {
    game_win_ctor_1038_89a6(&mut window.window);
    event_win_ctor_1038_8a1d(
        &mut window.backdrop_screen,
        &mut window.backdrop_table,
        &mut window.backdrop_events,
    );
}

/// The original's `SuperWin_ctor_1060_6068`: module 1060's way of making a window object
/// that shows a picture over the desktop.
pub fn super_win_ctor_1060_6068(window: &mut SuperWindowParts) {
    game_win_ctor_1060_69df(&mut window.window);
    event_win_ctor_1060_6a56(
        &mut window.backdrop_screen,
        &mut window.backdrop_table,
        &mut window.backdrop_events,
    );
}

/// The original's `SuperWin_dtor`: the picture over the desktop is no longer open; lets go
/// of the window as large as the desktop, then of the window the picture is shown in.
pub fn super_win_dtor(
    host: &mut (impl Drawing + WindowSystem),
    game: &mut Game,
    window: &mut SuperWindowParts,
) {
    game.is_super_window_open = false;
    event_win_dtor_1050_9013(
        host,
        &mut window.backdrop_screen,
        &mut window.backdrop_table,
    );
    game_win_dtor_1050_8044(host, &mut window.window);
}

/// The parts of a child window object: the map, a colony, Europe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChildWindowParts {
    pub window: GameWindowParts,
    pub frame: ChildWindow,
    pub message: OwnMessage,
    /// The button that makes the window small, but for the control every kind starts with,
    /// which is kept with the other controls.
    pub minimize_button: ImageButton,
}

/// The original's `ColChild_ctor_1008_e67b`: a child window object with no message of its
/// own, and a button to make it small that is not set up yet.
pub fn col_child_ctor_1008_e67b(window: &mut ChildWindowParts, minimize_control: &mut Control) {
    game_win_ctor_1008_d8ee(&mut window.window);
    simage_button_ctor_1008_e6e9(minimize_control, &mut window.minimize_button);
    window.message.is_active = false;
    window.message.kind = 0;
}

/// The original's `ColChild_dtor_1008_e972`: lets go of a child window object: of the
/// button that makes it small, whose control is at `minimize_control`, then of the game
/// window.
pub fn col_child_dtor_1008_e972(
    host: &mut (impl Drawing + WindowSystem),
    controls: &mut Controls,
    window: &mut ChildWindowParts,
    minimize_control: FarPointer,
) {
    // The button is only ever set up in the child window itself.
    simage_button_dtor_1008_e8ee(
        host,
        controls,
        &mut window.window.dialog,
        minimize_control,
        &mut window.minimize_button,
    );
    game_win_dtor_1008_d965(host, &mut window.window);
}

/// The original's `ColChild_ctor_1048_e93b`: module 1048's copy of [`col_child_ctor_1008_e67b`].
pub fn col_child_ctor_1048_e93b(window: &mut ChildWindowParts, minimize_control: &mut Control) {
    col_child_ctor_1008_e67b(window, minimize_control);
}

/// The original's `ColChild_dtor_1048_eb4a`: module 1048's copy of [`col_child_dtor_1008_e972`].
pub fn col_child_dtor_1048_eb4a(
    host: &mut (impl Drawing + WindowSystem),
    controls: &mut Controls,
    window: &mut ChildWindowParts,
    minimize_control: FarPointer,
) {
    col_child_dtor_1008_e972(host, controls, window, minimize_control);
}

/// The parts of the information panel's window object: a child window's and the picture of
/// its frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatWindowParts {
    pub child: ChildWindowParts,
    pub picture: Port,
}

/// The original's `StatWin_ctor`: a child window object for the information panel, with a
/// picture of no size.
pub fn stat_win_ctor(window: &mut StatWindowParts, minimize_control: &mut Control) {
    col_child_ctor_1008_e67b(&mut window.child, minimize_control);
    grport_ctor(&mut window.picture);
}

/// The original's `StatWin_dtor`: lets go of the picture, then of the child window.
pub fn stat_win_dtor(
    host: &mut (impl Drawing + WindowSystem),
    controls: &mut Controls,
    window: &mut StatWindowParts,
    minimize_control: FarPointer,
) {
    host.dispose_port(&mut window.picture);
    col_child_dtor_1008_e972(host, controls, &mut window.child, minimize_control);
}

/// The original's `MapWin_ctor`: a child window object for the map, which makes nothing
/// besides a child window's parts.
pub fn map_win_ctor(window: &mut ChildWindowParts, minimize_control: &mut Control) {
    col_child_ctor_1008_e67b(window, minimize_control);
}

/// The original's `MapWin_dtor`: lets go of the map's child window object.
pub fn map_win_dtor(
    host: &mut (impl Drawing + WindowSystem),
    controls: &mut Controls,
    window: &mut ChildWindowParts,
    minimize_control: FarPointer,
) {
    col_child_dtor_1008_e972(host, controls, window, minimize_control);
}

/// The parts of the small map's window object: a child window's and its menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MiniWindowObject {
    pub child: ChildWindowParts,
    pub menu: Menu,
}

/// The original's `MiniWin_ctor`: a child window object for the small map, holding no menu.
pub fn mini_win_ctor(window: &mut MiniWindowObject, minimize_control: &mut Control) {
    col_child_ctor_1008_e67b(&mut window.child, minimize_control);
    menu_class_ctor(&mut window.menu);
}

/// The original's `MiniWin_dtor`: lets go of the menu, then of the child window.
pub fn mini_win_dtor(
    host: &mut (impl Drawing + WindowSystem),
    controls: &mut Controls,
    window: &mut MiniWindowObject,
    minimize_control: FarPointer,
) {
    menu_class_dtor(host, &window.menu);
    col_child_dtor_1008_e972(host, controls, &mut window.child, minimize_control);
}

/// The parts of a window object that asks the player to choose before a game begins: a game
/// window's, its buttons that accept and cancel the choice, and the picture it draws on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChoiceWindowParts {
    pub window: GameWindowParts,
    pub accept_button: Button,
    pub cancel_button: Button,
    pub picture: Port,
}

fn make_choice_window(
    window: &mut ChoiceWindowParts,
    accept_control: &mut Control,
    cancel_control: &mut Control,
) {
    game_win_ctor_1030_ed63(&mut window.window);
    sbutton_ctor_1030_edda(accept_control, &mut window.accept_button);
    sbutton_ctor_1030_edda(cancel_control, &mut window.cancel_button);
    grport_ctor(&mut window.picture);
}

/// Lets go of the picture, the buttons in the opposite order to their making, then the game
/// window.
fn end_choice_window(
    host: &mut (impl Drawing + WindowSystem),
    controls: &mut Controls,
    window: &mut ChoiceWindowParts,
    accept_control: FarPointer,
    cancel_control: FarPointer,
) {
    host.dispose_port(&mut window.picture);
    let dialog = &mut window.window.dialog;
    sbutton_dtor_1030_ee2d(host, controls, dialog, cancel_control);
    sbutton_dtor_1030_ee2d(host, controls, dialog, accept_control);
    game_win_dtor_1030_ee89(host, &mut window.window);
}

/// The original's `SetDifficulty_ctor`: a window object for choosing the difficulty.
pub fn set_difficulty_ctor(
    window: &mut ChoiceWindowParts,
    accept_control: &mut Control,
    cancel_control: &mut Control,
) {
    make_choice_window(window, accept_control, cancel_control);
}

/// The original's `SetDifficulty_dtor`: lets go of the window for choosing the difficulty.
pub fn set_difficulty_dtor(
    host: &mut (impl Drawing + WindowSystem),
    controls: &mut Controls,
    window: &mut ChoiceWindowParts,
    accept_control: FarPointer,
    cancel_control: FarPointer,
) {
    end_choice_window(host, controls, window, accept_control, cancel_control);
}

/// The original's `SetNations_ctor`: a window object for choosing the nation.
pub fn set_nations_ctor(
    window: &mut ChoiceWindowParts,
    accept_control: &mut Control,
    cancel_control: &mut Control,
) {
    make_choice_window(window, accept_control, cancel_control);
}

/// The original's `SetNations_dtor`: lets go of the window for choosing the nation.
pub fn set_nations_dtor(
    host: &mut (impl Drawing + WindowSystem),
    controls: &mut Controls,
    window: &mut ChoiceWindowParts,
    accept_control: FarPointer,
    cancel_control: FarPointer,
) {
    end_choice_window(host, controls, window, accept_control, cancel_control);
}

/// The original's `Customize_ctor`: a window object for choosing the New World's options.
pub fn customize_ctor(
    window: &mut ChoiceWindowParts,
    accept_control: &mut Control,
    cancel_control: &mut Control,
) {
    make_choice_window(window, accept_control, cancel_control);
}

/// The original's `Customize_dtor`: lets go of the window for choosing the New World's
/// options.
pub fn customize_dtor(
    host: &mut (impl Drawing + WindowSystem),
    controls: &mut Controls,
    window: &mut ChoiceWindowParts,
    accept_control: FarPointer,
    cancel_control: FarPointer,
) {
    end_choice_window(host, controls, window, accept_control, cancel_control);
}

/// The parts of the Europe window's object: a child window's, its buttons that recruit,
/// train and purchase, its image button, and its picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EuropeWindowParts {
    pub child: ChildWindowParts,
    pub recruit_button: Button,
    pub train_button: Button,
    pub purchase_button: Button,
    pub image_button: ImageButton,
    pub picture: Port,
}

/// One of each control of the Europe window's object, in the order the object holds them:
/// the controls themselves while they are made, where they are while they are let go of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EuropeWindowControls<Each> {
    pub minimize: Each,
    pub region: Each,
    pub recruit: Each,
    pub train: Each,
    pub purchase: Each,
    pub image: Each,
}

/// The original's `EuropeWin_ctor`: a child window object for Europe, its controls made in
/// the order the object holds them.
pub fn europe_win_ctor(
    window: &mut EuropeWindowParts,
    controls: &mut EuropeWindowControls<Control>,
) {
    col_child_ctor_1008_e67b(&mut window.child, &mut controls.minimize);
    sregion_ctor_1008_e757(&mut controls.region);
    sbutton_ctor_1008_e799(&mut controls.recruit, &mut window.recruit_button);
    sbutton_ctor_1008_e799(&mut controls.train, &mut window.train_button);
    sbutton_ctor_1008_e799(&mut controls.purchase, &mut window.purchase_button);
    simage_button_ctor_1008_e6e9(&mut controls.image, &mut window.image_button);
    grport_ctor(&mut window.picture);
}

/// The original's `EuropeWin_dtor`: lets go of the picture and the controls in the opposite
/// order to their making, then of the child window.
pub fn europe_win_dtor(
    host: &mut (impl Drawing + WindowSystem),
    controls: &mut Controls,
    window: &mut EuropeWindowParts,
    addresses: &EuropeWindowControls<FarPointer>,
) {
    host.dispose_port(&mut window.picture);
    let dialog = &mut window.child.window.dialog;
    simage_button_dtor_1008_e8ee(
        host,
        controls,
        dialog,
        addresses.image,
        &mut window.image_button,
    );
    sbutton_dtor_1008_e9d0(host, controls, dialog, addresses.purchase);
    sbutton_dtor_1008_e9d0(host, controls, dialog, addresses.train);
    sbutton_dtor_1008_e9d0(host, controls, dialog, addresses.recruit);
    sregion_dtor_1008_ea2c(host, controls, dialog, addresses.region);
    col_child_dtor_1008_e972(host, controls, &mut window.child, addresses.minimize);
}

/// How many image buttons choose what the colony window's panel shows.
pub const COLONY_PANEL_BUTTONS: usize = 3;

/// The parts of the colony window's object: a child window's, its background and terrain
/// pictures, the image buttons that choose what its panel shows, its buttons that buy and
/// change what the colony builds, and its image button that leaves the colony.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColonyWindowParts {
    pub child: ChildWindowParts,
    pub background: Port,
    pub terrain: Port,
    pub panel_buttons: [ImageButton; COLONY_PANEL_BUTTONS],
    pub buy_button: Button,
    pub change_button: Button,
    pub exit_button: ImageButton,
}

/// One of each control of the colony window's object, in the order the object holds them:
/// the controls themselves while they are made, where they are while they are let go of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ColonyWindowControls<Each> {
    pub minimize: Each,
    pub region: Each,
    pub panel_buttons: [Each; COLONY_PANEL_BUTTONS],
    pub buy: Each,
    pub change: Each,
    pub exit: Each,
}

/// The original's `ColonyWin_ctor`: a child window object for a colony, its parts made in
/// the order the object holds them.
pub fn colony_win_ctor(
    window: &mut ColonyWindowParts,
    controls: &mut ColonyWindowControls<Control>,
) {
    col_child_ctor_1008_e67b(&mut window.child, &mut controls.minimize);
    sregion_ctor_1008_e757(&mut controls.region);
    grport_ctor(&mut window.background);
    grport_ctor(&mut window.terrain);
    for (control, button) in controls
        .panel_buttons
        .iter_mut()
        .zip(&mut window.panel_buttons)
    {
        simage_button_ctor_1008_e6e9(control, button);
    }
    sbutton_ctor_1008_e799(&mut controls.buy, &mut window.buy_button);
    sbutton_ctor_1008_e799(&mut controls.change, &mut window.change_button);
    simage_button_ctor_1008_e6e9(&mut controls.exit, &mut window.exit_button);
}

/// The original's `ColonyWin_dtor`: lets go of the colony window's parts in the opposite
/// order to their making, then of the child window.
pub fn colony_win_dtor(
    host: &mut (impl Drawing + WindowSystem),
    controls: &mut Controls,
    window: &mut ColonyWindowParts,
    addresses: &ColonyWindowControls<FarPointer>,
) {
    let dialog = &mut window.child.window.dialog;
    simage_button_dtor_1008_e8ee(
        host,
        controls,
        dialog,
        addresses.exit,
        &mut window.exit_button,
    );
    sbutton_dtor_1008_e9d0(host, controls, dialog, addresses.change);
    sbutton_dtor_1008_e9d0(host, controls, dialog, addresses.buy);
    for (address, button) in addresses
        .panel_buttons
        .iter()
        .zip(&mut window.panel_buttons)
        .rev()
    {
        simage_button_dtor_1008_e8ee(host, controls, dialog, *address, button);
    }
    host.dispose_port(&mut window.terrain);
    host.dispose_port(&mut window.background);
    sregion_dtor_1008_ea2c(host, controls, dialog, addresses.region);
    col_child_dtor_1008_e972(host, controls, &mut window.child, addresses.minimize);
}

/// The parts of the music panel's object: a child window's, its image buttons that pause,
/// play, step the track up and down, and stop, a push button it never sets up, and its
/// image button that closes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MusicPanelParts {
    pub child: ChildWindowParts,
    pub pause_button: ImageButton,
    pub play_button: ImageButton,
    pub track_up_button: ImageButton,
    pub track_down_button: ImageButton,
    pub stop_button: ImageButton,
    pub spare_button: Button,
    pub close_button: ImageButton,
}

/// One of each control of the music panel's object, in the order the object holds them:
/// the controls themselves while they are made, where they are while they are let go of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MusicPanelControls<Each> {
    pub minimize: Each,
    pub pause: Each,
    pub play: Each,
    pub track_up: Each,
    pub track_down: Each,
    pub stop: Each,
    pub spare: Each,
    pub close: Each,
}

/// The original's `CDControlWin_ctor`: a child window object for the music panel, its
/// controls made in the order the object holds them through module 1048's copies.
pub fn cdcontrol_win_ctor(
    window: &mut MusicPanelParts,
    controls: &mut MusicPanelControls<Control>,
) {
    col_child_ctor_1048_e93b(&mut window.child, &mut controls.minimize);
    simage_button_ctor_1048_e9a9(&mut controls.pause, &mut window.pause_button);
    simage_button_ctor_1048_e9a9(&mut controls.play, &mut window.play_button);
    simage_button_ctor_1048_e9a9(&mut controls.track_up, &mut window.track_up_button);
    simage_button_ctor_1048_e9a9(&mut controls.track_down, &mut window.track_down_button);
    simage_button_ctor_1048_e9a9(&mut controls.stop, &mut window.stop_button);
    sbutton_ctor_1048_ea17(&mut controls.spare, &mut window.spare_button);
    simage_button_ctor_1048_e9a9(&mut controls.close, &mut window.close_button);
}

/// The original's `CDControlWin_dtor`: lets go of the music panel's controls in the
/// opposite order to their making, then of the child window, through module 1048's copies.
pub fn cdcontrol_win_dtor(
    host: &mut (impl Drawing + WindowSystem),
    controls: &mut Controls,
    window: &mut MusicPanelParts,
    addresses: &MusicPanelControls<FarPointer>,
) {
    let dialog = &mut window.child.window.dialog;
    simage_button_dtor_1048_ea6a(
        host,
        controls,
        dialog,
        addresses.close,
        &mut window.close_button,
    );
    sbutton_dtor_1048_eaee(host, controls, dialog, addresses.spare);
    let transport_buttons_last_first = [
        (addresses.stop, &mut window.stop_button),
        (addresses.track_down, &mut window.track_down_button),
        (addresses.track_up, &mut window.track_up_button),
        (addresses.play, &mut window.play_button),
        (addresses.pause, &mut window.pause_button),
    ];
    for (address, button) in transport_buttons_last_first {
        simage_button_dtor_1048_ea6a(host, controls, dialog, address, button);
    }
    col_child_dtor_1048_eb4a(host, controls, &mut window.child, addresses.minimize);
}

/// The parts of a report window's object: a child window's, its image button that closes
/// the report, and the report's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReportWindowParts {
    pub child: ChildWindowParts,
    pub close_button: ImageButton,
    pub report: ReportWindow,
}

/// The original's `ReportWin_ctor`: a child window object for a report.
pub fn report_win_ctor(
    window: &mut ReportWindowParts,
    minimize_control: &mut Control,
    close_control: &mut Control,
) {
    col_child_ctor_1008_e67b(&mut window.child, minimize_control);
    simage_button_ctor_1008_e6e9(close_control, &mut window.close_button);
}

/// The original's `ReportWin_dtor`: deletes the buttons the report made, then lets go of its
/// close button and of the child window.
pub fn report_win_dtor(
    host: &mut (impl Drawing + WindowSystem),
    controls: &mut Controls,
    window: &mut ReportWindowParts,
    minimize_control: FarPointer,
    close_control: FarPointer,
) {
    let dialog = &mut window.child.window.dialog;
    delete_made_buttons(
        host,
        controls,
        dialog,
        &window.report.made_buttons,
        sbutton_dtor_1008_e9d0,
    );
    simage_button_dtor_1008_e8ee(
        host,
        controls,
        dialog,
        close_control,
        &mut window.close_button,
    );
    col_child_dtor_1008_e972(host, controls, &mut window.child, minimize_control);
}

/// The original's `ReportWin_Done`: closes a report: ends its modal loop if it runs as a
/// modal window and has the system dispose of its window otherwise, marks it as showing no
/// report, and deletes the buttons it made.
pub fn report_win_done(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    controls: &mut Controls,
    window: &mut ReportWindowParts,
) {
    let parts = &mut window.child.window;
    let report = &mut window.report;
    if report.is_modal != 0 {
        event_win_end_modal(game, &mut parts.events);
    }
    report.kind = NO_REPORT;
    if report.is_modal == 0 {
        win_release_1058_bca9(host, &mut parts.port, &mut parts.screen);
    }
    delete_made_buttons(
        host,
        controls,
        &mut parts.dialog,
        &report.made_buttons,
        sbutton_dtor_1058_bbb9,
    );
    report.made_buttons = ReportButtons::default();
}

/// Lets go of each button a report made with `new`, in the order the report holds them,
/// with the given copy of the button's destructor, and frees it.
fn delete_made_buttons<System: WindowSystem>(
    system: &mut System,
    controls: &mut Controls,
    window: &mut DialogWindow,
    made_buttons: &ReportButtons,
    end_button: fn(&mut System, &mut Controls, &mut DialogWindow, FarPointer),
) {
    for button in made_buttons.in_order() {
        if button != FarPointer::NONE {
            end_button(system, controls, window, button);
            controls.let_go_of(button);
        }
    }
}

/// The game's sink for warnings: an object of one word that nothing reads or writes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LogWindow {
    pub unused: i16,
}

/// The original's `LogWindow_ctor`: makes the sink for warnings, ignoring the name it is
/// given.
pub fn log_window_ctor(_log: &mut LogWindow, _name: FarPointer) {}

/// The original's `LogWindow_dtor`: lets go of the sink for warnings, which holds nothing.
pub fn log_window_dtor(_log: &mut LogWindow) {}

/// The parts of the encyclopedia window's object: a child window's, its image button that
/// closes it, its scroll bar, the drawing port its list of entries is drawn on, its entries
/// and what it keeps about them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PediaWindowObject {
    pub child: ChildWindowParts,
    pub close_button: ImageButton,
    pub scroll_bar: ScrollBar,
    pub list_port: Port,
    pub entries: PediaEntries,
    pub window: PediaWindow,
}

/// One of each control of the encyclopedia window's object, in the order the object holds
/// them: the controls themselves while they are made, where they are while they are let
/// go of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PediaWindowControls<Each> {
    pub minimize: Each,
    pub close: Each,
    pub scroll_bar: Each,
}

/// What the encyclopedia's window marks while it is not set up to be shown.
const PEDIA_NOT_SET_UP: i8 = 0;

/// The original's `PediaWin_ctor`: a child window object for the encyclopedia with an empty
/// list of entries, not yet set up to be shown.
pub fn pedia_win_ctor(window: &mut PediaWindowObject, controls: &mut PediaWindowControls<Control>) {
    col_child_ctor_1008_e67b(&mut window.child, &mut controls.minimize);
    simage_button_ctor_1008_e6e9(&mut controls.close, &mut window.close_button);
    sscroll_bar_ctor(&mut controls.scroll_bar, &mut window.scroll_bar);
    grport_ctor(&mut window.list_port);
    window.entries.list = linked_list_pedia_entry_ctor();
    window.window.initialised = PEDIA_NOT_SET_UP;
}

/// The original's `PediaWin_dtor`: lets go of the entries, then of the object's parts in
/// the opposite order to their making, then of the child window.
pub fn pedia_win_dtor(
    host: &mut (impl Drawing + WindowSystem),
    controls: &mut Controls,
    window: &mut PediaWindowObject,
    addresses: &PediaWindowControls<FarPointer>,
) {
    pedia_win_empty_string_list(&mut window.entries);
    // The list's own class has no destructor, so the original lets go of it through its
    // base's.
    vlist_dtor(&mut window.entries.list);
    host.dispose_port(&mut window.list_port);
    let dialog = &mut window.child.window.dialog;
    sscroll_bar_dtor(host, controls, dialog, addresses.scroll_bar);
    simage_button_dtor_1008_e8ee(
        host,
        controls,
        dialog,
        addresses.close,
        &mut window.close_button,
    );
    col_child_dtor_1008_e972(host, controls, &mut window.child, addresses.minimize);
}

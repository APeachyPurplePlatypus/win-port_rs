//! The three dialogs that set a game up before it begins: which European power to play,
//! how hard the game is to be, and the New World's options. Each fills the screen, waits
//! until one of its two buttons is clicked, and gives what was chosen.

use crate::button_setup::{ctl_init_button_1030_e55b, ButtonPlace, ButtonSetup};
use crate::choice_presses::{
    customize_left_mouse_click, set_difficulty_left_mouse_click, set_nations_left_mouse_click,
    ChoiceOfOne, CustomizeState,
};
use crate::control::{set_button_action_1030_e5bf, Control};
use crate::control_chain::Controls;
use crate::desktop_backdrop::GAME_PALETTE_AT;
use crate::dialog_buttons::{
    customize_ok_button_click, set_difficulty_ok_button_click, set_nations_ok_button_click,
    ChoiceDialog,
};
use crate::drawing::{port_height_1030_e959, port_width_1030_e93a};
use crate::drawn_text::{
    customize_draw_it, set_difficulty_draw_it, set_nations_draw_it, CustomizeChoices,
    CHOICES_IN_A_FAMILY, CUSTOMIZE_BOX_COUNT, CUSTOMIZE_CHOICE_COUNT,
};
use crate::event_table::{set_on_lbutton_down_1030_e522, EventTable, Handler};
use crate::far_pointer::FarPointer;
use crate::game::{Game, DIFFICULTY_LEVEL_COUNT};
use crate::host::{Drawing, SystemControls, WindowSystem};
use crate::nation::EUROPEAN_NATION_COUNT;
use crate::screen_area::{Rect, ScreenBox};
use crate::window_classes::{
    customize_ctor, customize_dtor, set_difficulty_ctor, set_difficulty_dtor, set_nations_ctor,
    set_nations_dtor, ChoiceWindowParts,
};
use crate::window_making::{dialog_part_of, game_win_init, GameWindowParts};
use crate::window_object::WindowMaking;
use crate::window_ref::{is_backdrop, WindowRef};
use crate::window_system::{
    copy_all_to_screen_1030_e504, msdo_all_tasks_1030_e5fe, mshide_window_of_1030_e647,
    show_window_1030_e611, win_center_1030_e5d9,
};

/// Where the original keeps [`set_nations_ok_button_click`], as a button names its action.
pub const SET_NATIONS_OK_BUTTON_CLICK: Handler = Handler(0x1030_0000);
/// Where the original keeps `SetNations_LeftMouseClick`, as a window names its handlers.
pub const SET_NATIONS_LEFT_MOUSE_CLICK: Handler = Handler(0x1030_0057);
/// Where the original keeps [`set_difficulty_ok_button_click`].
pub const SET_DIFFICULTY_OK_BUTTON_CLICK: Handler = Handler(0x1030_08c4);
/// Where the original keeps `SetDifficulty_LeftMouseClick`.
pub const SET_DIFFICULTY_LEFT_MOUSE_CLICK: Handler = Handler(0x1030_091b);
/// Where the original keeps [`customize_ok_button_click`].
pub const CUSTOMIZE_OK_BUTTON_CLICK: Handler = Handler(0x1030_11ea);
/// Where the original keeps `Customize_LeftMouseClick`.
pub const CUSTOMIZE_LEFT_MOUSE_CLICK: Handler = Handler(0x1030_1241);

const NATION_COUNT: usize = EUROPEAN_NATION_COUNT as usize;

/// A dialog that asks for one of its boxes, as its window object holds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChoiceOfOneDialog<const BOXES: usize> {
    pub window: ChoiceWindowParts,
    pub boxes: [Rect; BOXES],
    pub choice: ChoiceOfOne,
    pub ending: ChoiceDialog,
}

/// The dialog that asks which European power to play.
pub type SetNationsDialog = ChoiceOfOneDialog<NATION_COUNT>;
/// The dialog that asks how hard the game is to be.
pub type SetDifficultyDialog = ChoiceOfOneDialog<DIFFICULTY_LEVEL_COUNT>;

/// The dialog that sets the New World's options, as its window object holds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CustomizeDialog {
    pub window: ChoiceWindowParts,
    pub boxes: [Rect; CUSTOMIZE_BOX_COUNT],
    pub state: CustomizeState,
    pub ending: ChoiceDialog,
}

/// Where the original keeps a dialog's window object and the controls of its two buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DialogPlaces {
    pub object: WindowRef,
    pub accept_control: FarPointer,
    pub cancel_control: FarPointer,
}

/// A dialog whose modal loop runs until one of its buttons is clicked.
pub trait ChoiceWindow {
    fn parts(&self) -> &ChoiceWindowParts;
    fn ending(&self) -> ChoiceDialog;
    /// What the dialog's buttons do when the button numbered `button` is clicked, while
    /// the dialog is the window whose event is being handled.
    fn click_button(&mut self, game: &Game, button: i16);
    /// What a press of the left button at `x`, `y` does, while the dialog is the window
    /// whose event is being handled.
    fn press_at(
        &mut self,
        game: &mut Game,
        host: &mut (impl Drawing + WindowSystem),
        x: i16,
        y: i16,
    );
}

impl ChoiceWindow for SetNationsDialog {
    fn parts(&self) -> &ChoiceWindowParts {
        &self.window
    }

    fn ending(&self) -> ChoiceDialog {
        self.ending
    }

    fn click_button(&mut self, game: &Game, button: i16) {
        set_nations_ok_button_click(game, &mut self.ending, button);
    }

    fn press_at(
        &mut self,
        game: &mut Game,
        host: &mut (impl Drawing + WindowSystem),
        x: i16,
        y: i16,
    ) {
        set_nations_left_mouse_click(
            game,
            host,
            &self.window,
            &self.boxes,
            &mut self.choice,
            x,
            y,
        );
    }
}

impl ChoiceWindow for SetDifficultyDialog {
    fn parts(&self) -> &ChoiceWindowParts {
        &self.window
    }

    fn ending(&self) -> ChoiceDialog {
        self.ending
    }

    fn click_button(&mut self, game: &Game, button: i16) {
        set_difficulty_ok_button_click(game, &mut self.ending, button);
    }

    fn press_at(
        &mut self,
        game: &mut Game,
        host: &mut (impl Drawing + WindowSystem),
        x: i16,
        y: i16,
    ) {
        set_difficulty_left_mouse_click(
            game,
            host,
            &self.window,
            &self.boxes,
            &mut self.choice,
            x,
            y,
        );
    }
}

impl ChoiceWindow for CustomizeDialog {
    fn parts(&self) -> &ChoiceWindowParts {
        &self.window
    }

    fn ending(&self) -> ChoiceDialog {
        self.ending
    }

    fn click_button(&mut self, game: &Game, button: i16) {
        customize_ok_button_click(game, &mut self.ending, button);
    }

    fn press_at(
        &mut self,
        game: &mut Game,
        host: &mut (impl Drawing + WindowSystem),
        x: i16,
        y: i16,
    ) {
        customize_left_mouse_click(game, host, &self.window, &self.boxes, &mut self.state, x, y);
    }
}

const DIALOG_LOOK: WindowMaking = WindowMaking {
    title: b"",
    style: 0x801,
    place: ScreenBox {
        x: 0,
        y: 0,
        width: 0x280,
        height: 0x1e0,
    },
};

/// The colours of the game's palette a dialog's picture brings.
const PICTURE_FIRST_COLOR: i16 = 0x28;

const ACCEPT_BUTTON: i16 = 0x64;
const CANCEL_BUTTON: i16 = 0x65;
const ACCEPT_TITLE: &[u8] = b"~Ok";
const CANCEL_TITLE: &[u8] = b"~Cancel";

/// The sunken panel the two buttons of the power's and the difficulty's dialogs sit in.
const BUTTON_PANEL: Rect = Rect {
    left: 0x20,
    top: 0x32,
    right: 0xc0,
    bottom: 0xaa,
};
const BUTTON_PANEL_DEPTH: i16 = -2;
const BUTTON_PANEL_LIGHT: i16 = 0xff;
const BUTTON_PANEL_DARK: i16 = 0;
const PANEL_ACCEPT_AREA: Rect = Rect {
    left: 0x22,
    top: 0x6c,
    right: 0xbe,
    bottom: 0x8a,
};
const PANEL_BUTTON_SPACING: i16 = 0x1e;

const CUSTOMIZE_BUTTON_HEIGHT: i16 = 0x19;
/// How far above the bottom of the customizing dialog its buttons start.
const CUSTOMIZE_BUTTONS_RISE: i16 = 0x1e;

const NATION_PICTURE: i16 = 0x44c;
const NATION_PICTURE_COLORS: i16 = 0x9e;
const NATION_BOXES: [Rect; NATION_COUNT] = [
    Rect {
        left: 0xdf,
        top: 0x1e,
        right: 0x18f,
        bottom: 0xe6,
    },
    Rect {
        left: 0x1a6,
        top: 0x1e,
        right: 0x256,
        bottom: 0xe6,
    },
    Rect {
        left: 0xdf,
        top: 0xfa,
        right: 0x18f,
        bottom: 0x1c2,
    },
    Rect {
        left: 0x1a6,
        top: 0xfa,
        right: 0x256,
        bottom: 0x1c2,
    },
];

const DIFFICULTY_PICTURE: i16 = 0x44d;
const DIFFICULTY_PICTURE_COLORS: i16 = 0xa8;
const DIFFICULTY_BOXES: [Rect; DIFFICULTY_LEVEL_COUNT] = [
    Rect {
        left: 0xff,
        top: 0x11,
        right: 0x188,
        bottom: 0xe7,
    },
    Rect {
        left: 0x1d1,
        top: 0x11,
        right: 0x25a,
        bottom: 0xe7,
    },
    Rect {
        left: 0x2d,
        top: 0xf8,
        right: 0xb6,
        bottom: 0x1cf,
    },
    Rect {
        left: 0xff,
        top: 0xf8,
        right: 0x188,
        bottom: 0x1cf,
    },
    Rect {
        left: 0x1d1,
        top: 0xf8,
        right: 0x25a,
        bottom: 0x1cf,
    },
];

const CUSTOMIZE_PICTURE: i16 = 0x44e;
const CUSTOMIZE_PICTURE_COLORS: i16 = 0xc0;
const CUSTOMIZE_COLUMNS: [(i16, i16); 4] =
    [(0x14, 0xa3), (0xac, 0x13b), (0x144, 0x1d3), (0x1db, 0x26a)];
const CUSTOMIZE_ROWS: [(i16, i16); CHOICES_IN_A_FAMILY as usize] =
    [(0x27, 0x9c), (0xb6, 0x12b), (0x144, 0x1b8)];

/// The customizing dialog's boxes: a column for each family of choices, three down.
fn customize_boxes() -> [Rect; CUSTOMIZE_BOX_COUNT] {
    std::array::from_fn(|number| {
        let (left, right) = CUSTOMIZE_COLUMNS[number / CUSTOMIZE_ROWS.len()];
        let (top, bottom) = CUSTOMIZE_ROWS[number % CUSTOMIZE_ROWS.len()];
        Rect {
            left,
            top,
            right,
            bottom,
        }
    })
}

const FIRST_BOX: i16 = 1;
const NOTHING_CHOSEN: i16 = 0;
const OPTIONS_TAKEN: i16 = 1;
const OPTIONS_CANCELLED: i16 = 0;

/// The original's `SetNations_Init`: shows the dialog that asks which European power to
/// play, with the first chosen, and waits until one of its buttons is clicked. Gives the
/// power chosen, from one, or nought where the dialog was cancelled.
pub fn set_nations_init(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls),
    controls: &mut Controls,
    dialog: &mut SetNationsDialog,
    places: &DialogPlaces,
) -> i16 {
    begin_choice_of_one(dialog, NATION_BOXES);
    open_dialog_window(game, host, &mut dialog.window, places.object);
    load_dialog_picture(
        host,
        &mut dialog.window,
        NATION_PICTURE,
        NATION_PICTURE_COLORS,
    );
    let parts = &dialog.window.window;
    set_nations_draw_it(
        game,
        host,
        &parts.port,
        &dialog.window.picture,
        &parts.screen,
        &dialog.boxes,
        dialog.choice.chosen,
    );
    set_on_lbutton_down_1030_e522(
        &mut dialog.window.window.table,
        SET_NATIONS_LEFT_MOUSE_CLICK,
    );
    add_buttons_in_a_panel(
        host,
        controls,
        &mut dialog.window,
        places,
        SET_NATIONS_OK_BUTTON_CLICK,
    );
    wait_for_a_button(game, host, controls, dialog);
    choice_unless_cancelled(dialog)
}

/// The original's `SetDifficulty_Init`: as [`set_nations_init`], for the dialog that asks
/// how hard the game is to be, which is also copied to the screen before its buttons are
/// made. Gives the level chosen, from one, or nought where the dialog was cancelled.
pub fn set_difficulty_init(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls),
    controls: &mut Controls,
    dialog: &mut SetDifficultyDialog,
    places: &DialogPlaces,
) -> i16 {
    begin_choice_of_one(dialog, DIFFICULTY_BOXES);
    open_dialog_window(game, host, &mut dialog.window, places.object);
    load_dialog_picture(
        host,
        &mut dialog.window,
        DIFFICULTY_PICTURE,
        DIFFICULTY_PICTURE_COLORS,
    );
    let parts = &dialog.window.window;
    set_difficulty_draw_it(
        game,
        host,
        &parts.port,
        &dialog.window.picture,
        &parts.screen,
        &dialog.boxes,
        dialog.choice.chosen,
    );
    set_on_lbutton_down_1030_e522(
        &mut dialog.window.window.table,
        SET_DIFFICULTY_LEFT_MOUSE_CLICK,
    );
    let parts = &dialog.window.window;
    copy_all_to_screen_1030_e504(host, &parts.port, &parts.screen);
    add_buttons_in_a_panel(
        host,
        controls,
        &mut dialog.window,
        places,
        SET_DIFFICULTY_OK_BUTTON_CLICK,
    );
    wait_for_a_button(game, host, controls, dialog);
    choice_unless_cancelled(dialog)
}

/// The original's `Customize_Init`: shows the dialog that sets the New World's options,
/// with the options the game holds chosen, and waits until one of its buttons is clicked.
/// Where it was not cancelled, the game takes the options chosen. Gives one where it was
/// not cancelled, and nought where it was.
pub fn customize_init(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls),
    controls: &mut Controls,
    dialog: &mut CustomizeDialog,
    places: &DialogPlaces,
) -> i16 {
    dialog.state = CustomizeState {
        last_over: [0; CUSTOMIZE_CHOICE_COUNT],
        chosen_boxes: chosen_boxes_of(&game.world_options),
        chosen_family: 0,
    };
    dialog.ending = ChoiceDialog::default();
    dialog.boxes = customize_boxes();
    open_dialog_window(game, host, &mut dialog.window, places.object);
    load_dialog_picture(
        host,
        &mut dialog.window,
        CUSTOMIZE_PICTURE,
        CUSTOMIZE_PICTURE_COLORS,
    );
    let parts = &dialog.window.window;
    let choices = CustomizeChoices {
        boxes: &dialog.boxes,
        chosen_boxes: &dialog.state.chosen_boxes,
        chosen_family: dialog.state.chosen_family,
    };
    customize_draw_it(
        game,
        host,
        &parts.port,
        &dialog.window.picture,
        &parts.screen,
        &choices,
    );
    set_on_lbutton_down_1030_e522(&mut dialog.window.window.table, CUSTOMIZE_LEFT_MOUSE_CLICK);
    add_buttons_along_the_bottom(host, controls, &mut dialog.window, places);
    wait_for_a_button(game, host, controls, dialog);
    if dialog.ending.cancelled != 0 {
        return OPTIONS_CANCELLED;
    }
    game.world_options = options_of(&dialog.state.chosen_boxes);
    OPTIONS_TAKEN
}

/// Each option as the number of its box among all the dialog's boxes.
fn chosen_boxes_of(options: &[i16; CUSTOMIZE_CHOICE_COUNT]) -> [i16; CUSTOMIZE_CHOICE_COUNT] {
    std::array::from_fn(|family| {
        let first_box_of_the_family = family as i16 * CHOICES_IN_A_FAMILY;
        options[family].wrapping_add(first_box_of_the_family)
    })
}

fn options_of(chosen_boxes: &[i16; CUSTOMIZE_CHOICE_COUNT]) -> [i16; CUSTOMIZE_CHOICE_COUNT] {
    chosen_boxes.map(|chosen| chosen % CHOICES_IN_A_FAMILY)
}

fn begin_choice_of_one<const BOXES: usize>(
    dialog: &mut ChoiceOfOneDialog<BOXES>,
    boxes: [Rect; BOXES],
) {
    dialog.choice = ChoiceOfOne {
        last_over: 0,
        chosen: FIRST_BOX,
    };
    dialog.ending = ChoiceDialog::default();
    dialog.boxes = boxes;
}

fn choice_unless_cancelled<const BOXES: usize>(dialog: &mut ChoiceOfOneDialog<BOXES>) -> i16 {
    if dialog.ending.cancelled != 0 {
        dialog.choice.chosen = NOTHING_CHOSEN;
    }
    dialog.choice.chosen
}

/// Makes the dialog's window over the backdrop where one is open, and over the main
/// window where not.
fn open_dialog_window(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    window: &mut ChoiceWindowParts,
    object: WindowRef,
) {
    let owner = match &game.backdrop {
        Some(backdrop) if is_backdrop(game) != WindowRef::NONE => backdrop.screen,
        _ => game.main_window,
    };
    game_win_init(
        host,
        &mut window.window,
        object,
        &DIALOG_LOOK,
        GAME_PALETTE_AT,
        &game.game_palette,
        &owner,
    );
}

fn load_dialog_picture(
    host: &mut impl Drawing,
    window: &mut ChoiceWindowParts,
    picture: i16,
    color_count: i16,
) {
    host.load_picture(
        &mut window.picture,
        picture,
        PICTURE_FIRST_COLOR,
        color_count,
        GAME_PALETTE_AT,
    );
}

/// Sinks a panel into the dialog and makes its two buttons in it, one above the other.
fn add_buttons_in_a_panel(
    host: &mut (impl Drawing + SystemControls),
    controls: &mut Controls,
    window: &mut ChoiceWindowParts,
    places: &DialogPlaces,
    action: Handler,
) {
    host.frame_info_rect(
        &window.window.port,
        &BUTTON_PANEL,
        BUTTON_PANEL_DEPTH,
        BUTTON_PANEL_LIGHT,
        BUTTON_PANEL_DARK,
    );
    let cancel_area = PANEL_ACCEPT_AREA.offset_by(0, PANEL_BUTTON_SPACING);
    add_buttons(
        host,
        controls,
        window,
        places,
        [PANEL_ACCEPT_AREA, cancel_area],
        action,
    );
}

/// Makes the customizing dialog's two buttons side by side along its bottom, each a third
/// of its width.
fn add_buttons_along_the_bottom(
    host: &mut impl SystemControls,
    controls: &mut Controls,
    window: &mut ChoiceWindowParts,
    places: &DialogPlaces,
) {
    let port = &window.window.port;
    let third = port_width_1030_e93a(port) / 3;
    let middle = port_width_1030_e93a(port) / 2;
    let top = port_height_1030_e959(port).wrapping_sub(CUSTOMIZE_BUTTONS_RISE);
    let accept_area = Rect {
        left: 0,
        top: 0,
        right: third,
        bottom: CUSTOMIZE_BUTTON_HEIGHT,
    }
    .offset_by(third / 2, top);
    let cancel_area = Rect {
        left: middle,
        top: 0,
        right: middle.wrapping_add(third),
        bottom: CUSTOMIZE_BUTTON_HEIGHT,
    }
    .offset_by(0, top);
    add_buttons(
        host,
        controls,
        window,
        places,
        [accept_area, cancel_area],
        CUSTOMIZE_OK_BUTTON_CLICK,
    );
}

/// Makes the dialog's accept and cancel buttons over the two areas, both doing `action`.
fn add_buttons(
    host: &mut impl SystemControls,
    controls: &mut Controls,
    window: &mut ChoiceWindowParts,
    places: &DialogPlaces,
    [accept_area, cancel_area]: [Rect; 2],
    action: Handler,
) {
    let dialog_window = &mut window.window.dialog;
    let buttons = [
        (
            places.accept_control,
            &mut window.accept_button,
            ACCEPT_BUTTON,
            accept_area,
            ACCEPT_TITLE,
        ),
        (
            places.cancel_control,
            &mut window.cancel_button,
            CANCEL_BUTTON,
            cancel_area,
            CANCEL_TITLE,
        ),
    ];
    for (address, button, id, area, title) in buttons {
        let setup = ButtonSetup {
            window: dialog_part_of(places.object),
            id,
            area,
            title,
        };
        let place = ButtonPlace {
            address,
            button: &mut *button,
        };
        ctl_init_button_1030_e55b(controls, host, place, dialog_window, &setup);
        set_button_action_1030_e5bf(button, action);
    }
}

/// Puts the dialog in the middle of the screen, shows it and handles the system's events
/// until one of its buttons ends it, then hides it.
fn wait_for_a_button(
    game: &mut Game,
    host: &mut impl WindowSystem,
    controls: &Controls,
    dialog: &mut impl ChoiceWindow,
) {
    let parts = &dialog.parts().window;
    win_center_1030_e5d9(host, &parts.screen);
    msdo_all_tasks_1030_e5fe(host);
    show_window_1030_e611(host, controls, &parts.screen, &parts.dialog);
    while dialog.ending().done == 0 {
        host.do_choice_task(game, dialog);
    }
    mshide_window_of_1030_e647(host, &dialog.parts().window.screen);
    msdo_all_tasks_1030_e5fe(host);
}

const NOT_CANCELLED: i16 = 0;
const CANCELLED: i16 = 1;

/// How many bytes the original's window objects take, before what each dialog adds.
const GAME_WINDOW_OBJECT_BYTES: u32 = 0xc4;
const BOX_BYTES: u32 = 8;
const BUTTON_OBJECT_BYTES: u32 = 0x22;
/// How many numbers a dialog that asks for one choice keeps after its boxes: the box the
/// mouse was last over, and the box chosen.
const NUMBERS_OF_A_CHOICE_OF_ONE: u32 = 2;
/// How many numbers the customizing dialog keeps after its boxes: for each family, the
/// box the mouse was last over and the box chosen.
const NUMBERS_OF_CUSTOMIZING: u32 = 2 * CUSTOMIZE_CHOICE_COUNT as u32;

type MakeChoiceWindow = fn(&mut ChoiceWindowParts, &mut Control, &mut Control);

/// Makes a dialog's window object, as its class does, where the original keeps it on the
/// stack of the routine that shows it, with its two buttons after its boxes and the numbers
/// it keeps.
fn make_on_the_stack(
    controls: &mut Controls,
    make: MakeChoiceWindow,
    box_count: usize,
    numbers_before_the_buttons: u32,
) -> (ChoiceWindowParts, DialogPlaces) {
    let object = WindowRef::ON_THE_STACK;
    let accept_offset =
        GAME_WINDOW_OBJECT_BYTES + box_count as u32 * BOX_BYTES + numbers_before_the_buttons * 2;
    let places = DialogPlaces {
        object,
        accept_control: FarPointer(object.0 + accept_offset),
        cancel_control: FarPointer(object.0 + accept_offset + BUTTON_OBJECT_BYTES),
    };
    let mut window = ChoiceWindowParts {
        window: GameWindowParts {
            port: Default::default(),
            screen: Default::default(),
            table: EventTable::EMPTY,
            events: Default::default(),
            dialog: Default::default(),
            game: Default::default(),
        },
        accept_button: Default::default(),
        cancel_button: Default::default(),
        picture: Default::default(),
    };
    let mut accept_control = Control::default();
    let mut cancel_control = Control::default();
    make(&mut window, &mut accept_control, &mut cancel_control);
    controls.keep_at(places.accept_control, accept_control);
    controls.keep_at(places.cancel_control, cancel_control);
    (window, places)
}

fn unmade_choice_of_one<const BOXES: usize>(window: ChoiceWindowParts) -> ChoiceOfOneDialog<BOXES> {
    ChoiceOfOneDialog {
        window,
        boxes: [Rect::default(); BOXES],
        choice: ChoiceOfOne::default(),
        ending: ChoiceDialog::default(),
    }
}

/// The original's `set_nation`: asks the player which European power to play, and makes
/// it the player's nation. Gives one where the player cancelled, which leaves the nation
/// as it was, and nought otherwise.
pub fn set_nation(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls),
    controls: &mut Controls,
) -> i16 {
    let (window, places) = make_on_the_stack(
        controls,
        set_nations_ctor,
        NATION_COUNT,
        NUMBERS_OF_A_CHOICE_OF_ONE,
    );
    let mut dialog: SetNationsDialog = unmade_choice_of_one(window);
    let power = set_nations_init(game, host, controls, &mut dialog, &places) as u8;
    let cancelled = if power == NOTHING_CHOSEN as u8 {
        CANCELLED
    } else {
        game.header
            .set_player_nation(i16::from(power.wrapping_sub(1)));
        NOT_CANCELLED
    };
    set_nations_dtor(
        host,
        controls,
        &mut dialog.window,
        places.accept_control,
        places.cancel_control,
    );
    cancelled
}

/// The original's `set_difficulty`: asks the player how hard the game is to be, and makes
/// it the game's level of difficulty. Gives one where the player cancelled, which leaves
/// the level as it was, and nought otherwise.
pub fn set_difficulty(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls),
    controls: &mut Controls,
) -> i16 {
    let (window, places) = make_on_the_stack(
        controls,
        set_difficulty_ctor,
        DIFFICULTY_LEVEL_COUNT,
        NUMBERS_OF_A_CHOICE_OF_ONE,
    );
    let mut dialog: SetDifficultyDialog = unmade_choice_of_one(window);
    let level = set_difficulty_init(game, host, controls, &mut dialog, &places) as u8;
    let cancelled = if level == NOTHING_CHOSEN as u8 {
        CANCELLED
    } else {
        game.header.set_difficulty(level.wrapping_sub(1));
        NOT_CANCELLED
    };
    set_difficulty_dtor(
        host,
        controls,
        &mut dialog.window,
        places.accept_control,
        places.cancel_control,
    );
    cancelled
}

/// The original's `customize`: asks the player for the New World's options, which the
/// game takes unless the player cancelled. Gives one where the player cancelled, and
/// nought otherwise.
pub fn customize(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls),
    controls: &mut Controls,
) -> i16 {
    let (window, places) = make_on_the_stack(
        controls,
        customize_ctor,
        CUSTOMIZE_BOX_COUNT,
        NUMBERS_OF_CUSTOMIZING,
    );
    let mut dialog = CustomizeDialog {
        window,
        boxes: [Rect::default(); CUSTOMIZE_BOX_COUNT],
        state: CustomizeState::default(),
        ending: ChoiceDialog::default(),
    };
    let answer = customize_init(game, host, controls, &mut dialog, &places) as u8;
    customize_dtor(
        host,
        controls,
        &mut dialog.window,
        places.accept_control,
        places.cancel_control,
    );
    if answer == OPTIONS_CANCELLED as u8 {
        CANCELLED
    } else {
        NOT_CANCELLED
    }
}

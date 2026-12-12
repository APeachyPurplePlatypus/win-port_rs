//! The routines that keep a dialog window's chain of controls give the same chains as the
//! original ones.
//!
//! Left out: chains that come back to a control already passed without the id sought
//! on the way, which neither the original nor the port ever gets to the end of.

use colonization_rules::button_setup::*;
use colonization_rules::control::{Button, Control, Hotkey, ImageButtonLook};
use colonization_rules::control_chain::*;
use colonization_rules::event_table::Handler;
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::host::SystemControls;
use colonization_rules::screen_area::Rect;
use colonization_rules::window_object::DialogWindow;
use colonization_rules::window_ref::WindowRef;
use original_check::assert_matches_original;

/// Matches `oracle/groups/control_chain.c`.
const CONTROL_COUNT: usize = 5;
const NO_CONTROL: i8 = -1;
const FIRST_ADDRESS: u32 = 0x1060_2000;
const ADDRESS_STEP: u32 = 0x1c;

/// Which control is a window's first and which comes after each, by number.
#[derive(Clone, Copy)]
struct Chain {
    first: i8,
    next: [i8; CONTROL_COUNT],
    ids: [i16; CONTROL_COUNT],
}

fn address_of(number: i8) -> FarPointer {
    if number == NO_CONTROL {
        return FarPointer::NONE;
    }
    FarPointer(FIRST_ADDRESS + ADDRESS_STEP * number as u32)
}

fn number_at(address: FarPointer) -> i8 {
    if address == FarPointer::NONE {
        return NO_CONTROL;
    }
    ((address.0 - FIRST_ADDRESS) / ADDRESS_STEP) as i8
}

fn extend_with_chain(bytes: &mut Vec<u8>, chain: &Chain) {
    bytes.extend(chain.first.to_le_bytes());
    for next in chain.next {
        bytes.extend(next.to_le_bytes());
    }
    for id in chain.ids {
        bytes.extend(id.to_le_bytes());
    }
}

fn window_and_controls(chain: &Chain) -> (DialogWindow, Controls) {
    let window = DialogWindow {
        first_control: address_of(chain.first),
        ..DialogWindow::default()
    };
    let mut controls = Controls::default();
    for number in 0..CONTROL_COUNT {
        let control = Control {
            kind: 9,
            id: chain.ids[number],
            window: WindowRef(0x1060_0abc),
            area: Rect {
                left: 1,
                top: 2,
                right: 3,
                bottom: 4,
            },
            system_window: 77,
            next: address_of(chain.next[number]),
            initial_focus: 1,
            ..Control::default()
        };
        controls.keep_at(address_of(number as i8), control);
    }
    (window, controls)
}

fn chain_of(window: &DialogWindow, controls: &Controls) -> Chain {
    let mut chain = Chain {
        first: number_at(window.first_control),
        next: [NO_CONTROL; CONTROL_COUNT],
        ids: [0; CONTROL_COUNT],
    };
    for number in 0..CONTROL_COUNT {
        let control = controls
            .get(address_of(number as i8))
            .expect("every control of a chain is kept");
        chain.next[number] = number_at(control.next);
        chain.ids[number] = control.id;
    }
    chain
}

/// No controls, one, some in and out of the order they are kept in, all of them, and
/// chains where controls outside the chain hold places of their own.
const LINKS: [(i8, [i8; CONTROL_COUNT]); 7] = [
    (NO_CONTROL, [NO_CONTROL; CONTROL_COUNT]),
    (NO_CONTROL, [1, 2, 3, 4, 0]),
    (0, [NO_CONTROL; CONTROL_COUNT]),
    (3, [2, 4, 1, NO_CONTROL, 0]),
    (0, [1, 2, NO_CONTROL, 4, NO_CONTROL]),
    (4, [1, 2, 3, NO_CONTROL, 0]),
    (2, [NO_CONTROL, 0, 1, 3, 4]),
];
/// Ids that all differ, ids that repeat, and ids at the ends of what 16 bits hold.
const IDS: [[i16; CONTROL_COUNT]; 3] = [
    [10, 11, 12, 13, 14],
    [7, 7, 0, 7, 0],
    [i16::MIN, -1, 0, 1, i16::MAX],
];

fn every_chain() -> Vec<Chain> {
    let mut chains = Vec::new();
    for (first, next) in LINKS {
        for ids in IDS {
            chains.push(Chain { first, next, ids });
        }
    }
    chains
}

#[test]
fn dialog_win_add_control_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for chain in every_chain() {
        for added in 0..CONTROL_COUNT as i16 {
            extend_with_chain(&mut oracle_input, &chain);
            oracle_input.extend(added.to_le_bytes());
            let (mut window, mut controls) = window_and_controls(&chain);
            dialog_win_add_control(&mut controls, &mut window, address_of(added as i8));
            extend_with_chain(&mut ported_results, &chain_of(&window, &controls));
        }
    }
    assert_matches_original("DialogWin_AddControl", &oracle_input, &ported_results);
}

#[test]
fn dialog_win_remove_control_matches_the_original() {
    const SOUGHT: [i16; 9] = [10, 12, 14, 7, 0, -1, i16::MIN, i16::MAX, 99];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for chain in every_chain() {
        for id in SOUGHT {
            extend_with_chain(&mut oracle_input, &chain);
            oracle_input.extend(id.to_le_bytes());
            let (mut window, mut controls) = window_and_controls(&chain);
            dialog_win_remove_control(&mut controls, &mut window, id);
            extend_with_chain(&mut ported_results, &chain_of(&window, &controls));
        }
    }
    assert_matches_original("DialogWin_RemoveControl", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "DialogWin_AddControl reads a control at 0x10609999, where none is")]
fn a_chain_that_leads_where_no_control_is_stops_the_port() {
    let mut window = DialogWindow {
        first_control: FarPointer(0x1060_9999),
        ..DialogWindow::default()
    };
    dialog_win_add_control(&mut Controls::default(), &mut window, address_of(0));
}

#[test]
fn find_control_matches_the_original() {
    /// None takes the keyboard, the first, the last, two, and one with a byte below
    /// nought.
    const FOCUS: [[i8; CONTROL_COUNT]; 5] = [
        [0, 0, 0, 0, 0],
        [1, 0, 0, 0, 0],
        [0, 0, 0, 0, 1],
        [0, 1, 0, 1, 0],
        [0, 0, -128, 0, 0],
    ];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for chain in every_chain() {
        for focus in FOCUS {
            extend_with_chain(&mut oracle_input, &chain);
            for byte in focus {
                oracle_input.extend(byte.to_le_bytes());
            }
            oracle_input.push(0);
            let (window, mut controls) = window_and_controls(&chain);
            for (number, initial_focus) in focus.into_iter().enumerate() {
                let address = address_of(number as i8);
                let control = *controls.get(address).expect("every control is kept");
                controls.keep_at(
                    address,
                    Control {
                        initial_focus,
                        ..control
                    },
                );
            }
            let found = find_control(&controls, &window);
            ported_results.extend(number_at(found).to_le_bytes());
        }
    }
    assert_matches_original("find_control", &oracle_input, &ported_results);
}

#[test]
fn controls_unlink_all_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for chain in every_chain() {
        extend_with_chain(&mut oracle_input, &chain);
        let (mut window, mut controls) = window_and_controls(&chain);
        controls_unlink_all(&mut controls, &mut window);
        extend_with_chain(&mut ported_results, &chain_of(&window, &controls));
    }
    assert_matches_original("controls_unlink_all", &oracle_input, &ported_results);
}

type Setter = fn(&mut Controls, FarPointer, &mut DialogWindow, &ControlSetup);

const SETTERS: [(&str, Setter); 9] = [
    ("dlg_control_init_1010_edf9", dlg_control_init_1010_edf9),
    ("dlg_control_init_1030_ec80", dlg_control_init_1030_ec80),
    ("dlg_control_init_1040_b207", dlg_control_init_1040_b207),
    ("dlg_control_init_1048_e633", dlg_control_init_1048_e633),
    ("dlg_control_init_1050_9418", dlg_control_init_1050_9418),
    ("dlg_control_init_1058_c3f6", dlg_control_init_1058_c3f6),
    ("dlg_control_init_1060_6b92", dlg_control_init_1060_6b92),
    ("dlg_control_init_1060_aa64", dlg_control_init_1060_aa64),
    ("dlg_control_init_1068_e478", dlg_control_init_1068_e478),
];

/// Where the original keeps the window of the chains; any address but a control's does.
const WINDOW_ADDRESS: WindowRef = WindowRef(0x1060_1000);

#[test]
fn each_control_is_set_up_as_in_the_original() {
    const KINDS_AND_IDS: [(i16, i16); 4] = [(0, 0), (3, 21), (-1, i16::MIN), (i16::MAX, -1)];
    const AREAS: [Rect; 2] = [
        Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        Rect {
            left: -7,
            top: 12,
            right: 640,
            bottom: i16::MAX,
        },
    ];
    for (routine, set_up) in SETTERS {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for (variant, chain) in every_chain().into_iter().enumerate() {
            for number in 0..CONTROL_COUNT as i8 {
                let (kind, id) = KINDS_AND_IDS[(variant + number as usize) % KINDS_AND_IDS.len()];
                let area = AREAS[variant % AREAS.len()];
                extend_with_chain(&mut oracle_input, &chain);
                for given in [
                    i16::from(number),
                    kind,
                    id,
                    area.left,
                    area.top,
                    area.right,
                    area.bottom,
                ] {
                    oracle_input.extend(given.to_le_bytes());
                }
                let (mut window, mut controls) = window_and_controls(&chain);
                let setup = ControlSetup {
                    window: WINDOW_ADDRESS,
                    kind,
                    id,
                    area,
                };
                set_up(&mut controls, address_of(number), &mut window, &setup);
                extend_with_chain(&mut ported_results, &chain_of(&window, &controls));
                let control = controls
                    .get(address_of(number))
                    .expect("the control set up is kept");
                for fact in [
                    control.kind,
                    i16::from(control.window == WINDOW_ADDRESS),
                    control.area.left,
                    control.area.top,
                    control.area.right,
                    control.area.bottom,
                    control.system_window,
                ] {
                    ported_results.extend(fact.to_le_bytes());
                }
                ported_results.extend(control.initial_focus.to_le_bytes());
            }
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

/// Matches `oracle/groups/control_chain.c`.
const TITLE_SHOWN: usize = 16;
const COLOR_BEFORE: i16 = 0x5a5a;
const ENABLED_BEFORE: i16 = 0x7777;
const ACTION_BEFORE: Handler = Handler(0x1122_3344);

/// Notes each button the system is asked to make, and answers the handle it was given.
struct NotingButtonMaker {
    handle: u16,
    button_address: FarPointer,
    calls: i16,
    last_call: Vec<u8>,
}

impl SystemControls for NotingButtonMaker {
    fn init_scroll_bar(&mut self, _: &Rect, _: FarPointer, _: u32, _: i16) -> u16 {
        panic!("no routine checked here has the system make a scroll bar");
    }

    fn init_image_button(&mut self, _: FarPointer, _: &ImageButtonLook, _: i16) -> u16 {
        panic!("no routine checked here has the system make a picture button");
    }

    fn build_radio_buttons(
        &mut self,
        _: &mut i16,
        _: &Rect,
        _: i16,
        _: FarPointer,
        _: &[&[u8]],
        _: i16,
    ) -> i16 {
        panic!("no routine checked here has the system make radio buttons");
    }

    fn lock_memory(&mut self, _: i16) -> FarPointer {
        panic!("no routine checked here holds memory");
    }

    fn unlock_memory(&mut self, _: i16) {
        panic!("no routine checked here holds memory");
    }

    fn dispose_radio_buttons(&mut self, _: i16, _: i16) {
        panic!("no routine checked here lets go of radio buttons");
    }

    fn radio_button_window(&mut self, _: FarPointer, _: i16) -> i16 {
        panic!("no routine checked here reads radio buttons");
    }

    fn radio_button_hotkey(&mut self, _: FarPointer, _: i16) -> Hotkey {
        panic!("no routine checked here reads radio buttons");
    }

    fn push_button(&mut self, _: i16) {
        panic!("no routine checked here presses a button");
    }

    fn click_check_box(&mut self, _: i16) {
        panic!("no routine checked here clicks a check box");
    }

    fn click_radio_button(&mut self, _: i16) {
        panic!("no routine checked here picks a radio button");
    }

    fn init_region(&mut self, _: &Rect, _: FarPointer) -> u16 {
        panic!("no routine checked here has the system make a region");
    }

    fn init_check_box(&mut self, _: &Rect, _: FarPointer, _: &[u8], _: i16) -> u16 {
        panic!("no routine checked here has the system make a check box");
    }

    fn init_edit_box(&mut self, _: &Rect, _: FarPointer, _: u32, _: i16) -> u16 {
        panic!("no routine checked here has the system make an edit box");
    }

    fn init_list_box(&mut self, _: &Rect, _: FarPointer, _: i16) -> u16 {
        panic!("no routine checked here has the system make a list box");
    }

    fn init_button(&mut self, area: &Rect, button: FarPointer, title: &[u8], shown: i16) -> u16 {
        self.calls += 1;
        self.last_call.clear();
        for number in [
            area.left,
            area.top,
            area.right,
            area.bottom,
            i16::from(button == self.button_address),
            shown,
        ] {
            self.last_call.extend(number.to_le_bytes());
        }
        let mut title_shown = [0; TITLE_SHOWN];
        let letters_shown = title.len().min(TITLE_SHOWN - 1);
        title_shown[..letters_shown].copy_from_slice(&title[..letters_shown]);
        self.last_call.extend(title_shown);
        self.handle
    }
}

type ButtonSetter =
    fn(&mut Controls, &mut NotingButtonMaker, ButtonPlace, &mut DialogWindow, &ButtonSetup, i16);

const BUTTON_SETTERS: [(&str, ButtonSetter); 7] = [
    (
        "sbutton_init_1010_eeac",
        |controls, maker, place, window, setup, _| {
            sbutton_init_1010_eeac(controls, maker, place, window, setup)
        },
    ),
    (
        "ctl_init_button_1030_e55b",
        |controls, maker, place, window, setup, _| {
            ctl_init_button_1030_e55b(controls, maker, place, window, setup)
        },
    ),
    (
        "ctl_init_button_1048_e831",
        |controls, maker, place, window, setup, _| {
            ctl_init_button_1048_e831(controls, maker, place, window, setup)
        },
    ),
    (
        "ctl_init_button_1050_8ac8",
        |controls, maker, place, window, setup, _| {
            ctl_init_button_1050_8ac8(controls, maker, place, window, setup)
        },
    ),
    (
        "sbutton_init_1058_c11b",
        |controls, maker, place, window, setup, _| {
            sbutton_init_1058_c11b(controls, maker, place, window, setup)
        },
    ),
    ("sbutton_init_f20", sbutton_init_f20),
    ("ctl_init_button_1048_e04d", ctl_init_button_1048_e04d),
];

/// Every chain with each of its controls set up as a button; ids and areas as for the
/// controls; colours, handles and titles that differ from case to case: handles with and
/// without the top bit of 16, and titles of no letters, of one, and longer than the
/// letters compared.
#[test]
fn each_button_is_set_up_as_in_the_original() {
    const IDS: [i16; 4] = [0, 21, i16::MIN, -1];
    const AREAS: [Rect; 2] = [
        Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        Rect {
            left: -7,
            top: 12,
            right: 640,
            bottom: i16::MAX,
        },
    ];
    const COLORS: [i16; 3] = [0, 0x21, -2];
    const HANDLES: [u16; 3] = [0x0432, 0, 0x8123];
    const TITLES: [&[u8]; 4] = [b"~Recruit", b"", b"X", b"A title of many letters"];

    for (routine, set_up) in BUTTON_SETTERS {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for (variant, chain) in every_chain().into_iter().enumerate() {
            for number in 0..CONTROL_COUNT as i8 {
                let mixed = variant + number as usize;
                let id = IDS[mixed % IDS.len()];
                let area = AREAS[variant % AREAS.len()];
                let color = COLORS[mixed % COLORS.len()];
                let handle = HANDLES[mixed % HANDLES.len()];
                let title = TITLES[mixed % TITLES.len()];
                extend_with_chain(&mut oracle_input, &chain);
                for given in [
                    i16::from(number),
                    id,
                    area.left,
                    area.top,
                    area.right,
                    area.bottom,
                    color,
                    handle as i16,
                ] {
                    oracle_input.extend(given.to_le_bytes());
                }
                let mut title_given = [0; TITLE_SHOWN];
                let letters_given = title.len().min(TITLE_SHOWN - 1);
                title_given[..letters_given].copy_from_slice(&title[..letters_given]);
                oracle_input.extend(title_given);

                let (mut window, mut controls) = window_and_controls(&chain);
                let mut maker = NotingButtonMaker {
                    handle,
                    button_address: address_of(number),
                    calls: 0,
                    last_call: Vec::new(),
                };
                let mut button = Button {
                    system_window: 77,
                    action: ACTION_BEFORE,
                    enabled: ENABLED_BEFORE,
                    color: COLOR_BEFORE,
                };
                let setup = ButtonSetup {
                    window: WINDOW_ADDRESS,
                    id,
                    area,
                    title: &title[..letters_given],
                };
                let place = ButtonPlace {
                    address: address_of(number),
                    button: &mut button,
                };
                set_up(&mut controls, &mut maker, place, &mut window, &setup, color);

                extend_with_chain(&mut ported_results, &chain_of(&window, &controls));
                let control = controls
                    .get(address_of(number))
                    .expect("the control set up is kept");
                assert_eq!(control.system_window, button.system_window);
                for fact in [
                    control.kind,
                    i16::from(control.window == WINDOW_ADDRESS),
                    control.area.left,
                    control.area.top,
                    control.area.right,
                    control.area.bottom,
                    control.system_window,
                ] {
                    ported_results.extend(fact.to_le_bytes());
                }
                ported_results.extend(control.initial_focus.to_le_bytes());
                ported_results.extend(button.enabled.to_le_bytes());
                ported_results.extend(button.action.0.to_le_bytes());
                ported_results.extend(button.color.to_le_bytes());
                ported_results.extend(maker.calls.to_le_bytes());
                ported_results.extend(&maker.last_call);
            }
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

#[test]
fn a_control_set_up_where_none_was_kept_joins_the_chain() {
    let mut window = DialogWindow::default();
    let mut controls = Controls::default();
    let setup = ControlSetup {
        window: WINDOW_ADDRESS,
        kind: 2,
        id: 30,
        area: Rect::default(),
    };
    dlg_control_init_1010_edf9(&mut controls, address_of(0), &mut window, &setup);
    dlg_control_init_1010_edf9(&mut controls, address_of(1), &mut window, &setup);
    assert_eq!(window.first_control, address_of(0));
    let first = controls.get(address_of(0)).expect("the first is kept");
    assert_eq!(first.next, address_of(1));
}

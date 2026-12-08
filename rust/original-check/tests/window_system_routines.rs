//! The game's calls on the system's windows, menus, fonts, keys and mouse and on the events
//! waiting for them reach the system as in the original: the same call, for the same
//! window, with the same values.

use colonization_rules::control::{Button, Control};
use colonization_rules::drawing::Font;
use colonization_rules::event_table::Handler;
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::host::{TickClock, WindowSystem};
use colonization_rules::list_window::ListWindow;
use colonization_rules::menu_items::freeze_menus;
use colonization_rules::popup::{
    popup_button_x_size, popup_button_y_size, popup_edit_y_size, popup_item_y_size, Popup,
};
use colonization_rules::screen_area::Rect;
use colonization_rules::window_object::Menu;
use colonization_rules::window_ref::{Screen, WindowRef};
use colonization_rules::window_system::*;
use original_check::assert_matches_original;

/// Matches `oracle/groups/window_system.c`.
const TITLE_BYTES: usize = 16;
const NOTED_CALLS: usize = 17;
const LISTED_WINDOWS: [i16; 8] = [300, 301, 302, 303, 304, 305, 306, 307];

#[derive(Clone, Copy)]
enum SystemCall {
    DoAllTasks = 1,
    DoTask,
    FlushInput,
    WaitTicks,
    ShowWindow,
    HideWindow,
    SetFocus,
    CenterWindow,
    EnableWindow,
    SetBackground,
    SetWindowTitle,
    ValidateRect,
    DisposeWindow,
    SetWindowIcon,
    SetDragHeight,
    IsWindowMinimized,
    ShowControl,
    HideControl,
    InvalidateControl,
    SubMenu,
    DeleteMenuItem,
    EnableMenuItem,
    IsKeyPressed,
    MousePosition,
    WaitMouseButton,
    ScrollRange,
    TextLength,
    LineHeight,
    DesktopSize,
}

/// One call on the system, as the oracle's stand-ins note it.
struct NotedCall {
    call: SystemCall,
    window: WindowRef,
    numbers: [i16; 3],
    long_number: u32,
    title: [u8; TITLE_BYTES],
    area: Option<Rect>,
}

impl NotedCall {
    fn of(call: SystemCall, window: WindowRef) -> NotedCall {
        NotedCall {
            call,
            window,
            numbers: [0; 3],
            long_number: 0,
            title: [0; TITLE_BYTES],
            area: None,
        }
    }
}

const NOTED_CALL_BYTES: usize = 1 + 4 + 3 * 2 + 4 + TITLE_BYTES + 1 + 4 * 2;

fn extend_with_edges(bytes: &mut Vec<u8>, area: Rect) {
    for edge in [area.left, area.top, area.right, area.bottom] {
        bytes.extend(edge.to_le_bytes());
    }
}

fn extend_with_noted_call(bytes: &mut Vec<u8>, noted: &NotedCall) {
    const NO_AREA: Rect = Rect {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };

    bytes.push(noted.call as u8);
    bytes.extend(noted.window.0.to_le_bytes());
    for number in noted.numbers {
        bytes.extend(number.to_le_bytes());
    }
    bytes.extend(noted.long_number.to_le_bytes());
    bytes.extend(noted.title);
    bytes.push(u8::from(noted.area.is_some()));
    extend_with_edges(bytes, noted.area.unwrap_or(NO_AREA));
}

/// A system that notes each call made on it and answers with what it was given to answer.
struct NotingSystem {
    calls: Vec<NotedCall>,
    answer: u32,
    desktop: Rect,
    pair: (i16, i16),
}

impl NotingSystem {
    fn note(&mut self, call: SystemCall, window: WindowRef) -> &mut NotedCall {
        self.calls.push(NotedCall::of(call, window));
        self.calls.last_mut().expect("a call was just noted")
    }

    fn note_text(&mut self, call: SystemCall, window: WindowRef, text: &[u8]) -> &mut NotedCall {
        let noted = self.note(call, window);
        noted.title[..text.len()].copy_from_slice(text);
        noted
    }
}

impl WindowSystem for NotingSystem {
    fn do_all_tasks(&mut self) {
        self.note(SystemCall::DoAllTasks, WindowRef::NONE);
    }

    fn do_task(&mut self) -> i16 {
        self.note(SystemCall::DoTask, WindowRef::NONE);
        self.answer as i16
    }

    fn flush_input(&mut self) {
        self.note(SystemCall::FlushInput, WindowRef::NONE);
    }

    fn wait_ticks(&mut self, ticks: i16) {
        self.note(SystemCall::WaitTicks, WindowRef::NONE).numbers[0] = ticks;
    }

    fn show_window(&mut self, window: WindowRef) {
        self.note(SystemCall::ShowWindow, window);
    }

    fn hide_window(&mut self, window: WindowRef) {
        self.note(SystemCall::HideWindow, window);
    }

    fn set_focus(&mut self, window: WindowRef) {
        self.note(SystemCall::SetFocus, window);
    }

    fn center_window(&mut self, window: WindowRef, x_shift: i16, y_shift: i16) {
        self.note(SystemCall::CenterWindow, window).numbers = [x_shift, y_shift, 0];
    }

    fn enable_window(&mut self, window: WindowRef, takes_input: bool) {
        self.note(SystemCall::EnableWindow, window).numbers[0] = i16::from(takes_input);
    }

    fn set_background(&mut self, window: WindowRef, color: u8) {
        self.note(SystemCall::SetBackground, window).numbers[0] = i16::from(color);
    }

    fn set_window_title(&mut self, window: WindowRef, title: &[u8]) {
        self.note_text(SystemCall::SetWindowTitle, window, title);
    }

    fn validate_rect(&mut self, window: WindowRef, area: Option<&Rect>) {
        self.note(SystemCall::ValidateRect, window).area = area.copied();
    }

    fn dispose_window(&mut self, window: WindowRef) -> WindowRef {
        self.note(SystemCall::DisposeWindow, window);
        WindowRef(self.answer)
    }

    fn set_window_icon(&mut self, window: WindowRef, icon: i16) {
        self.note(SystemCall::SetWindowIcon, window).numbers[0] = icon;
    }

    fn set_drag_height(&mut self, window: WindowRef, drag_height: i16) {
        self.note(SystemCall::SetDragHeight, window).numbers[0] = drag_height;
    }

    fn is_window_minimized(&mut self, window: WindowRef) -> i16 {
        self.note(SystemCall::IsWindowMinimized, window);
        self.answer as i16
    }

    fn show_control(&mut self, control_window: i16) {
        self.note(SystemCall::ShowControl, WindowRef::NONE).numbers[0] = control_window;
    }

    fn hide_control(&mut self, control_window: i16) {
        self.note(SystemCall::HideControl, WindowRef::NONE).numbers[0] = control_window;
    }

    fn invalidate_control(&mut self, control_window: i16) {
        self.note(SystemCall::InvalidateControl, WindowRef::NONE)
            .numbers[0] = control_window;
    }

    fn sub_menu(&mut self, menu: i16, position: i16) -> u16 {
        self.note(SystemCall::SubMenu, WindowRef::NONE).numbers = [menu, position, 0];
        self.answer as u16
    }

    fn delete_menu_item(&mut self, menu: i16, position: i16, item: i16) {
        self.note(SystemCall::DeleteMenuItem, WindowRef::NONE)
            .numbers = [menu, position, item];
    }

    fn enable_menu_item(&mut self, menu: i16, item_id: u32, enable: i8) {
        let noted = self.note(SystemCall::EnableMenuItem, WindowRef::NONE);
        noted.numbers = [menu, i16::from(enable), 0];
        noted.long_number = item_id;
    }

    fn is_key_pressed(&mut self, kind: i16) -> i16 {
        self.note(SystemCall::IsKeyPressed, WindowRef::NONE).numbers[0] = kind;
        self.answer as i16
    }

    fn mouse_position(&mut self, window: WindowRef) -> (i16, i16) {
        self.note(SystemCall::MousePosition, window);
        self.pair
    }

    fn wait_mouse_button(&mut self, window: WindowRef, left: bool, remove: i8, wait: i8) -> i16 {
        self.note(SystemCall::WaitMouseButton, window).numbers =
            [i16::from(left), i16::from(remove), i16::from(wait)];
        self.answer as i16
    }

    fn scroll_range(&mut self, window: WindowRef, is_vertical: bool) -> (i16, i16) {
        self.note(SystemCall::ScrollRange, window).numbers[0] = i16::from(is_vertical);
        self.pair
    }

    fn text_length(&mut self, font: i16, text: &[u8]) -> i16 {
        self.note_text(SystemCall::TextLength, WindowRef::NONE, text)
            .numbers[0] = font;
        self.answer as i16
    }

    fn line_height(&mut self, font: i16) -> i16 {
        self.note(SystemCall::LineHeight, WindowRef::NONE).numbers[0] = font;
        self.answer as i16
    }

    fn desktop_size(&mut self) -> Rect {
        self.note(SystemCall::DesktopSize, WindowRef::NONE);
        self.desktop
    }
}

impl TickClock for NotingSystem {
    fn ticks(&mut self) -> i32 {
        self.answer as i32
    }
}

/// What the routines work on.
struct Objects {
    screen: Screen,
    control: Control,
    button: Button,
    menu: Menu,
    font: Font,
    list: ListWindow,
}

/// What a routine may be given besides the object it works on.
struct Given {
    numbers: [i16; 3],
    long_number: u32,
    title: &'static [u8],
    area: Option<Rect>,
}

/// What a routine gives: a number, or two numbers through pointers; nought for what it
/// does not give.
struct Outcome {
    result: i32,
    pair: (i16, i16),
}

fn nothing() -> Outcome {
    number(0)
}

fn number(result: impl Into<i32>) -> Outcome {
    Outcome {
        result: result.into(),
        pair: (0, 0),
    }
}

fn pair(pair: (i16, i16)) -> Outcome {
    Outcome { result: 0, pair }
}

type Thunk = fn(&mut NotingSystem, &mut Objects, &Given) -> Outcome;

const VARIANTS: usize = 12;
const WINDOWS: [u32; 3] = [0, 0x1048_d4d5, u32::MAX];
const DISABLED_BYTES: [i8; 3] = [0, 1, -1];
/// The last two have a high byte, which the colour behind a window and what the mouse
/// buttons are asked with lose; the low byte of the last is nought.
const NUMBERS: [i16; 5] = [0, 1, -1, 0x1fe, 0x100];
const LONG_NUMBERS: [u32; 3] = [0, 0x0001_8001, 0xfffe_7fff];
const TITLES: [&[u8]; 3] = [b"", b"Colonization", b"fifteen letters"];
const AREA: Rect = Rect {
    left: 3,
    top: -5,
    right: 640,
    bottom: 480,
};
/// Nought is the handle of a control without a window of its own.
const HANDLES: [i16; 4] = [0, 7, -3, 0x1234];
const ENABLED_NUMBERS: [i16; 4] = [0, 1, -1, 0x100];
/// None, some and all of the windows a list has room for, and a count below nought.
const LIST_COUNTS: [i16; 5] = [0, 3, 8, -1, 1];
/// As wide as the game's screen, one wider, one narrower and away from the left edge,
/// and without any width.
const DESKTOPS: [Rect; 4] = [
    Rect {
        left: 0,
        top: 0,
        right: 0x280,
        bottom: 480,
    },
    Rect {
        left: 0,
        top: 0,
        right: 0x281,
        bottom: 480,
    },
    Rect {
        left: 10,
        top: 20,
        right: 0x289,
        bottom: 600,
    },
    Rect {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    },
];
const PAIRS: [(i16, i16); 3] = [(0, 0), (17, -4), (i16::MIN, i16::MAX)];
const ANSWERS: [u32; 3] = [0, 0x0001_8001, 0xfffe_7fff];

fn cycled<T: Copy>(values: &[T], variant: usize) -> T {
    values[variant % values.len()]
}

/// Each window with each variant of everything else; the values of a variant change
/// together, each list of them at its own pace.
fn assert_thunk_matches(routine: &str, thunk: Thunk) {
    assert_thunk_matches_answering(routine, thunk, &ANSWERS);
}

/// As `assert_thunk_matches`, with the system answering from the numbers given.
fn assert_thunk_matches_answering(routine: &str, thunk: Thunk, answers: &[u32]) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for window in WINDOWS {
        for variant in 0..VARIANTS {
            let disabled = cycled(&DISABLED_BYTES, variant);
            let given = Given {
                numbers: [
                    cycled(&NUMBERS, variant),
                    cycled(&NUMBERS, variant + 1),
                    cycled(&NUMBERS, variant + 3),
                ],
                long_number: cycled(&LONG_NUMBERS, variant),
                title: cycled(&TITLES, variant),
                area: (variant % 2 == 0).then_some(AREA),
            };
            let handle = cycled(&HANDLES, variant);
            let enabled = cycled(&ENABLED_NUMBERS, variant + 1);
            let list_count = cycled(&LIST_COUNTS, variant);
            let desktop = cycled(&DESKTOPS, variant);
            let system_pair = cycled(&PAIRS, variant + 1);
            let answer = cycled(answers, variant);
            let mut title_bytes = [0u8; TITLE_BYTES];
            title_bytes[..given.title.len()].copy_from_slice(given.title);
            oracle_input.extend(window.to_le_bytes());
            oracle_input.extend(disabled.to_le_bytes());
            for number in given.numbers {
                oracle_input.extend(number.to_le_bytes());
            }
            oracle_input.extend(given.long_number.to_le_bytes());
            oracle_input.extend(title_bytes);
            oracle_input.push(u8::from(given.area.is_some()));
            extend_with_edges(&mut oracle_input, AREA);
            for number in [handle, enabled, list_count] {
                oracle_input.extend(number.to_le_bytes());
            }
            extend_with_edges(&mut oracle_input, desktop);
            for number in [system_pair.0, system_pair.1] {
                oracle_input.extend(number.to_le_bytes());
            }
            oracle_input.extend(answer.to_le_bytes());

            let mut system = NotingSystem {
                calls: Vec::new(),
                answer,
                desktop,
                pair: system_pair,
            };
            let mut objects = Objects {
                screen: Screen {
                    window: WindowRef(window),
                    color_table: FarPointer::NONE,
                    disabled,
                },
                control: Control {
                    system_window: handle,
                    ..Control::default()
                },
                button: Button {
                    system_window: handle,
                    action: Handler::NONE,
                    enabled,
                },
                menu: Menu { handle },
                font: Font { handle, height: 0 },
                list: ListWindow {
                    count: list_count,
                    item_windows: LISTED_WINDOWS.to_vec(),
                },
            };
            let outcome = thunk(&mut system, &mut objects, &given);
            ported_results.extend(outcome.result.to_le_bytes());
            ported_results.extend(outcome.pair.0.to_le_bytes());
            ported_results.extend(outcome.pair.1.to_le_bytes());
            ported_results.extend(objects.screen.window.0.to_le_bytes());
            ported_results.extend(objects.screen.disabled.to_le_bytes());
            ported_results.extend(objects.button.enabled.to_le_bytes());
            ported_results.push(system.calls.len() as u8);
            let mut noted_bytes = Vec::new();
            for noted in system.calls.iter().take(NOTED_CALLS) {
                extend_with_noted_call(&mut noted_bytes, noted);
            }
            noted_bytes.resize(NOTED_CALLS * NOTED_CALL_BYTES, 0);
            ported_results.extend(noted_bytes);
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

const THUNKS: [(&str, Thunk); 163] = [
    ("win_disable_1010_e459", |system, objects, _| {
        win_disable_1010_e459(system, &mut objects.screen);
        nothing()
    }),
    ("MSDoAllTasks_1010_e5bd", |system, _, _| {
        msdo_all_tasks_1010_e5bd(system);
        nothing()
    }),
    ("win_enable_1010_e4d4", |system, objects, _| {
        win_enable_1010_e4d4(system, &mut objects.screen);
        nothing()
    }),
    ("MSDoAllTasks_1008_ce3f", |system, _, _| {
        msdo_all_tasks_1008_ce3f(system);
        nothing()
    }),
    ("MSDoAllTasks_1048_d701", |system, _, _| {
        msdo_all_tasks_1048_d701(system);
        nothing()
    }),
    ("MSDoAllTasks_1050_8be7", |system, _, _| {
        msdo_all_tasks_1050_8be7(system);
        nothing()
    }),
    ("MSHideWindow_of_1050_8cd8", |system, objects, _| {
        mshide_window_of_1050_8cd8(system, &objects.screen);
        nothing()
    }),
    ("call_message_pump", |system, _, _| {
        call_message_pump(system);
        nothing()
    }),
    ("MSDoAllTasks_1010_2a54", |system, _, _| {
        msdo_all_tasks_1010_2a54(system);
        nothing()
    }),
    ("MSDoAllTasks_1058_bc15", |system, _, _| {
        msdo_all_tasks_1058_bc15(system);
        nothing()
    }),
    ("MSHideWindow_of_1048_d4d5", |system, objects, _| {
        mshide_window_of_1048_d4d5(system, &objects.screen);
        nothing()
    }),
    ("MSWaitTicks_1048_dbd6", |system, _, given| {
        mswait_ticks_1048_dbd6(system, given.numbers[0]);
        nothing()
    }),
    ("win_center_1050_851f", |system, objects, _| {
        win_center_1050_851f(system, &objects.screen);
        nothing()
    }),
    ("MSDoAllTasks_1030_e5fe", |system, _, _| {
        msdo_all_tasks_1030_e5fe(system);
        nothing()
    }),
    ("MSDoAllTasks_1038_e2a2", |system, _, _| {
        msdo_all_tasks_1038_e2a2(system);
        nothing()
    }),
    ("MSDoAllTasks_1040_ac99", |system, _, _| {
        msdo_all_tasks_1040_ac99(system);
        nothing()
    }),
    ("MSDoAllTasks_1060_6149", |system, _, _| {
        msdo_all_tasks_1060_6149(system);
        nothing()
    }),
    ("MSDoTask_1030_e630", |system, _, _| {
        number(msdo_task_1030_e630(system))
    }),
    ("MSFlushInput_1008_cefc", |system, _, _| {
        msflush_input_1008_cefc(system);
        nothing()
    }),
    ("MSHideWindow_of_1030_e647", |system, objects, _| {
        mshide_window_of_1030_e647(system, &objects.screen);
        nothing()
    }),
    ("MSWaitTicks_1010_e5f6", |system, _, given| {
        mswait_ticks_1010_e5f6(system, given.numbers[0]);
        nothing()
    }),
    ("win_center_1030_e5d9", |system, objects, _| {
        win_center_1030_e5d9(system, &objects.screen);
        nothing()
    }),
    ("win_hide_1008_d0bc", |system, objects, _| {
        win_hide_1008_d0bc(system, &objects.screen);
        nothing()
    }),
    ("win_set_focus", |system, objects, _| {
        win_set_focus(system, &objects.screen);
        nothing()
    }),
    ("win_show", |system, objects, _| {
        win_show(system, &objects.screen);
        nothing()
    }),
    ("MSDoAllTasks_1020_ac2d", |system, _, _| {
        msdo_all_tasks_1020_ac2d(system);
        nothing()
    }),
    ("MSDoAllTasks_1060_86b6", |system, _, _| {
        msdo_all_tasks_1060_86b6(system);
        nothing()
    }),
    ("MSDoTask_1010_2b2a", |system, _, _| {
        number(msdo_task_1010_2b2a(system))
    }),
    ("MSDoTask_1040_a7f5", |system, _, _| {
        number(msdo_task_1040_a7f5(system))
    }),
    ("MSDoTask_1048_db08", |system, _, _| {
        number(msdo_task_1048_db08(system))
    }),
    ("MSDoTask_1050_8d23", |system, _, _| {
        number(msdo_task_1050_8d23(system))
    }),
    ("MSFlushInput_1060_6713", |system, _, _| {
        msflush_input_1060_6713(system);
        nothing()
    }),
    ("MSGetTicks_1008_cee5", |system, _, _| {
        number(msget_ticks_1008_cee5(system))
    }),
    ("MSGetTicks_1010_2bbf", |system, _, _| {
        number(msget_ticks_1010_2bbf(system))
    }),
    ("MSGetTicks_1040_aaa0", |system, _, _| {
        number(msget_ticks_1040_aaa0(system))
    }),
    ("MSGetTicks_1060_87d0", |system, _, _| {
        number(msget_ticks_1060_87d0(system))
    }),
    ("MSHideWindow_of_1010_2b41", |system, objects, _| {
        mshide_window_of_1010_2b41(system, &objects.screen);
        nothing()
    }),
    ("MSHideWindow_of_1040_a80c", |system, objects, _| {
        mshide_window_of_1040_a80c(system, &objects.screen);
        nothing()
    }),
    ("MSSetFocus_of_1010_eb8f", |system, objects, _| {
        msset_focus_of_1010_eb8f(system, &objects.screen);
        nothing()
    }),
    ("MSSetFocus_of_1048_e0cd", |system, objects, _| {
        msset_focus_of_1048_e0cd(system, &objects.screen);
        nothing()
    }),
    ("MSShowWindow_of_1010_29c1", |system, objects, _| {
        msshow_window_of_1010_29c1(system, &objects.screen);
        nothing()
    }),
    ("MSShowWindow_of_1050_8ff2", |system, objects, _| {
        msshow_window_of_1050_8ff2(system, &objects.screen);
        nothing()
    }),
    ("MSShowWindow_of_1060_8623", |system, objects, _| {
        msshow_window_of_1060_8623(system, &objects.screen);
        nothing()
    }),
    ("dialog_dispose_window_1050_906a", |system, objects, _| {
        dialog_dispose_window_1050_906a(system, &mut objects.screen);
        nothing()
    }),
    ("win_center_1008_dacd", |system, objects, _| {
        win_center_1008_dacd(system, &objects.screen);
        nothing()
    }),
    ("win_center_1010_299c", |system, objects, _| {
        win_center_1010_299c(system, &objects.screen);
        nothing()
    }),
    ("win_center_1020_abcb", |system, objects, _| {
        win_center_1020_abcb(system, &objects.screen);
        nothing()
    }),
    ("win_center_1040_a778", |system, objects, _| {
        win_center_1040_a778(system, &objects.screen);
        nothing()
    }),
    ("win_center_1048_d80b", |system, objects, _| {
        win_center_1048_d80b(system, &objects.screen);
        nothing()
    }),
    ("win_center_1060_60e7", |system, objects, _| {
        win_center_1060_60e7(system, &objects.screen);
        nothing()
    }),
    ("win_disable_1050_8c93", |system, objects, _| {
        win_disable_1050_8c93(system, &mut objects.screen);
        nothing()
    }),
    ("win_enable_1050_82e1", |system, objects, _| {
        win_enable_1050_82e1(system, &mut objects.screen);
        nothing()
    }),
    ("MSDoAllTasks_1038_887b", |system, _, _| {
        msdo_all_tasks_1038_887b(system);
        nothing()
    }),
    ("MSDoTask_1060_87e7", |system, _, _| {
        number(msdo_task_1060_87e7(system))
    }),
    ("MSDoTask_1060_add3", |system, _, _| {
        number(msdo_task_1060_add3(system))
    }),
    ("MSFlushInput_1010_e5aa", |system, _, _| {
        msflush_input_1010_e5aa(system);
        nothing()
    }),
    ("MSFlushInput_1050_8d10", |system, _, _| {
        msflush_input_1050_8d10(system);
        nothing()
    }),
    ("MSFlushInput_1058_bba6", |system, _, _| {
        msflush_input_1058_bba6(system);
        nothing()
    }),
    ("MSGetTicks_1050_8cf9", |system, _, _| {
        number(msget_ticks_1050_8cf9(system))
    }),
    ("MSHideWindow_of_1010_eb6e", |system, objects, _| {
        mshide_window_of_1010_eb6e(system, &objects.screen);
        nothing()
    }),
    ("MSHideWindow_of_1020_ac40", |system, objects, _| {
        mshide_window_of_1020_ac40(system, &objects.screen);
        nothing()
    }),
    ("MSHideWindow_of_1060_691b", |system, objects, _| {
        mshide_window_of_1060_691b(system, &objects.screen);
        nothing()
    }),
    ("MSHideWindow_of_1060_87fe", |system, objects, _| {
        mshide_window_of_1060_87fe(system, &objects.screen);
        nothing()
    }),
    ("MSSetFocus_of_1008_d136", |system, objects, _| {
        msset_focus_of_1008_d136(system, &objects.screen);
        nothing()
    }),
    ("MSSetFocus_of_1038_e53e", |system, objects, _| {
        msset_focus_of_1038_e53e(system, &objects.screen);
        nothing()
    }),
    ("MSSetFocus_of_1040_b07b", |system, objects, _| {
        msset_focus_of_1040_b07b(system, &objects.screen);
        nothing()
    }),
    ("MSSetFocus_of_1050_954c", |system, objects, _| {
        msset_focus_of_1050_954c(system, &objects.screen);
        nothing()
    }),
    ("MSSetFocus_of_1058_c508", |system, objects, _| {
        msset_focus_of_1058_c508(system, &objects.screen);
        nothing()
    }),
    ("MSSetWinTitle_of_1008_dbb3", |system, objects, given| {
        msset_win_title_of_1008_dbb3(system, &objects.screen, given.title);
        nothing()
    }),
    ("MSSetWinTitle_of_1010_edd2", |system, objects, given| {
        msset_win_title_of_1010_edd2(system, &objects.screen, given.title);
        nothing()
    }),
    ("MSSetWinTitle_of_1038_e517", |system, objects, given| {
        msset_win_title_of_1038_e517(system, &objects.screen, given.title);
        nothing()
    }),
    ("MSSetWinTitle_of_1058_c555", |system, objects, given| {
        msset_win_title_of_1058_c555(system, &objects.screen, given.title);
        nothing()
    }),
    ("MSShowWindow_of_1010_f0a0", |system, objects, _| {
        msshow_window_of_1010_f0a0(system, &objects.screen);
        nothing()
    }),
    ("MSShowWindow_of_1020_b106", |system, objects, _| {
        msshow_window_of_1020_b106(system, &objects.screen);
        nothing()
    }),
    ("MSShowWindow_of_1030_ef7f", |system, objects, _| {
        msshow_window_of_1030_ef7f(system, &objects.screen);
        nothing()
    }),
    ("MSShowWindow_of_1038_8c1b", |system, objects, _| {
        msshow_window_of_1038_8c1b(system, &objects.screen);
        nothing()
    }),
    ("MSShowWindow_of_1040_b3ca", |system, objects, _| {
        msshow_window_of_1040_b3ca(system, &objects.screen);
        nothing()
    }),
    ("MSShowWindow_of_1048_ecce", |system, objects, _| {
        msshow_window_of_1048_ecce(system, &objects.screen);
        nothing()
    }),
    ("MSShowWindow_of_1058_c6e8", |system, objects, _| {
        msshow_window_of_1058_c6e8(system, &objects.screen);
        nothing()
    }),
    ("MSShowWindow_of_1060_6ce9", |system, objects, _| {
        msshow_window_of_1060_6ce9(system, &objects.screen);
        nothing()
    }),
    ("MSWaitTicks_1010_2d59", |system, _, given| {
        mswait_ticks_1010_2d59(system, given.numbers[0]);
        nothing()
    }),
    ("MSWaitTicks_1020_a9c5", |system, _, given| {
        mswait_ticks_1020_a9c5(system, given.numbers[0]);
        nothing()
    }),
    ("MSWaitTicks_1038_8927", |system, _, given| {
        mswait_ticks_1038_8927(system, given.numbers[0]);
        nothing()
    }),
    ("MSWaitTicks_1038_e2f1", |system, _, given| {
        mswait_ticks_1038_e2f1(system, given.numbers[0]);
        nothing()
    }),
    ("dialog_dispose_window_1010_ef10", |system, objects, _| {
        dialog_dispose_window_1010_ef10(system, &mut objects.screen);
        nothing()
    }),
    ("dialog_dispose_window_1020_af04", |system, objects, _| {
        dialog_dispose_window_1020_af04(system, &mut objects.screen);
        nothing()
    }),
    ("dialog_dispose_window_1040_b09c", |system, objects, _| {
        dialog_dispose_window_1040_b09c(system, &mut objects.screen);
        nothing()
    }),
    ("dialog_dispose_window_1048_e895", |system, objects, _| {
        dialog_dispose_window_1048_e895(system, &mut objects.screen);
        nothing()
    }),
    ("dialog_dispose_window_1058_c529", |system, objects, _| {
        dialog_dispose_window_1058_c529(system, &mut objects.screen);
        nothing()
    }),
    ("dialog_dispose_window_1060_6c08", |system, objects, _| {
        dialog_dispose_window_1060_6c08(system, &mut objects.screen);
        nothing()
    }),
    ("port_validate_rect", |system, objects, given| {
        port_validate_rect(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1008_eba9", |system, objects, given| {
        port_validate_rect_1008_eba9(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1010_3157", |system, objects, given| {
        port_validate_rect_1010_3157(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1010_edab", |system, objects, given| {
        port_validate_rect_1010_edab(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1020_b0df", |system, objects, given| {
        port_validate_rect_1020_b0df(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1030_ed3c", |system, objects, given| {
        port_validate_rect_1030_ed3c(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1038_8b15", |system, objects, given| {
        port_validate_rect_1038_8b15(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1038_e582", |system, objects, given| {
        port_validate_rect_1038_e582(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1040_b27d", |system, objects, given| {
        port_validate_rect_1040_b27d(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1050_94d4", |system, objects, given| {
        port_validate_rect_1050_94d4(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1058_c6c1", |system, objects, given| {
        port_validate_rect_1058_c6c1(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1060_6b4e", |system, objects, given| {
        port_validate_rect_1060_6b4e(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("port_validate_rect_1060_b0a8", |system, objects, given| {
        port_validate_rect_1060_b0a8(system, &objects.screen, given.area.as_ref());
        nothing()
    }),
    ("win_center_1038_8837", |system, objects, _| {
        win_center_1038_8837(system, &objects.screen);
        nothing()
    }),
    ("win_center_1058_c020", |system, objects, _| {
        win_center_1058_c020(system, &objects.screen);
        nothing()
    }),
    ("win_center_1060_85fe", |system, objects, _| {
        win_center_1060_85fe(system, &objects.screen);
        nothing()
    }),
    ("win_disable_1008_d766", |system, objects, _| {
        win_disable_1008_d766(system, &mut objects.screen);
        nothing()
    }),
    ("win_enable_1008_d809", |system, objects, _| {
        win_enable_1008_d809(system, &mut objects.screen);
        nothing()
    }),
    ("win_enable_1060_6798", |system, objects, _| {
        win_enable_1060_6798(system, &mut objects.screen);
        nothing()
    }),
    ("win_set_back_color_1008_d60e", |system, objects, given| {
        win_set_back_color_1008_d60e(system, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("win_set_back_color_1010_2978", |system, objects, given| {
        win_set_back_color_1010_2978(system, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("win_set_back_color_1048_e152", |system, objects, given| {
        win_set_back_color_1048_e152(system, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("win_set_back_color_1050_8f5c", |system, objects, given| {
        win_set_back_color_1050_8f5c(system, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("win_set_back_color_1060_85da", |system, objects, given| {
        win_set_back_color_1060_85da(system, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("win_set_title", |system, objects, given| {
        win_set_title(system, &objects.screen, given.title);
        nothing()
    }),
    ("MSGetTextLength_1050_8391", |system, objects, given| {
        number(msget_text_length_1050_8391(
            system,
            &objects.font,
            given.title,
        ))
    }),
    ("MSGetTextLength_1058_be29", |system, objects, given| {
        number(msget_text_length_1058_be29(
            system,
            &objects.font,
            given.title,
        ))
    }),
    ("MSGetLineHeight_1050_834b", |system, objects, _| {
        number(msget_line_height_1050_834b(system, &objects.font))
    }),
    ("MSGetTextLength_1010_e2d2", |system, objects, given| {
        number(msget_text_length_1010_e2d2(
            system,
            &objects.font,
            given.title,
        ))
    }),
    ("MSIsWindowMinimized_of_1048_d8ad", |system, objects, _| {
        number(msis_window_minimized_of_1048_d8ad(system, &objects.screen))
    }),
    ("Screen_LButtonPressed", |system, objects, given| {
        number(screen_lbutton_pressed(
            system,
            &objects.screen,
            given.numbers[0] as i8,
            given.numbers[1] as i8,
            given.numbers[2] as i8,
        ))
    }),
    ("ctl_flag_clear", |system, objects, _| {
        ctl_flag_clear(system, &mut objects.button);
        nothing()
    }),
    ("ColChild_IsSmallDesktop", |system, _, _| {
        number(col_child_is_small_desktop(system))
    }),
    ("MSEnableItem_1048_e2dd", |system, objects, given| {
        msenable_item_1048_e2dd(
            system,
            &objects.menu,
            given.long_number,
            given.numbers[0] as i8,
        );
        nothing()
    }),
    ("MSGetTextLength_1060_6977", |system, objects, given| {
        number(msget_text_length_1060_6977(
            system,
            &objects.font,
            given.title,
        ))
    }),
    ("MSHideControl_1010_e54d", |system, objects, _| {
        mshide_control_1010_e54d(system, &objects.control);
        nothing()
    }),
    ("MSHideControl_1060_669f", |system, objects, _| {
        mshide_control_1060_669f(system, &objects.control);
        nothing()
    }),
    ("MSShowControl_1010_e574", |system, objects, _| {
        msshow_control_1010_e574(system, &objects.control);
        nothing()
    }),
    ("ctl_flag_set", |system, objects, _| {
        ctl_flag_set(system, &mut objects.button);
        nothing()
    }),
    ("win_set_icon_1060_61b9", |system, objects, given| {
        win_set_icon_1060_61b9(system, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("MSShowControl_1050_8459", |system, objects, _| {
        msshow_control_1050_8459(system, &objects.control);
        nothing()
    }),
    ("get_mouse_pos_for", |system, objects, _| {
        pair(get_mouse_pos_for(system, &objects.screen))
    }),
    ("win_set_icon_1058_b9ab", |system, objects, given| {
        win_set_icon_1058_b9ab(system, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("MSDeleteMenuItem_1008_d791", |system, objects, given| {
        msdelete_menu_item_1008_d791(system, &objects.menu, given.numbers[0], given.numbers[1]);
        nothing()
    }),
    ("MSDeleteMenuItem_1048_e2bb", |system, objects, given| {
        msdelete_menu_item_1048_e2bb(system, &objects.menu, given.numbers[0], given.numbers[1]);
        nothing()
    }),
    ("MSEnableItem_1008_cec2", |system, objects, given| {
        msenable_item_1008_cec2(
            system,
            &objects.menu,
            given.long_number,
            given.numbers[0] as i8,
        );
        nothing()
    }),
    ("MSGetTextLength_1038_8713", |system, objects, given| {
        number(msget_text_length_1038_8713(
            system,
            &objects.font,
            given.title,
        ))
    }),
    ("MSGetTextLength_1040_44a9", |system, objects, given| {
        number(msget_text_length_1040_44a9(
            system,
            &objects.font,
            given.title,
        ))
    }),
    ("MSGetTextLength_1040_a8dd", |system, objects, given| {
        number(msget_text_length_1040_a8dd(
            system,
            &objects.font,
            given.title,
        ))
    }),
    ("MSGetTextLength_1048_dc4e", |system, objects, given| {
        number(msget_text_length_1048_dc4e(
            system,
            &objects.font,
            given.title,
        ))
    }),
    ("MSIsWindowMinimized_of_1060_67e4", |system, objects, _| {
        number(msis_window_minimized_of_1060_67e4(system, &objects.screen))
    }),
    ("MSShowControl_1058_c26f", |system, objects, _| {
        msshow_control_1058_c26f(system, &objects.control);
        nothing()
    }),
    ("MSShowControl_1060_68a5", |system, objects, _| {
        msshow_control_1060_68a5(system, &objects.control);
        nothing()
    }),
    ("Screen_ShiftKeyPressed", |system, _, _| {
        number(screen_shift_key_pressed(system))
    }),
    ("get_mouse_pos_for_1050_8f2b", |system, objects, _| {
        pair(get_mouse_pos_for_1050_8f2b(system, &objects.screen))
    }),
    ("scroll_get_range_ex_1060_adea", |system, objects, _| {
        pair(scroll_get_range_ex_1060_adea(system, &objects.screen))
    }),
    ("scroll_get_range_ex_1060_ae1d", |system, objects, _| {
        pair(scroll_get_range_ex_1060_ae1d(system, &objects.screen))
    }),
    ("submenu_of_1038_e55f", |system, objects, given| {
        number(submenu_of_1038_e55f(
            system,
            &objects.menu,
            given.numbers[0],
        ))
    }),
    ("submenu_of_1048_e8c1", |system, objects, given| {
        number(submenu_of_1048_e8c1(
            system,
            &objects.menu,
            given.numbers[0],
        ))
    }),
    ("submenu_of_1060_a938", |system, objects, given| {
        number(submenu_of_1060_a938(
            system,
            &objects.menu,
            given.numbers[0],
        ))
    }),
    ("win_set_drag_height_1048_d714", |system, objects, given| {
        win_set_drag_height_1048_d714(system, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("win_set_drag_height_1058_bb82", |system, objects, given| {
        win_set_drag_height_1058_bb82(system, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("win_set_icon_1038_e196", |system, objects, given| {
        win_set_icon_1038_e196(system, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("win_set_icon_1048_e191", |system, objects, given| {
        win_set_icon_1048_e191(system, &objects.screen, given.numbers[0]);
        nothing()
    }),
    ("Screen_RButtonPressed", |system, objects, given| {
        screen_rbutton_pressed(
            system,
            &objects.screen,
            given.numbers[0] as i8,
            given.numbers[1],
            given.numbers[2],
        );
        nothing()
    }),
    ("is_ctrl_held", |system, _, _| number(is_ctrl_held(system))),
    ("list_hide_items", |system, objects, _| {
        list_hide_items(system, &objects.list);
        nothing()
    }),
    ("pump_messages_syskey", |system, _, _| {
        number(pump_messages_syskey(system))
    }),
    ("shift_key", |system, _, _| number(shift_key(system))),
    ("FreezeMenus", |system, objects, _| {
        freeze_menus(system, &objects.menu);
        nothing()
    }),
    ("Popup_edit_y_size", |system, objects, _| {
        number(popup_edit_y_size(system, &objects.font))
    }),
    ("Popup_button_y_size", |system, objects, given| {
        let popup = Popup {
            vertical_padding: given.numbers[0],
            ..Popup::default()
        };
        number(popup_button_y_size(system, &popup, &objects.font))
    }),
    ("Popup_button_x_size", |system, objects, given| {
        let popup = Popup {
            horizontal_gap: given.numbers[1],
            ..Popup::default()
        };
        number(popup_button_x_size(
            system,
            &popup,
            &objects.font,
            given.title,
        ))
    }),
];

#[test]
fn each_call_on_the_window_system_matches_the_original() {
    for (routine, thunk) in THUNKS {
        assert_thunk_matches(routine, thunk);
    }
}

#[test]
#[should_panic(expected = "list_hide_items reads item 4 of 4")]
fn a_list_that_counts_more_windows_than_it_has_is_refused() {
    let list = ListWindow {
        count: 5,
        item_windows: vec![0; 4],
    };
    let mut system = NotingSystem {
        calls: Vec::new(),
        answer: 0,
        desktop: DESKTOPS[0],
        pair: (0, 0),
    };
    list_hide_items(&mut system, &list);
}

/// Left out: line heights past 6553 either way, whose fifths do not fit 16 bits; the
/// oracle's 32-bit product would then be quartered differently from the original's.
#[test]
fn popup_item_y_size_matches_the_original() {
    /// Heights whose line and a quarter is below, at and above an item's width, heights
    /// above that width, the largest kept, and two below nought.
    const LINE_HEIGHTS: [u32; 12] = [0, 1, 12, 25, 26, 27, 32, 33, 100, 6553, 0xffff, 0xe667];
    let thunk: Thunk =
        |system, objects, _| number(popup_item_y_size(system, &Popup::default(), &objects.font));
    assert_thunk_matches_answering("Popup_item_y_size", thunk, &LINE_HEIGHTS);
}

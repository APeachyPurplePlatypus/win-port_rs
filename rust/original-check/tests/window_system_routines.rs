//! The game's calls on the system's windows and on the events waiting for them reach the
//! system as in the original: the same call, for the same window, with the same values.

use colonization_rules::far_pointer::FarPointer;
use colonization_rules::host::{TickClock, WindowSystem};
use colonization_rules::screen_area::Rect;
use colonization_rules::window_ref::{Screen, WindowRef};
use colonization_rules::window_system::*;
use original_check::assert_matches_original;

/// Matches `oracle/groups/window_system.c`.
const TITLE_BYTES: usize = 16;
const NOTED_CALLS: usize = 2;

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
}

/// One call on the system, as the oracle's stand-ins note it.
struct NotedCall {
    call: SystemCall,
    window: WindowRef,
    numbers: [i16; 2],
    title: [u8; TITLE_BYTES],
    area: Option<Rect>,
}

impl NotedCall {
    fn of(call: SystemCall, window: WindowRef) -> NotedCall {
        NotedCall {
            call,
            window,
            numbers: [0; 2],
            title: [0; TITLE_BYTES],
            area: None,
        }
    }
}

const NOTED_CALL_BYTES: usize = 1 + 4 + 2 * 2 + TITLE_BYTES + 1 + 4 * 2;

fn extend_with_edges(bytes: &mut Vec<u8>, area: Option<Rect>) {
    let edges = area.map_or([0; 4], |area| {
        [area.left, area.top, area.right, area.bottom]
    });
    for edge in edges {
        bytes.extend(edge.to_le_bytes());
    }
}

fn extend_with_noted_call(bytes: &mut Vec<u8>, noted: &NotedCall) {
    bytes.push(noted.call as u8);
    bytes.extend(noted.window.0.to_le_bytes());
    for number in noted.numbers {
        bytes.extend(number.to_le_bytes());
    }
    bytes.extend(noted.title);
    bytes.push(u8::from(noted.area.is_some()));
    extend_with_edges(bytes, noted.area);
}

/// A system that notes each call made on it and answers with the answer it was given.
struct NotingSystem {
    calls: Vec<NotedCall>,
    answer: u32,
}

impl NotingSystem {
    fn note(&mut self, call: SystemCall, window: WindowRef) -> &mut NotedCall {
        self.calls.push(NotedCall::of(call, window));
        self.calls.last_mut().expect("a call was just noted")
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
        self.note(SystemCall::CenterWindow, window).numbers = [x_shift, y_shift];
    }

    fn enable_window(&mut self, window: WindowRef, takes_input: bool) {
        self.note(SystemCall::EnableWindow, window).numbers[0] = i16::from(takes_input);
    }

    fn set_background(&mut self, window: WindowRef, color: u8) {
        self.note(SystemCall::SetBackground, window).numbers[0] = i16::from(color);
    }

    fn set_window_title(&mut self, window: WindowRef, title: &[u8]) {
        self.note(SystemCall::SetWindowTitle, window).title[..title.len()].copy_from_slice(title);
    }

    fn validate_rect(&mut self, window: WindowRef, area: Option<&Rect>) {
        self.note(SystemCall::ValidateRect, window).area = area.copied();
    }

    fn dispose_window(&mut self, window: WindowRef) -> WindowRef {
        self.note(SystemCall::DisposeWindow, window);
        WindowRef(self.answer)
    }
}

impl TickClock for NotingSystem {
    fn ticks(&mut self) -> i32 {
        self.answer as i32
    }
}

/// What a routine may be given besides the window object.
struct Given {
    number: i16,
    title: &'static [u8],
    area: Option<Rect>,
}

type Thunk = fn(&mut NotingSystem, &mut Screen, &Given) -> i32;

const WINDOWS: [u32; 3] = [0, 0x1048_d4d5, u32::MAX];
const DISABLED_BYTES: [i8; 3] = [0, 1, -1];
/// The last has a high byte, which the colour behind a window loses.
const NUMBERS: [i16; 4] = [0, 1, -1, 0x1fe];
const TITLES: [&[u8]; 3] = [b"", b"Colonization", b"fifteen letters"];
const AREA: Rect = Rect {
    left: 3,
    top: -5,
    right: 640,
    bottom: 480,
};
const ANSWERS: [u32; 3] = [0, 0x0001_8001, 0xfffe_7fff];

/// Each window, taking input and not, with each number, title, area or none, and answer
/// of the system; the values that are not the window change together.
fn assert_thunk_matches(routine: &str, thunk: Thunk) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for window in WINDOWS {
        for (variant, number) in NUMBERS.into_iter().enumerate() {
            let disabled = DISABLED_BYTES[variant % DISABLED_BYTES.len()];
            let given = Given {
                number,
                title: TITLES[variant % TITLES.len()],
                area: (variant % 2 == 0).then_some(AREA),
            };
            let answer = ANSWERS[variant % ANSWERS.len()];
            let mut title_bytes = [0u8; TITLE_BYTES];
            title_bytes[..given.title.len()].copy_from_slice(given.title);
            oracle_input.extend(window.to_le_bytes());
            oracle_input.extend(disabled.to_le_bytes());
            oracle_input.extend(number.to_le_bytes());
            oracle_input.extend(title_bytes);
            oracle_input.push(u8::from(given.area.is_some()));
            extend_with_edges(&mut oracle_input, Some(given.area.unwrap_or(AREA)));
            oracle_input.extend(answer.to_le_bytes());

            let mut system = NotingSystem {
                calls: Vec::new(),
                answer,
            };
            let mut screen = Screen {
                window: WindowRef(window),
                color_table: FarPointer::NONE,
                disabled,
            };
            let result = thunk(&mut system, &mut screen, &given);
            ported_results.extend(result.to_le_bytes());
            ported_results.extend(screen.window.0.to_le_bytes());
            ported_results.extend(screen.disabled.to_le_bytes());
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

const THUNKS: [(&str, Thunk); 115] = [
    ("win_disable_1010_e459", |system, screen, _| {
        win_disable_1010_e459(system, screen);
        0
    }),
    ("MSDoAllTasks_1010_e5bd", |system, _, _| {
        msdo_all_tasks_1010_e5bd(system);
        0
    }),
    ("win_enable_1010_e4d4", |system, screen, _| {
        win_enable_1010_e4d4(system, screen);
        0
    }),
    ("MSDoAllTasks_1008_ce3f", |system, _, _| {
        msdo_all_tasks_1008_ce3f(system);
        0
    }),
    ("MSDoAllTasks_1048_d701", |system, _, _| {
        msdo_all_tasks_1048_d701(system);
        0
    }),
    ("MSDoAllTasks_1050_8be7", |system, _, _| {
        msdo_all_tasks_1050_8be7(system);
        0
    }),
    ("MSHideWindow_of_1050_8cd8", |system, screen, _| {
        mshide_window_of_1050_8cd8(system, screen);
        0
    }),
    ("call_message_pump", |system, _, _| {
        call_message_pump(system);
        0
    }),
    ("MSDoAllTasks_1010_2a54", |system, _, _| {
        msdo_all_tasks_1010_2a54(system);
        0
    }),
    ("MSDoAllTasks_1058_bc15", |system, _, _| {
        msdo_all_tasks_1058_bc15(system);
        0
    }),
    ("MSHideWindow_of_1048_d4d5", |system, screen, _| {
        mshide_window_of_1048_d4d5(system, screen);
        0
    }),
    ("MSWaitTicks_1048_dbd6", |system, _, given| {
        mswait_ticks_1048_dbd6(system, given.number);
        0
    }),
    ("win_center_1050_851f", |system, screen, _| {
        win_center_1050_851f(system, screen);
        0
    }),
    ("MSDoAllTasks_1030_e5fe", |system, _, _| {
        msdo_all_tasks_1030_e5fe(system);
        0
    }),
    ("MSDoAllTasks_1038_e2a2", |system, _, _| {
        msdo_all_tasks_1038_e2a2(system);
        0
    }),
    ("MSDoAllTasks_1040_ac99", |system, _, _| {
        msdo_all_tasks_1040_ac99(system);
        0
    }),
    ("MSDoAllTasks_1060_6149", |system, _, _| {
        msdo_all_tasks_1060_6149(system);
        0
    }),
    ("MSDoTask_1030_e630", |system, _, _| {
        i32::from(msdo_task_1030_e630(system))
    }),
    ("MSFlushInput_1008_cefc", |system, _, _| {
        msflush_input_1008_cefc(system);
        0
    }),
    ("MSHideWindow_of_1030_e647", |system, screen, _| {
        mshide_window_of_1030_e647(system, screen);
        0
    }),
    ("MSWaitTicks_1010_e5f6", |system, _, given| {
        mswait_ticks_1010_e5f6(system, given.number);
        0
    }),
    ("win_center_1030_e5d9", |system, screen, _| {
        win_center_1030_e5d9(system, screen);
        0
    }),
    ("win_hide_1008_d0bc", |system, screen, _| {
        win_hide_1008_d0bc(system, screen);
        0
    }),
    ("win_set_focus", |system, screen, _| {
        win_set_focus(system, screen);
        0
    }),
    ("win_show", |system, screen, _| {
        win_show(system, screen);
        0
    }),
    ("MSDoAllTasks_1020_ac2d", |system, _, _| {
        msdo_all_tasks_1020_ac2d(system);
        0
    }),
    ("MSDoAllTasks_1060_86b6", |system, _, _| {
        msdo_all_tasks_1060_86b6(system);
        0
    }),
    ("MSDoTask_1010_2b2a", |system, _, _| {
        i32::from(msdo_task_1010_2b2a(system))
    }),
    ("MSDoTask_1040_a7f5", |system, _, _| {
        i32::from(msdo_task_1040_a7f5(system))
    }),
    ("MSDoTask_1048_db08", |system, _, _| {
        i32::from(msdo_task_1048_db08(system))
    }),
    ("MSDoTask_1050_8d23", |system, _, _| {
        i32::from(msdo_task_1050_8d23(system))
    }),
    ("MSFlushInput_1060_6713", |system, _, _| {
        msflush_input_1060_6713(system);
        0
    }),
    ("MSGetTicks_1008_cee5", |system, _, _| {
        msget_ticks_1008_cee5(system)
    }),
    ("MSGetTicks_1010_2bbf", |system, _, _| {
        msget_ticks_1010_2bbf(system)
    }),
    ("MSGetTicks_1040_aaa0", |system, _, _| {
        msget_ticks_1040_aaa0(system)
    }),
    ("MSGetTicks_1060_87d0", |system, _, _| {
        msget_ticks_1060_87d0(system)
    }),
    ("MSHideWindow_of_1010_2b41", |system, screen, _| {
        mshide_window_of_1010_2b41(system, screen);
        0
    }),
    ("MSHideWindow_of_1040_a80c", |system, screen, _| {
        mshide_window_of_1040_a80c(system, screen);
        0
    }),
    ("MSSetFocus_of_1010_eb8f", |system, screen, _| {
        msset_focus_of_1010_eb8f(system, screen);
        0
    }),
    ("MSSetFocus_of_1048_e0cd", |system, screen, _| {
        msset_focus_of_1048_e0cd(system, screen);
        0
    }),
    ("MSShowWindow_of_1010_29c1", |system, screen, _| {
        msshow_window_of_1010_29c1(system, screen);
        0
    }),
    ("MSShowWindow_of_1050_8ff2", |system, screen, _| {
        msshow_window_of_1050_8ff2(system, screen);
        0
    }),
    ("MSShowWindow_of_1060_8623", |system, screen, _| {
        msshow_window_of_1060_8623(system, screen);
        0
    }),
    ("dialog_dispose_window_1050_906a", |system, screen, _| {
        dialog_dispose_window_1050_906a(system, screen);
        0
    }),
    ("win_center_1008_dacd", |system, screen, _| {
        win_center_1008_dacd(system, screen);
        0
    }),
    ("win_center_1010_299c", |system, screen, _| {
        win_center_1010_299c(system, screen);
        0
    }),
    ("win_center_1020_abcb", |system, screen, _| {
        win_center_1020_abcb(system, screen);
        0
    }),
    ("win_center_1040_a778", |system, screen, _| {
        win_center_1040_a778(system, screen);
        0
    }),
    ("win_center_1048_d80b", |system, screen, _| {
        win_center_1048_d80b(system, screen);
        0
    }),
    ("win_center_1060_60e7", |system, screen, _| {
        win_center_1060_60e7(system, screen);
        0
    }),
    ("win_disable_1050_8c93", |system, screen, _| {
        win_disable_1050_8c93(system, screen);
        0
    }),
    ("win_enable_1050_82e1", |system, screen, _| {
        win_enable_1050_82e1(system, screen);
        0
    }),
    ("MSDoAllTasks_1038_887b", |system, _, _| {
        msdo_all_tasks_1038_887b(system);
        0
    }),
    ("MSDoTask_1060_87e7", |system, _, _| {
        i32::from(msdo_task_1060_87e7(system))
    }),
    ("MSDoTask_1060_add3", |system, _, _| {
        i32::from(msdo_task_1060_add3(system))
    }),
    ("MSFlushInput_1010_e5aa", |system, _, _| {
        msflush_input_1010_e5aa(system);
        0
    }),
    ("MSFlushInput_1050_8d10", |system, _, _| {
        msflush_input_1050_8d10(system);
        0
    }),
    ("MSFlushInput_1058_bba6", |system, _, _| {
        msflush_input_1058_bba6(system);
        0
    }),
    ("MSGetTicks_1050_8cf9", |system, _, _| {
        msget_ticks_1050_8cf9(system)
    }),
    ("MSHideWindow_of_1010_eb6e", |system, screen, _| {
        mshide_window_of_1010_eb6e(system, screen);
        0
    }),
    ("MSHideWindow_of_1020_ac40", |system, screen, _| {
        mshide_window_of_1020_ac40(system, screen);
        0
    }),
    ("MSHideWindow_of_1060_691b", |system, screen, _| {
        mshide_window_of_1060_691b(system, screen);
        0
    }),
    ("MSHideWindow_of_1060_87fe", |system, screen, _| {
        mshide_window_of_1060_87fe(system, screen);
        0
    }),
    ("MSSetFocus_of_1008_d136", |system, screen, _| {
        msset_focus_of_1008_d136(system, screen);
        0
    }),
    ("MSSetFocus_of_1038_e53e", |system, screen, _| {
        msset_focus_of_1038_e53e(system, screen);
        0
    }),
    ("MSSetFocus_of_1040_b07b", |system, screen, _| {
        msset_focus_of_1040_b07b(system, screen);
        0
    }),
    ("MSSetFocus_of_1050_954c", |system, screen, _| {
        msset_focus_of_1050_954c(system, screen);
        0
    }),
    ("MSSetFocus_of_1058_c508", |system, screen, _| {
        msset_focus_of_1058_c508(system, screen);
        0
    }),
    ("MSSetWinTitle_of_1008_dbb3", |system, screen, given| {
        msset_win_title_of_1008_dbb3(system, screen, given.title);
        0
    }),
    ("MSSetWinTitle_of_1010_edd2", |system, screen, given| {
        msset_win_title_of_1010_edd2(system, screen, given.title);
        0
    }),
    ("MSSetWinTitle_of_1038_e517", |system, screen, given| {
        msset_win_title_of_1038_e517(system, screen, given.title);
        0
    }),
    ("MSSetWinTitle_of_1058_c555", |system, screen, given| {
        msset_win_title_of_1058_c555(system, screen, given.title);
        0
    }),
    ("MSShowWindow_of_1010_f0a0", |system, screen, _| {
        msshow_window_of_1010_f0a0(system, screen);
        0
    }),
    ("MSShowWindow_of_1020_b106", |system, screen, _| {
        msshow_window_of_1020_b106(system, screen);
        0
    }),
    ("MSShowWindow_of_1030_ef7f", |system, screen, _| {
        msshow_window_of_1030_ef7f(system, screen);
        0
    }),
    ("MSShowWindow_of_1038_8c1b", |system, screen, _| {
        msshow_window_of_1038_8c1b(system, screen);
        0
    }),
    ("MSShowWindow_of_1040_b3ca", |system, screen, _| {
        msshow_window_of_1040_b3ca(system, screen);
        0
    }),
    ("MSShowWindow_of_1048_ecce", |system, screen, _| {
        msshow_window_of_1048_ecce(system, screen);
        0
    }),
    ("MSShowWindow_of_1058_c6e8", |system, screen, _| {
        msshow_window_of_1058_c6e8(system, screen);
        0
    }),
    ("MSShowWindow_of_1060_6ce9", |system, screen, _| {
        msshow_window_of_1060_6ce9(system, screen);
        0
    }),
    ("MSWaitTicks_1010_2d59", |system, _, given| {
        mswait_ticks_1010_2d59(system, given.number);
        0
    }),
    ("MSWaitTicks_1020_a9c5", |system, _, given| {
        mswait_ticks_1020_a9c5(system, given.number);
        0
    }),
    ("MSWaitTicks_1038_8927", |system, _, given| {
        mswait_ticks_1038_8927(system, given.number);
        0
    }),
    ("MSWaitTicks_1038_e2f1", |system, _, given| {
        mswait_ticks_1038_e2f1(system, given.number);
        0
    }),
    ("dialog_dispose_window_1010_ef10", |system, screen, _| {
        dialog_dispose_window_1010_ef10(system, screen);
        0
    }),
    ("dialog_dispose_window_1020_af04", |system, screen, _| {
        dialog_dispose_window_1020_af04(system, screen);
        0
    }),
    ("dialog_dispose_window_1040_b09c", |system, screen, _| {
        dialog_dispose_window_1040_b09c(system, screen);
        0
    }),
    ("dialog_dispose_window_1048_e895", |system, screen, _| {
        dialog_dispose_window_1048_e895(system, screen);
        0
    }),
    ("dialog_dispose_window_1058_c529", |system, screen, _| {
        dialog_dispose_window_1058_c529(system, screen);
        0
    }),
    ("dialog_dispose_window_1060_6c08", |system, screen, _| {
        dialog_dispose_window_1060_6c08(system, screen);
        0
    }),
    ("port_validate_rect", |system, screen, given| {
        port_validate_rect(system, screen, given.area.as_ref());
        0
    }),
    ("port_validate_rect_1008_eba9", |system, screen, given| {
        port_validate_rect_1008_eba9(system, screen, given.area.as_ref());
        0
    }),
    ("port_validate_rect_1010_3157", |system, screen, given| {
        port_validate_rect_1010_3157(system, screen, given.area.as_ref());
        0
    }),
    ("port_validate_rect_1010_edab", |system, screen, given| {
        port_validate_rect_1010_edab(system, screen, given.area.as_ref());
        0
    }),
    ("port_validate_rect_1020_b0df", |system, screen, given| {
        port_validate_rect_1020_b0df(system, screen, given.area.as_ref());
        0
    }),
    ("port_validate_rect_1030_ed3c", |system, screen, given| {
        port_validate_rect_1030_ed3c(system, screen, given.area.as_ref());
        0
    }),
    ("port_validate_rect_1038_8b15", |system, screen, given| {
        port_validate_rect_1038_8b15(system, screen, given.area.as_ref());
        0
    }),
    ("port_validate_rect_1038_e582", |system, screen, given| {
        port_validate_rect_1038_e582(system, screen, given.area.as_ref());
        0
    }),
    ("port_validate_rect_1040_b27d", |system, screen, given| {
        port_validate_rect_1040_b27d(system, screen, given.area.as_ref());
        0
    }),
    ("port_validate_rect_1050_94d4", |system, screen, given| {
        port_validate_rect_1050_94d4(system, screen, given.area.as_ref());
        0
    }),
    ("port_validate_rect_1058_c6c1", |system, screen, given| {
        port_validate_rect_1058_c6c1(system, screen, given.area.as_ref());
        0
    }),
    ("port_validate_rect_1060_6b4e", |system, screen, given| {
        port_validate_rect_1060_6b4e(system, screen, given.area.as_ref());
        0
    }),
    ("port_validate_rect_1060_b0a8", |system, screen, given| {
        port_validate_rect_1060_b0a8(system, screen, given.area.as_ref());
        0
    }),
    ("win_center_1038_8837", |system, screen, _| {
        win_center_1038_8837(system, screen);
        0
    }),
    ("win_center_1058_c020", |system, screen, _| {
        win_center_1058_c020(system, screen);
        0
    }),
    ("win_center_1060_85fe", |system, screen, _| {
        win_center_1060_85fe(system, screen);
        0
    }),
    ("win_disable_1008_d766", |system, screen, _| {
        win_disable_1008_d766(system, screen);
        0
    }),
    ("win_enable_1008_d809", |system, screen, _| {
        win_enable_1008_d809(system, screen);
        0
    }),
    ("win_enable_1060_6798", |system, screen, _| {
        win_enable_1060_6798(system, screen);
        0
    }),
    ("win_set_back_color_1008_d60e", |system, screen, given| {
        win_set_back_color_1008_d60e(system, screen, given.number);
        0
    }),
    ("win_set_back_color_1010_2978", |system, screen, given| {
        win_set_back_color_1010_2978(system, screen, given.number);
        0
    }),
    ("win_set_back_color_1048_e152", |system, screen, given| {
        win_set_back_color_1048_e152(system, screen, given.number);
        0
    }),
    ("win_set_back_color_1050_8f5c", |system, screen, given| {
        win_set_back_color_1050_8f5c(system, screen, given.number);
        0
    }),
    ("win_set_back_color_1060_85da", |system, screen, given| {
        win_set_back_color_1060_85da(system, screen, given.number);
        0
    }),
    ("win_set_title", |system, screen, given| {
        win_set_title(system, screen, given.title);
        0
    }),
];

#[test]
fn each_call_on_the_window_system_matches_the_original() {
    for (routine, thunk) in THUNKS {
        assert_thunk_matches(routine, thunk);
    }
}

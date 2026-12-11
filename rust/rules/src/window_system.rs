//! The game's calls on the system's windows, menus, fonts, keys and mouse and on the events
//! waiting for them, under each of the names the original has for them.

use crate::control::{Button, Control, RadioSet};
use crate::control_chain::{dialog_win_set_default_control_focus, Controls};
use crate::drawing::{Font, Port};
use crate::host::{
    Drawing, SystemControls, TickClock, WindowSystem, KEY_KIND_CONTROL, KEY_KIND_SHIFT,
    KEY_KIND_WAITING,
};
use crate::list_window::ListWindow;
use crate::screen_area::{rect_width_1048_d69b, Rect};
use crate::window_object::{DialogWindow, Menu};
use crate::window_ref::{Screen, WindowRef};

/// The width of the game's own screen.
const WIDEST_SMALL_DESKTOP: i16 = 0x280;

fn own_window_or_none(screen: &Screen, own: i8) -> WindowRef {
    if own != 0 {
        screen.window
    } else {
        WindowRef::NONE
    }
}

/// The windows a list window lists.
///
/// Panics for a count above the windows the list has room for, where the original reads
/// what lies past them.
fn items_in_use(list: &ListWindow) -> &[i16] {
    let in_use = usize::try_from(list.count).unwrap_or(0);
    assert!(
        in_use <= list.item_windows.len(),
        "list_hide_items reads item {0} of {0}",
        list.item_windows.len()
    );
    &list.item_windows[..in_use]
}

/// The original's `win_disable_1010_e459`: notes that a window object takes no input, and has
/// the system refuse input for its window.
pub fn win_disable_1010_e459(system: &mut impl WindowSystem, screen: &mut Screen) {
    screen.disabled = 1;
    system.enable_window(screen.window, false);
}

/// The original's `MSDoAllTasks_1010_e5bd`: lets the system handle every event that is waiting.
pub fn msdo_all_tasks_1010_e5bd(system: &mut impl WindowSystem) {
    system.do_all_tasks();
}

/// The original's `win_enable_1010_e4d4`: notes that a window object takes input, and has the
/// system take input for its window.
pub fn win_enable_1010_e4d4(system: &mut impl WindowSystem, screen: &mut Screen) {
    screen.disabled = 0;
    system.enable_window(screen.window, true);
}

/// The original's `MSDoAllTasks_1008_ce3f`: lets the system handle every event that is waiting.
pub fn msdo_all_tasks_1008_ce3f(system: &mut impl WindowSystem) {
    system.do_all_tasks();
}

/// The original's `MSDoAllTasks_1048_d701`: lets the system handle every event that is waiting.
pub fn msdo_all_tasks_1048_d701(system: &mut impl WindowSystem) {
    system.do_all_tasks();
}

/// The original's `MSDoAllTasks_1050_8be7`: lets the system handle every event that is waiting.
pub fn msdo_all_tasks_1050_8be7(system: &mut impl WindowSystem) {
    system.do_all_tasks();
}

/// The original's `MSHideWindow_of_1050_8cd8`: hides a window object's window.
pub fn mshide_window_of_1050_8cd8(system: &mut impl WindowSystem, screen: &Screen) {
    system.hide_window(screen.window);
}

/// The original's `call_message_pump`: lets the system handle one waiting event.
pub fn call_message_pump(system: &mut impl WindowSystem) {
    system.do_task();
}

/// The original's `MSDoAllTasks_1010_2a54`: lets the system handle every event that is waiting.
pub fn msdo_all_tasks_1010_2a54(system: &mut impl WindowSystem) {
    system.do_all_tasks();
}

/// The original's `MSDoAllTasks_1058_bc15`: lets the system handle every event that is waiting.
pub fn msdo_all_tasks_1058_bc15(system: &mut impl WindowSystem) {
    system.do_all_tasks();
}

/// The original's `MSHideWindow_of_1048_d4d5`: hides a window object's window.
pub fn mshide_window_of_1048_d4d5(system: &mut impl WindowSystem, screen: &Screen) {
    system.hide_window(screen.window);
}

/// The original's `MSWaitTicks_1048_dbd6`: waits the given number of ticks.
pub fn mswait_ticks_1048_dbd6(system: &mut impl WindowSystem, ticks: i16) {
    system.wait_ticks(ticks);
}

/// The original's `MSWaitTicks_1068_d93a`: waits the given number of ticks.
pub fn mswait_ticks_1068_d93a(system: &mut impl WindowSystem, ticks: i16) {
    system.wait_ticks(ticks);
}

/// The original's `win_center_1050_851f`: puts a window object's window in the middle of the
/// screen.
pub fn win_center_1050_851f(system: &mut impl WindowSystem, screen: &Screen) {
    system.center_window(screen.window, 0, 0);
}

/// The original's `MSDoAllTasks_1030_e5fe`: lets the system handle every event that is waiting.
pub fn msdo_all_tasks_1030_e5fe(system: &mut impl WindowSystem) {
    system.do_all_tasks();
}

/// The original's `MSDoAllTasks_1038_e2a2`: lets the system handle every event that is waiting.
pub fn msdo_all_tasks_1038_e2a2(system: &mut impl WindowSystem) {
    system.do_all_tasks();
}

/// The original's `MSDoAllTasks_1040_ac99`: lets the system handle every event that is waiting.
pub fn msdo_all_tasks_1040_ac99(system: &mut impl WindowSystem) {
    system.do_all_tasks();
}

/// The original's `MSDoAllTasks_1060_6149`: lets the system handle every event that is waiting.
pub fn msdo_all_tasks_1060_6149(system: &mut impl WindowSystem) {
    system.do_all_tasks();
}

/// The original's `MSDoTask_1030_e630`: lets the system handle one waiting event, and gives
/// what the system answers.
pub fn msdo_task_1030_e630(system: &mut impl WindowSystem) -> i16 {
    system.do_task()
}

/// The original's `MSFlushInput_1008_cefc`: throws away the keys and clicks that are waiting.
pub fn msflush_input_1008_cefc(system: &mut impl WindowSystem) {
    system.flush_input();
}

/// The original's `MSHideWindow_of_1030_e647`: hides a window object's window.
pub fn mshide_window_of_1030_e647(system: &mut impl WindowSystem, screen: &Screen) {
    system.hide_window(screen.window);
}

/// The original's `MSWaitTicks_1010_e5f6`: waits the given number of ticks.
pub fn mswait_ticks_1010_e5f6(system: &mut impl WindowSystem, ticks: i16) {
    system.wait_ticks(ticks);
}

/// The original's `win_center_1030_e5d9`: puts a window object's window in the middle of the
/// screen.
pub fn win_center_1030_e5d9(system: &mut impl WindowSystem, screen: &Screen) {
    system.center_window(screen.window, 0, 0);
}

/// The original's `win_hide_1008_d0bc`: hides a window object's window.
pub fn win_hide_1008_d0bc(system: &mut impl WindowSystem, screen: &Screen) {
    system.hide_window(screen.window);
}

/// The original's `win_set_focus`: gives the keyboard to a window object's window.
pub fn win_set_focus(system: &mut impl WindowSystem, screen: &Screen) {
    system.set_focus(screen.window);
}

/// The original's `win_show`: shows a window object's window.
pub fn win_show(system: &mut impl WindowSystem, screen: &Screen) {
    system.show_window(screen.window);
}

/// The original's `MSDoAllTasks_1020_ac2d`: lets the system handle every event that is waiting.
pub fn msdo_all_tasks_1020_ac2d(system: &mut impl WindowSystem) {
    system.do_all_tasks();
}

/// The original's `MSDoAllTasks_1060_86b6`: lets the system handle every event that is waiting.
pub fn msdo_all_tasks_1060_86b6(system: &mut impl WindowSystem) {
    system.do_all_tasks();
}

/// The original's `MSDoTask_1010_2b2a`: lets the system handle one waiting event, and gives
/// what the system answers.
pub fn msdo_task_1010_2b2a(system: &mut impl WindowSystem) -> i16 {
    system.do_task()
}

/// The original's `MSDoTask_1040_a7f5`: lets the system handle one waiting event, and gives
/// what the system answers.
pub fn msdo_task_1040_a7f5(system: &mut impl WindowSystem) -> i16 {
    system.do_task()
}

/// The original's `MSDoTask_1048_db08`: lets the system handle one waiting event, and gives
/// what the system answers.
pub fn msdo_task_1048_db08(system: &mut impl WindowSystem) -> i16 {
    system.do_task()
}

/// The original's `MSDoTask_1050_8d23`: lets the system handle one waiting event, and gives
/// what the system answers.
pub fn msdo_task_1050_8d23(system: &mut impl WindowSystem) -> i16 {
    system.do_task()
}

/// The original's `MSFlushInput_1060_6713`: throws away the keys and clicks that are waiting.
pub fn msflush_input_1060_6713(system: &mut impl WindowSystem) {
    system.flush_input();
}

/// The original's `MSGetTicks_1008_cee5`: how long the program has been running, in ticks.
pub fn msget_ticks_1008_cee5(clock: &mut impl TickClock) -> i32 {
    clock.ticks()
}

/// The original's `MSGetTicks_1010_2bbf`: how long the program has been running, in ticks.
pub fn msget_ticks_1010_2bbf(clock: &mut impl TickClock) -> i32 {
    clock.ticks()
}

/// The original's `MSGetTicks_1040_aaa0`: how long the program has been running, in ticks.
pub fn msget_ticks_1040_aaa0(clock: &mut impl TickClock) -> i32 {
    clock.ticks()
}

/// The original's `MSGetTicks_1060_87d0`: how long the program has been running, in ticks.
pub fn msget_ticks_1060_87d0(clock: &mut impl TickClock) -> i32 {
    clock.ticks()
}

/// The original's `MSHideWindow_of_1010_2b41`: hides a window object's window.
pub fn mshide_window_of_1010_2b41(system: &mut impl WindowSystem, screen: &Screen) {
    system.hide_window(screen.window);
}

/// The original's `MSHideWindow_of_1040_a80c`: hides a window object's window.
pub fn mshide_window_of_1040_a80c(system: &mut impl WindowSystem, screen: &Screen) {
    system.hide_window(screen.window);
}

/// The original's `MSSetFocus_of_1010_eb8f`: gives the keyboard to a window object's window.
pub fn msset_focus_of_1010_eb8f(system: &mut impl WindowSystem, screen: &Screen) {
    system.set_focus(screen.window);
}

/// The original's `MSSetFocus_of_1048_e0cd`: gives the keyboard to a window object's window.
pub fn msset_focus_of_1048_e0cd(system: &mut impl WindowSystem, screen: &Screen) {
    system.set_focus(screen.window);
}

/// The original's `MSShowWindow_of_1010_29c1`: shows a window object's window.
pub fn msshow_window_of_1010_29c1(system: &mut impl WindowSystem, screen: &Screen) {
    system.show_window(screen.window);
}

/// The original's `MSShowWindow_of_1050_8ff2`: shows a window object's window.
pub fn msshow_window_of_1050_8ff2(system: &mut impl WindowSystem, screen: &Screen) {
    system.show_window(screen.window);
}

/// The original's `MSShowWindow_of_1060_8623`: shows a window object's window.
pub fn msshow_window_of_1060_8623(system: &mut impl WindowSystem, screen: &Screen) {
    system.show_window(screen.window);
}

/// The original's `dialog_dispose_window_1050_906a`: closes a window object's window, and
/// keeps in its place what the system gives back.
pub fn dialog_dispose_window_1050_906a(system: &mut impl WindowSystem, screen: &mut Screen) {
    screen.window = system.dispose_window(screen.window);
}

/// The original's `win_center_1008_dacd`: puts a window object's window in the middle of the
/// screen.
pub fn win_center_1008_dacd(system: &mut impl WindowSystem, screen: &Screen) {
    system.center_window(screen.window, 0, 0);
}

/// The original's `win_center_1010_299c`: puts a window object's window in the middle of the
/// screen.
pub fn win_center_1010_299c(system: &mut impl WindowSystem, screen: &Screen) {
    system.center_window(screen.window, 0, 0);
}

/// The original's `win_center_1020_abcb`: puts a window object's window in the middle of the
/// screen.
pub fn win_center_1020_abcb(system: &mut impl WindowSystem, screen: &Screen) {
    system.center_window(screen.window, 0, 0);
}

/// The original's `win_center_1040_a778`: puts a window object's window in the middle of the
/// screen.
pub fn win_center_1040_a778(system: &mut impl WindowSystem, screen: &Screen) {
    system.center_window(screen.window, 0, 0);
}

/// The original's `win_center_1048_d80b`: puts a window object's window in the middle of the
/// screen.
pub fn win_center_1048_d80b(system: &mut impl WindowSystem, screen: &Screen) {
    system.center_window(screen.window, 0, 0);
}

/// The original's `win_center_1060_60e7`: puts a window object's window in the middle of the
/// screen.
pub fn win_center_1060_60e7(system: &mut impl WindowSystem, screen: &Screen) {
    system.center_window(screen.window, 0, 0);
}

/// The original's `win_disable_1050_8c93`: notes that a window object takes no input, and has
/// the system refuse input for its window.
pub fn win_disable_1050_8c93(system: &mut impl WindowSystem, screen: &mut Screen) {
    screen.disabled = 1;
    system.enable_window(screen.window, false);
}

/// The original's `win_enable_1050_82e1`: notes that a window object takes input, and has the
/// system take input for its window.
pub fn win_enable_1050_82e1(system: &mut impl WindowSystem, screen: &mut Screen) {
    screen.disabled = 0;
    system.enable_window(screen.window, true);
}

/// The original's `MSDoAllTasks_1038_887b`: lets the system handle every event that is waiting.
pub fn msdo_all_tasks_1038_887b(system: &mut impl WindowSystem) {
    system.do_all_tasks();
}

/// The original's `MSDoTask_1060_87e7`: lets the system handle one waiting event, and gives
/// what the system answers.
pub fn msdo_task_1060_87e7(system: &mut impl WindowSystem) -> i16 {
    system.do_task()
}

/// The original's `MSDoTask_1060_add3`: lets the system handle one waiting event, and gives
/// what the system answers.
pub fn msdo_task_1060_add3(system: &mut impl WindowSystem) -> i16 {
    system.do_task()
}

/// The original's `MSFlushInput_1010_e5aa`: throws away the keys and clicks that are waiting.
pub fn msflush_input_1010_e5aa(system: &mut impl WindowSystem) {
    system.flush_input();
}

/// The original's `MSFlushInput_1050_8d10`: throws away the keys and clicks that are waiting.
pub fn msflush_input_1050_8d10(system: &mut impl WindowSystem) {
    system.flush_input();
}

/// The original's `MSFlushInput_1058_bba6`: throws away the keys and clicks that are waiting.
pub fn msflush_input_1058_bba6(system: &mut impl WindowSystem) {
    system.flush_input();
}

/// The original's `MSGetTicks_1050_8cf9`: how long the program has been running, in ticks.
pub fn msget_ticks_1050_8cf9(clock: &mut impl TickClock) -> i32 {
    clock.ticks()
}

/// The original's `MSHideWindow_of_1010_eb6e`: hides a window object's window.
pub fn mshide_window_of_1010_eb6e(system: &mut impl WindowSystem, screen: &Screen) {
    system.hide_window(screen.window);
}

/// The original's `MSHideWindow_of_1020_ac40`: hides a window object's window.
pub fn mshide_window_of_1020_ac40(system: &mut impl WindowSystem, screen: &Screen) {
    system.hide_window(screen.window);
}

/// The original's `MSHideWindow_of_1060_691b`: hides a window object's window.
pub fn mshide_window_of_1060_691b(system: &mut impl WindowSystem, screen: &Screen) {
    system.hide_window(screen.window);
}

/// The original's `MSHideWindow_of_1060_87fe`: hides a window object's window.
pub fn mshide_window_of_1060_87fe(system: &mut impl WindowSystem, screen: &Screen) {
    system.hide_window(screen.window);
}

/// The original's `MSSetFocus_of_1008_d136`: gives the keyboard to a window object's window.
pub fn msset_focus_of_1008_d136(system: &mut impl WindowSystem, screen: &Screen) {
    system.set_focus(screen.window);
}

/// The original's `MSSetFocus_of_1038_e53e`: gives the keyboard to a window object's window.
pub fn msset_focus_of_1038_e53e(system: &mut impl WindowSystem, screen: &Screen) {
    system.set_focus(screen.window);
}

/// The original's `MSSetFocus_of_1040_b07b`: gives the keyboard to a window object's window.
pub fn msset_focus_of_1040_b07b(system: &mut impl WindowSystem, screen: &Screen) {
    system.set_focus(screen.window);
}

/// The original's `MSSetFocus_of_1050_954c`: gives the keyboard to a window object's window.
pub fn msset_focus_of_1050_954c(system: &mut impl WindowSystem, screen: &Screen) {
    system.set_focus(screen.window);
}

/// The original's `MSSetFocus_of_1058_c508`: gives the keyboard to a window object's window.
pub fn msset_focus_of_1058_c508(system: &mut impl WindowSystem, screen: &Screen) {
    system.set_focus(screen.window);
}

/// The original's `MSSetWinTitle_of_1008_dbb3`: sets the title of a window object's window.
pub fn msset_win_title_of_1008_dbb3(system: &mut impl WindowSystem, screen: &Screen, title: &[u8]) {
    system.set_window_title(screen.window, title);
}

/// The original's `MSSetWinTitle_of_1010_edd2`: sets the title of a window object's window.
pub fn msset_win_title_of_1010_edd2(system: &mut impl WindowSystem, screen: &Screen, title: &[u8]) {
    system.set_window_title(screen.window, title);
}

/// The original's `MSSetWinTitle_of_1038_e517`: sets the title of a window object's window.
pub fn msset_win_title_of_1038_e517(system: &mut impl WindowSystem, screen: &Screen, title: &[u8]) {
    system.set_window_title(screen.window, title);
}

/// The original's `MSSetWinTitle_of_1058_c555`: sets the title of a window object's window.
pub fn msset_win_title_of_1058_c555(system: &mut impl WindowSystem, screen: &Screen, title: &[u8]) {
    system.set_window_title(screen.window, title);
}

/// The original's `MSShowWindow_of_1010_f0a0`: shows a window object's window.
pub fn msshow_window_of_1010_f0a0(system: &mut impl WindowSystem, screen: &Screen) {
    system.show_window(screen.window);
}

/// The original's `MSShowWindow_of_1020_b106`: shows a window object's window.
pub fn msshow_window_of_1020_b106(system: &mut impl WindowSystem, screen: &Screen) {
    system.show_window(screen.window);
}

/// The original's `MSShowWindow_of_1030_ef7f`: shows a window object's window.
pub fn msshow_window_of_1030_ef7f(system: &mut impl WindowSystem, screen: &Screen) {
    system.show_window(screen.window);
}

/// The original's `MSShowWindow_of_1038_8c1b`: shows a window object's window.
pub fn msshow_window_of_1038_8c1b(system: &mut impl WindowSystem, screen: &Screen) {
    system.show_window(screen.window);
}

/// The original's `MSShowWindow_of_1040_b3ca`: shows a window object's window.
pub fn msshow_window_of_1040_b3ca(system: &mut impl WindowSystem, screen: &Screen) {
    system.show_window(screen.window);
}

/// The original's `MSShowWindow_of_1048_ecce`: shows a window object's window.
pub fn msshow_window_of_1048_ecce(system: &mut impl WindowSystem, screen: &Screen) {
    system.show_window(screen.window);
}

/// The original's `MSShowWindow_of_1058_c6e8`: shows a window object's window.
pub fn msshow_window_of_1058_c6e8(system: &mut impl WindowSystem, screen: &Screen) {
    system.show_window(screen.window);
}

/// The original's `MSShowWindow_of_1060_6ce9`: shows a window object's window.
pub fn msshow_window_of_1060_6ce9(system: &mut impl WindowSystem, screen: &Screen) {
    system.show_window(screen.window);
}

/// The original's `MSWaitTicks_1010_2d59`: waits the given number of ticks.
pub fn mswait_ticks_1010_2d59(system: &mut impl WindowSystem, ticks: i16) {
    system.wait_ticks(ticks);
}

/// The original's `MSWaitTicks_1020_a9c5`: waits the given number of ticks.
pub fn mswait_ticks_1020_a9c5(system: &mut impl WindowSystem, ticks: i16) {
    system.wait_ticks(ticks);
}

/// The original's `MSWaitTicks_1038_8927`: waits the given number of ticks.
pub fn mswait_ticks_1038_8927(system: &mut impl WindowSystem, ticks: i16) {
    system.wait_ticks(ticks);
}

/// The original's `MSWaitTicks_1038_e2f1`: waits the given number of ticks.
pub fn mswait_ticks_1038_e2f1(system: &mut impl WindowSystem, ticks: i16) {
    system.wait_ticks(ticks);
}

/// The original's `dialog_dispose_window_1010_ef10`: closes a window object's window, and
/// keeps in its place what the system gives back.
pub fn dialog_dispose_window_1010_ef10(system: &mut impl WindowSystem, screen: &mut Screen) {
    screen.window = system.dispose_window(screen.window);
}

/// The original's `Screen_dtor`: closes a window object's window as the object ceases to
/// be, as `dialog_dispose_window_1010_ef10` does.
pub fn screen_dtor(system: &mut impl WindowSystem, screen: &mut Screen) {
    dialog_dispose_window_1010_ef10(system, screen);
}

/// The original's `dialog_dispose_window_1020_af04`: closes a window object's window, and
/// keeps in its place what the system gives back.
pub fn dialog_dispose_window_1020_af04(system: &mut impl WindowSystem, screen: &mut Screen) {
    screen.window = system.dispose_window(screen.window);
}

/// The original's `dialog_dispose_window_1040_b09c`: closes a window object's window, and
/// keeps in its place what the system gives back.
pub fn dialog_dispose_window_1040_b09c(system: &mut impl WindowSystem, screen: &mut Screen) {
    screen.window = system.dispose_window(screen.window);
}

/// The original's `dialog_dispose_window_1048_e895`: closes a window object's window, and
/// keeps in its place what the system gives back.
pub fn dialog_dispose_window_1048_e895(system: &mut impl WindowSystem, screen: &mut Screen) {
    screen.window = system.dispose_window(screen.window);
}

/// The original's `dialog_dispose_window_1058_c529`: closes a window object's window, and
/// keeps in its place what the system gives back.
pub fn dialog_dispose_window_1058_c529(system: &mut impl WindowSystem, screen: &mut Screen) {
    screen.window = system.dispose_window(screen.window);
}

/// The original's `dialog_dispose_window_1060_6c08`: closes a window object's window, and
/// keeps in its place what the system gives back.
pub fn dialog_dispose_window_1060_6c08(system: &mut impl WindowSystem, screen: &mut Screen) {
    screen.window = system.dispose_window(screen.window);
}

/// The original's `port_validate_rect`: tells the system that an area of a window object's
/// window needs no painting.
pub fn port_validate_rect(system: &mut impl WindowSystem, screen: &Screen, area: Option<&Rect>) {
    system.validate_rect(screen.window, area);
}

/// The original's `port_validate_rect_1008_eba9`: tells the system that an area of a window
/// object's window needs no painting.
pub fn port_validate_rect_1008_eba9(
    system: &mut impl WindowSystem,
    screen: &Screen,
    area: Option<&Rect>,
) {
    system.validate_rect(screen.window, area);
}

/// The original's `port_validate_rect_1010_3157`: tells the system that an area of a window
/// object's window needs no painting.
pub fn port_validate_rect_1010_3157(
    system: &mut impl WindowSystem,
    screen: &Screen,
    area: Option<&Rect>,
) {
    system.validate_rect(screen.window, area);
}

/// The original's `port_validate_rect_1010_edab`: tells the system that an area of a window
/// object's window needs no painting.
pub fn port_validate_rect_1010_edab(
    system: &mut impl WindowSystem,
    screen: &Screen,
    area: Option<&Rect>,
) {
    system.validate_rect(screen.window, area);
}

/// The original's `port_validate_rect_1020_b0df`: tells the system that an area of a window
/// object's window needs no painting.
pub fn port_validate_rect_1020_b0df(
    system: &mut impl WindowSystem,
    screen: &Screen,
    area: Option<&Rect>,
) {
    system.validate_rect(screen.window, area);
}

/// The original's `port_validate_rect_1030_ed3c`: tells the system that an area of a window
/// object's window needs no painting.
pub fn port_validate_rect_1030_ed3c(
    system: &mut impl WindowSystem,
    screen: &Screen,
    area: Option<&Rect>,
) {
    system.validate_rect(screen.window, area);
}

/// The original's `port_validate_rect_1038_8b15`: tells the system that an area of a window
/// object's window needs no painting.
pub fn port_validate_rect_1038_8b15(
    system: &mut impl WindowSystem,
    screen: &Screen,
    area: Option<&Rect>,
) {
    system.validate_rect(screen.window, area);
}

/// The original's `port_validate_rect_1038_e582`: tells the system that an area of a window
/// object's window needs no painting.
pub fn port_validate_rect_1038_e582(
    system: &mut impl WindowSystem,
    screen: &Screen,
    area: Option<&Rect>,
) {
    system.validate_rect(screen.window, area);
}

/// The original's `port_validate_rect_1040_b27d`: tells the system that an area of a window
/// object's window needs no painting.
pub fn port_validate_rect_1040_b27d(
    system: &mut impl WindowSystem,
    screen: &Screen,
    area: Option<&Rect>,
) {
    system.validate_rect(screen.window, area);
}

/// The original's `port_validate_rect_1050_94d4`: tells the system that an area of a window
/// object's window needs no painting.
pub fn port_validate_rect_1050_94d4(
    system: &mut impl WindowSystem,
    screen: &Screen,
    area: Option<&Rect>,
) {
    system.validate_rect(screen.window, area);
}

/// The original's `port_validate_rect_1058_c6c1`: tells the system that an area of a window
/// object's window needs no painting.
pub fn port_validate_rect_1058_c6c1(
    system: &mut impl WindowSystem,
    screen: &Screen,
    area: Option<&Rect>,
) {
    system.validate_rect(screen.window, area);
}

/// The original's `port_validate_rect_1060_6b4e`: tells the system that an area of a window
/// object's window needs no painting.
pub fn port_validate_rect_1060_6b4e(
    system: &mut impl WindowSystem,
    screen: &Screen,
    area: Option<&Rect>,
) {
    system.validate_rect(screen.window, area);
}

/// The original's `port_validate_rect_1060_b0a8`: tells the system that an area of a window
/// object's window needs no painting.
pub fn port_validate_rect_1060_b0a8(
    system: &mut impl WindowSystem,
    screen: &Screen,
    area: Option<&Rect>,
) {
    system.validate_rect(screen.window, area);
}

/// The original's `win_center_1038_8837`: puts a window object's window in the middle of the
/// screen.
pub fn win_center_1038_8837(system: &mut impl WindowSystem, screen: &Screen) {
    system.center_window(screen.window, 0, 0);
}

/// The original's `win_center_1058_c020`: puts a window object's window in the middle of the
/// screen.
pub fn win_center_1058_c020(system: &mut impl WindowSystem, screen: &Screen) {
    system.center_window(screen.window, 0, 0);
}

/// The original's `win_center_1060_85fe`: puts a window object's window in the middle of the
/// screen.
pub fn win_center_1060_85fe(system: &mut impl WindowSystem, screen: &Screen) {
    system.center_window(screen.window, 0, 0);
}

/// The original's `win_disable_1008_d766`: notes that a window object takes no input, and has
/// the system refuse input for its window.
pub fn win_disable_1008_d766(system: &mut impl WindowSystem, screen: &mut Screen) {
    screen.disabled = 1;
    system.enable_window(screen.window, false);
}

/// The original's `win_enable_1008_d809`: notes that a window object takes input, and has the
/// system take input for its window.
pub fn win_enable_1008_d809(system: &mut impl WindowSystem, screen: &mut Screen) {
    screen.disabled = 0;
    system.enable_window(screen.window, true);
}

/// The original's `win_enable_1060_6798`: notes that a window object takes input, and has the
/// system take input for its window.
pub fn win_enable_1060_6798(system: &mut impl WindowSystem, screen: &mut Screen) {
    screen.disabled = 0;
    system.enable_window(screen.window, true);
}

/// The original's `win_set_back_color_1008_d60e`: sets the colour behind a window object's
/// window. The system is given the low byte of the colour's number.
pub fn win_set_back_color_1008_d60e(system: &mut impl WindowSystem, screen: &Screen, color: i16) {
    system.set_background(screen.window, color as u8);
}

/// The original's `win_set_back_color_1010_2978`: sets the colour behind a window object's
/// window. The system is given the low byte of the colour's number.
pub fn win_set_back_color_1010_2978(system: &mut impl WindowSystem, screen: &Screen, color: i16) {
    system.set_background(screen.window, color as u8);
}

/// The original's `win_set_back_color_1048_e152`: sets the colour behind a window object's
/// window. The system is given the low byte of the colour's number.
pub fn win_set_back_color_1048_e152(system: &mut impl WindowSystem, screen: &Screen, color: i16) {
    system.set_background(screen.window, color as u8);
}

/// The original's `win_set_back_color_1050_8f5c`: sets the colour behind a window object's
/// window. The system is given the low byte of the colour's number.
pub fn win_set_back_color_1050_8f5c(system: &mut impl WindowSystem, screen: &Screen, color: i16) {
    system.set_background(screen.window, color as u8);
}

/// The original's `win_set_back_color_1060_85da`: sets the colour behind a window object's
/// window. The system is given the low byte of the colour's number.
pub fn win_set_back_color_1060_85da(system: &mut impl WindowSystem, screen: &Screen, color: i16) {
    system.set_background(screen.window, color as u8);
}

/// The original's `win_set_title`: sets the title of a window object's window.
pub fn win_set_title(system: &mut impl WindowSystem, screen: &Screen, title: &[u8]) {
    system.set_window_title(screen.window, title);
}

/// The original's `MSGetTextLength_1050_8391`: how wide a text is in a font, as the system
/// answers.
pub fn msget_text_length_1050_8391(
    system: &mut impl WindowSystem,
    font: &Font,
    text: &[u8],
) -> i16 {
    system.text_length(font.handle, text)
}

/// The original's `MSGetTextLength_1058_be29`: how wide a text is in a font, as the system
/// answers.
pub fn msget_text_length_1058_be29(
    system: &mut impl WindowSystem,
    font: &Font,
    text: &[u8],
) -> i16 {
    system.text_length(font.handle, text)
}

/// The original's `MSGetLineHeight_1050_834b`: how tall a font's lines are, as the system
/// answers.
pub fn msget_line_height_1050_834b(system: &mut impl WindowSystem, font: &Font) -> i16 {
    system.line_height(font.handle)
}

/// The original's `MSGetTextLength_1010_e2d2`: how wide a text is in a font, as the system
/// answers.
pub fn msget_text_length_1010_e2d2(
    system: &mut impl WindowSystem,
    font: &Font,
    text: &[u8],
) -> i16 {
    system.text_length(font.handle, text)
}

/// The original's `MSIsWindowMinimized_of_1048_d8ad`: whether a window object's window is an
/// icon, as the system answers.
pub fn msis_window_minimized_of_1048_d8ad(system: &mut impl WindowSystem, screen: &Screen) -> i16 {
    system.is_window_minimized(screen.window)
}

/// The original's `Screen_LButtonPressed`: asks the system about the left mouse button, for a
/// window object's window or for no window, and gives its answer.
pub fn screen_lbutton_pressed(
    system: &mut impl WindowSystem,
    screen: &Screen,
    own: i8,
    remove: i8,
    wait: i8,
) -> i16 {
    system.wait_mouse_button(own_window_or_none(screen, own), true, remove, wait)
}

/// The original's `ctl_flag_clear`: makes a button one that cannot be pressed, and asks for it
/// to be painted.
pub fn ctl_flag_clear(system: &mut impl WindowSystem, button: &mut Button) {
    button.enabled = 0;
    system.invalidate_control(button.system_window);
}

/// The original's `ColChild_IsSmallDesktop`: whether the desktop is no wider than the game's
/// own screen. The original is also handed a window, which it never reads.
pub fn col_child_is_small_desktop(system: &mut impl WindowSystem) -> i16 {
    let desktop = system.desktop_size();
    i16::from(rect_width_1048_d69b(&desktop) <= WIDEST_SMALL_DESKTOP)
}

/// The original's `MSEnableItem_1048_e2dd`: lets an item of a menu be chosen, or not.
pub fn msenable_item_1048_e2dd(
    system: &mut impl WindowSystem,
    menu: &Menu,
    item_id: u32,
    enable: i8,
) {
    system.enable_menu_item(menu.handle, item_id, enable);
}

/// The original's `MSGetTextLength_1060_6977`: how wide a text is in a font, as the system
/// answers.
pub fn msget_text_length_1060_6977(
    system: &mut impl WindowSystem,
    font: &Font,
    text: &[u8],
) -> i16 {
    system.text_length(font.handle, text)
}

/// The original's `MSHideControl_1010_e54d`: hides a control that has a window of its own.
pub fn mshide_control_1010_e54d(system: &mut impl WindowSystem, control: &Control) {
    if control.system_window != 0 {
        system.hide_control(control.system_window);
    }
}

/// The original's `MSHideControl_1060_669f`: hides a control that has a window of its own.
pub fn mshide_control_1060_669f(system: &mut impl WindowSystem, control: &Control) {
    if control.system_window != 0 {
        system.hide_control(control.system_window);
    }
}

/// The original's `MSShowControl_1010_e574`: shows a control that has a window of its own, and
/// asks for it to be painted.
pub fn msshow_control_1010_e574(system: &mut impl WindowSystem, control: &Control) {
    if control.system_window != 0 {
        system.show_control(control.system_window);
        system.invalidate_control(control.system_window);
    }
}

/// The original's `SRadioSet_Show`: shows the window of each button of a set, and asks for
/// it to be painted.
pub fn sradio_set_show(system: &mut (impl WindowSystem + SystemControls), radios: &RadioSet) {
    for place in 0..radios.count {
        let button_window = system.radio_button_window(radios.items, place);
        system.show_control(button_window);
        system.invalidate_control(button_window);
    }
}

/// The original's `ctl_flag_set`: makes a button one that can be pressed, and asks for it to
/// be painted.
pub fn ctl_flag_set(system: &mut impl WindowSystem, button: &mut Button) {
    button.enabled = 1;
    system.invalidate_control(button.system_window);
}

/// The original's `win_set_icon_1060_61b9`: sets the icon of a window object's window.
pub fn win_set_icon_1060_61b9(system: &mut impl WindowSystem, screen: &Screen, icon: i16) {
    system.set_window_icon(screen.window, icon);
}

/// The original's `MSShowControl_1050_8459`: shows a control that has a window of its own, and
/// asks for it to be painted.
pub fn msshow_control_1050_8459(system: &mut impl WindowSystem, control: &Control) {
    if control.system_window != 0 {
        system.show_control(control.system_window);
        system.invalidate_control(control.system_window);
    }
}

/// The original's `get_mouse_pos_for`: where the mouse is in a window object's window.
pub fn get_mouse_pos_for(system: &mut impl WindowSystem, screen: &Screen) -> (i16, i16) {
    system.mouse_position(screen.window)
}

/// The original's `win_set_icon_1058_b9ab`: sets the icon of a window object's window.
pub fn win_set_icon_1058_b9ab(system: &mut impl WindowSystem, screen: &Screen, icon: i16) {
    system.set_window_icon(screen.window, icon);
}

/// The original's `MSDeleteMenuItem_1008_d791`: takes an item out of a menu.
pub fn msdelete_menu_item_1008_d791(
    system: &mut impl WindowSystem,
    menu: &Menu,
    position: i16,
    item: i16,
) {
    system.delete_menu_item(menu.handle, position, item);
}

/// The original's `MSDeleteMenuItem_1048_e2bb`: takes an item out of a menu.
pub fn msdelete_menu_item_1048_e2bb(
    system: &mut impl WindowSystem,
    menu: &Menu,
    position: i16,
    item: i16,
) {
    system.delete_menu_item(menu.handle, position, item);
}

/// The original's `MSEnableItem_1008_cec2`: lets an item of a menu be chosen, or not.
pub fn msenable_item_1008_cec2(
    system: &mut impl WindowSystem,
    menu: &Menu,
    item_id: u32,
    enable: i8,
) {
    system.enable_menu_item(menu.handle, item_id, enable);
}

/// The original's `MSGetTextLength_1038_8713`: how wide a text is in a font, as the system
/// answers.
pub fn msget_text_length_1038_8713(
    system: &mut impl WindowSystem,
    font: &Font,
    text: &[u8],
) -> i16 {
    system.text_length(font.handle, text)
}

/// The original's `MSGetTextLength_1040_44a9`: how wide a text is in a font, as the system
/// answers.
pub fn msget_text_length_1040_44a9(
    system: &mut impl WindowSystem,
    font: &Font,
    text: &[u8],
) -> i16 {
    system.text_length(font.handle, text)
}

/// The original's `MSGetTextLength_1040_a8dd`: how wide a text is in a font, as the system
/// answers.
pub fn msget_text_length_1040_a8dd(
    system: &mut impl WindowSystem,
    font: &Font,
    text: &[u8],
) -> i16 {
    system.text_length(font.handle, text)
}

/// The original's `MSGetTextLength_1048_dc4e`: how wide a text is in a font, as the system
/// answers.
pub fn msget_text_length_1048_dc4e(
    system: &mut impl WindowSystem,
    font: &Font,
    text: &[u8],
) -> i16 {
    system.text_length(font.handle, text)
}

/// The original's `MSIsWindowMinimized_of_1060_67e4`: whether a window object's window is an
/// icon, as the system answers.
pub fn msis_window_minimized_of_1060_67e4(system: &mut impl WindowSystem, screen: &Screen) -> i16 {
    system.is_window_minimized(screen.window)
}

/// The original's `MSShowControl_1058_c26f`: shows a control that has a window of its own, and
/// asks for it to be painted.
pub fn msshow_control_1058_c26f(system: &mut impl WindowSystem, control: &Control) {
    if control.system_window != 0 {
        system.show_control(control.system_window);
        system.invalidate_control(control.system_window);
    }
}

/// The original's `MSShowControl_1060_68a5`: shows a control that has a window of its own, and
/// asks for it to be painted.
pub fn msshow_control_1060_68a5(system: &mut impl WindowSystem, control: &Control) {
    if control.system_window != 0 {
        system.show_control(control.system_window);
        system.invalidate_control(control.system_window);
    }
}

/// The original's `Screen_ShiftKeyPressed`: whether the shift key is down, as the system
/// answers. The original is also handed a window object, which it never reads.
pub fn screen_shift_key_pressed(system: &mut impl WindowSystem) -> i16 {
    system.is_key_pressed(KEY_KIND_SHIFT)
}

/// The original's `get_mouse_pos_for_1050_8f2b`: where the mouse is in a window object's
/// window.
pub fn get_mouse_pos_for_1050_8f2b(system: &mut impl WindowSystem, screen: &Screen) -> (i16, i16) {
    system.mouse_position(screen.window)
}

/// The original's `scroll_get_range_ex_1060_adea`: the least and greatest places of the scroll
/// bar across a window object's window.
pub fn scroll_get_range_ex_1060_adea(
    system: &mut impl WindowSystem,
    screen: &Screen,
) -> (i16, i16) {
    system.scroll_range(screen.window, false)
}

/// The original's `scroll_get_range_ex_1060_ae1d`: the least and greatest places of the scroll
/// bar down a window object's window.
pub fn scroll_get_range_ex_1060_ae1d(
    system: &mut impl WindowSystem,
    screen: &Screen,
) -> (i16, i16) {
    system.scroll_range(screen.window, true)
}

/// The original's `submenu_of_1038_e55f`: the menu that opens from a place in a menu, as the
/// system answers.
pub fn submenu_of_1038_e55f(system: &mut impl WindowSystem, menu: &Menu, position: i16) -> u16 {
    system.sub_menu(menu.handle, position)
}

/// The original's `submenu_of_1048_e8c1`: the menu that opens from a place in a menu, as the
/// system answers.
pub fn submenu_of_1048_e8c1(system: &mut impl WindowSystem, menu: &Menu, position: i16) -> u16 {
    system.sub_menu(menu.handle, position)
}

/// The original's `submenu_of_1060_a938`: the menu that opens from a place in a menu, as the
/// system answers.
pub fn submenu_of_1060_a938(system: &mut impl WindowSystem, menu: &Menu, position: i16) -> u16 {
    system.sub_menu(menu.handle, position)
}

/// The original's `submenu_append_item`: puts an item with an id at the end of a menu that
/// opens from the menu that opens from a place in a menu.
pub fn submenu_append_item(
    system: &mut impl WindowSystem,
    menu: &Menu,
    sub_menu_position: i16,
    position: i16,
    text: &[u8],
    id: u16,
) {
    let sub_menu = submenu_of_1060_a938(system, menu, sub_menu_position);
    system.append_sub_menu_item(sub_menu as i16, position, text, id);
}

/// The original's `menu_append_item`: puts an item with an id at the end of a menu.
pub fn menu_append_item(system: &mut impl WindowSystem, menu: i16, id: u16, text: &[u8]) {
    system.append_menu_item(menu, text, id);
}

/// The original's `MSDeleteMenu_1060_8ff9`: takes the item with an id out of a menu.
pub fn msdelete_menu_1060_8ff9(system: &mut impl WindowSystem, menu: i16, id: u16) {
    system.delete_menu_item_by_id(menu, id);
}

/// The original's `win_set_drag_height_1048_d714`: sets how much of the top of a window
/// object's window the mouse drags it by.
pub fn win_set_drag_height_1048_d714(
    system: &mut impl WindowSystem,
    screen: &Screen,
    drag_height: i16,
) {
    system.set_drag_height(screen.window, drag_height);
}

/// The original's `win_set_drag_height_1058_bb82`: sets how much of the top of a window
/// object's window the mouse drags it by.
pub fn win_set_drag_height_1058_bb82(
    system: &mut impl WindowSystem,
    screen: &Screen,
    drag_height: i16,
) {
    system.set_drag_height(screen.window, drag_height);
}

/// The original's `win_set_icon_1038_e196`: sets the icon of a window object's window.
pub fn win_set_icon_1038_e196(system: &mut impl WindowSystem, screen: &Screen, icon: i16) {
    system.set_window_icon(screen.window, icon);
}

/// The original's `win_set_icon_1048_e191`: sets the icon of a window object's window.
pub fn win_set_icon_1048_e191(system: &mut impl WindowSystem, screen: &Screen, icon: i16) {
    system.set_window_icon(screen.window, icon);
}

/// The original's `Screen_RButtonPressed`: asks the system about the right mouse button, for a
/// window object's window or for no window. The system is given the low bytes of the last two
/// numbers.
pub fn screen_rbutton_pressed(
    system: &mut impl WindowSystem,
    screen: &Screen,
    own: i8,
    remove: i16,
    wait: i16,
) {
    system.wait_mouse_button(
        own_window_or_none(screen, own),
        false,
        remove as i8,
        wait as i8,
    );
}

/// The original's `is_ctrl_held`: whether the control key is down, as the system answers.
pub fn is_ctrl_held(system: &mut impl WindowSystem) -> i16 {
    system.is_key_pressed(KEY_KIND_CONTROL)
}

/// The original's `list_hide_items`: hides the windows a list window lists.
pub fn list_hide_items(system: &mut impl WindowSystem, list: &ListWindow) {
    for item_window in items_in_use(list) {
        system.hide_control(*item_window);
    }
}

/// The original's `pump_messages_syskey`: handles the waiting events, and gives whether a key
/// was among them, as the system answers.
pub fn pump_messages_syskey(system: &mut impl WindowSystem) -> i16 {
    system.is_key_pressed(KEY_KIND_WAITING)
}

/// The original's `shift_key`: whether the shift key is down, asked for the main window.
pub fn shift_key(system: &mut impl WindowSystem) -> i16 {
    screen_shift_key_pressed(system)
}

/// The original's `Screen_LButtonDownNow`: whether the left mouse button is held down, as the
/// system answers. The original is also handed a window object, which it never reads.
pub fn screen_lbutton_down_now(system: &mut impl WindowSystem) -> i16 {
    system.is_left_button_down()
}

/// The original's `mouse_right_down_1060_a830`: whether the right mouse button is held down,
/// as the system answers.
pub fn mouse_right_down_1060_a830(system: &mut impl WindowSystem) -> i16 {
    system.is_right_button_down()
}

/// The original's `MSIsWindowMaximized_of`: whether a window object's window fills the screen,
/// as the system answers.
pub fn msis_window_maximized_of(system: &mut impl WindowSystem, screen: &Screen) -> i16 {
    system.is_window_maximized(screen.window)
}

/// The original's `MSMaximizeWindow_of`: makes a window object's window fill the screen.
pub fn msmaximize_window_of(system: &mut impl WindowSystem, screen: &Screen) {
    system.maximize_window(screen.window);
}

/// The original's `MSRestoreWindow_of`: gives a window object's window its own size back.
pub fn msrestore_window_of(system: &mut impl WindowSystem, screen: &Screen) {
    system.restore_window(screen.window);
}

/// The original's `win_move_to_rect`: moves and sizes a window object's window to an area.
pub fn win_move_to_rect(system: &mut impl WindowSystem, screen: &Screen, area: Option<&Rect>) {
    system.fit_window(screen.window, area);
}

/// The original's `MSGetSizeParent_of`: the inside of the window that a window object's window
/// is in.
pub fn msget_size_parent_of(system: &mut impl WindowSystem, screen: &Screen) -> Rect {
    system.parent_size(screen.window)
}

/// The original's `MSGetWinSize_of_1048_e1d6`: the size of a window object's window.
pub fn msget_win_size_of_1048_e1d6(system: &mut impl WindowSystem, screen: &Screen) -> Rect {
    system.window_size(screen.window)
}

/// The original's `MSSetCursor_of`: sets the pointer the mouse shows over a window object's
/// window.
pub fn msset_cursor_of(system: &mut impl WindowSystem, screen: &Screen, cursor: i16, now: i16) {
    system.set_cursor(screen.window, cursor, now);
}

/// The original's `win_load_cursor`: sets the pointer the mouse shows over a window object's
/// window to the one kept under a number.
pub fn win_load_cursor(system: &mut impl WindowSystem, screen: &Screen, cursor_id: i16) {
    system.set_cursor_by_id(screen.window, cursor_id);
}

/// The original's `MSModifyMenu_1048_e300`: gives an item of a menu a new text.
pub fn msmodify_menu_1048_e300(
    system: &mut impl WindowSystem,
    menu: &Menu,
    item_id: i32,
    text: &[u8],
) {
    system.set_menu_item_text(menu.handle, item_id, text);
}

/// The original's `MSSetSBRange`: sets the least and the greatest place of a scroll bar.
pub fn msset_sbrange(system: &mut impl WindowSystem, control: &Control, least: i16, greatest: i16) {
    system.set_scroll_bar_range(control.system_window, least, greatest);
}

/// The original's `copy_rect_to_screen`: copies an area of a game window's drawing port onto
/// its window, all the port's bounds where no area is given, and tells the system that the
/// area needs no painting.
pub fn copy_rect_to_screen(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
    area: Option<&Rect>,
) {
    let copied = area.unwrap_or(&port.bounds);
    host.copy_to_screen(port, screen, copied, copied);
    port_validate_rect(host, screen, Some(copied));
}

/// The original's `copy_rect_to_screen_1008_e5b8`: copies an area of a game window's drawing
/// port onto its window, all the port's bounds where no area is given, and tells the system
/// that the area needs no painting.
pub fn copy_rect_to_screen_1008_e5b8(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
    area: Option<&Rect>,
) {
    let copied = area.unwrap_or(&port.bounds);
    host.copy_to_screen(port, screen, copied, copied);
    port_validate_rect_1008_eba9(host, screen, Some(copied));
}

/// The original's `copy_rect_to_screen_1068_d86d`: copies an area of a game window's drawing
/// port onto its window, all the port's bounds where no area is given, and tells the system
/// that the area needs no painting.
pub fn copy_rect_to_screen_1068_d86d(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
    area: Option<&Rect>,
) {
    let copied = area.unwrap_or(&port.bounds);
    host.copy_to_screen(port, screen, copied, copied);
    port_validate_rect_1068_e34f(host, screen, copied);
}

/// The original's `port_validate_rect_1068_e34f`: tells the system that an area of a window
/// object's window needs no painting.
pub fn port_validate_rect_1068_e34f(system: &mut impl WindowSystem, screen: &Screen, area: &Rect) {
    system.validate_rect(screen.window, Some(area));
}

/// The original's `copy_rect_to_screen_1010_2f5a`: copies an area of a game window's drawing
/// port onto its window, all the port's bounds where no area is given, and tells the system
/// that the area needs no painting.
pub fn copy_rect_to_screen_1010_2f5a(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
    area: Option<&Rect>,
) {
    let copied = area.unwrap_or(&port.bounds);
    host.copy_to_screen(port, screen, copied, copied);
    port_validate_rect_1010_3157(host, screen, Some(copied));
}

/// The original's `copy_rect_to_screen_1010_e6a4`: copies an area of a game window's drawing
/// port onto its window, all the port's bounds where no area is given, and tells the system
/// that the area needs no painting.
pub fn copy_rect_to_screen_1010_e6a4(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
    area: Option<&Rect>,
) {
    let copied = area.unwrap_or(&port.bounds);
    host.copy_to_screen(port, screen, copied, copied);
    port_validate_rect_1010_edab(host, screen, Some(copied));
}

/// The original's `copy_rect_to_screen_1020_ae42`: copies an area of a game window's drawing
/// port onto its window, all the port's bounds where no area is given, and tells the system
/// that the area needs no painting.
pub fn copy_rect_to_screen_1020_ae42(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
    area: Option<&Rect>,
) {
    let copied = area.unwrap_or(&port.bounds);
    host.copy_to_screen(port, screen, copied, copied);
    port_validate_rect_1020_b0df(host, screen, Some(copied));
}

/// The original's `copy_rect_to_screen_1030_e699`: copies an area of a game window's drawing
/// port onto its window, all the port's bounds where no area is given, and tells the system
/// that the area needs no painting.
pub fn copy_rect_to_screen_1030_e699(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
    area: Option<&Rect>,
) {
    let copied = area.unwrap_or(&port.bounds);
    host.copy_to_screen(port, screen, copied, copied);
    port_validate_rect_1030_ed3c(host, screen, Some(copied));
}

/// The original's `copy_rect_to_screen_1038_888e`: copies an area of a game window's drawing
/// port onto its window, all the port's bounds where no area is given, and tells the system
/// that the area needs no painting.
pub fn copy_rect_to_screen_1038_888e(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
    area: Option<&Rect>,
) {
    let copied = area.unwrap_or(&port.bounds);
    host.copy_to_screen(port, screen, copied, copied);
    port_validate_rect_1038_8b15(host, screen, Some(copied));
}

/// The original's `copy_rect_to_screen_1038_e38f`: copies an area of a game window's drawing
/// port onto its window, all the port's bounds where no area is given, and tells the system
/// that the area needs no painting.
pub fn copy_rect_to_screen_1038_e38f(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
    area: Option<&Rect>,
) {
    let copied = area.unwrap_or(&port.bounds);
    host.copy_to_screen(port, screen, copied, copied);
    port_validate_rect_1038_e582(host, screen, Some(copied));
}

/// The original's `copy_rect_to_screen_1040_af03`: copies an area of a game window's drawing
/// port onto its window, all the port's bounds where no area is given, and tells the system
/// that the area needs no painting.
pub fn copy_rect_to_screen_1040_af03(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
    area: Option<&Rect>,
) {
    let copied = area.unwrap_or(&port.bounds);
    host.copy_to_screen(port, screen, copied, copied);
    port_validate_rect_1040_b27d(host, screen, Some(copied));
}

/// The original's `copy_rect_to_screen_1050_8bfa`: copies an area of a game window's drawing
/// port onto its window, all the port's bounds where no area is given, and tells the system
/// that the area needs no painting.
pub fn copy_rect_to_screen_1050_8bfa(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
    area: Option<&Rect>,
) {
    let copied = area.unwrap_or(&port.bounds);
    host.copy_to_screen(port, screen, copied, copied);
    port_validate_rect_1050_94d4(host, screen, Some(copied));
}

/// The original's `copy_rect_to_screen_1058_c340`: copies an area of a game window's drawing
/// port onto its window, all the port's bounds where no area is given, and tells the system
/// that the area needs no painting.
pub fn copy_rect_to_screen_1058_c340(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
    area: Option<&Rect>,
) {
    let copied = area.unwrap_or(&port.bounds);
    host.copy_to_screen(port, screen, copied, copied);
    port_validate_rect_1058_c6c1(host, screen, Some(copied));
}

/// The original's `copy_rect_to_screen_1060_631c`: copies an area of a game window's drawing
/// port onto its window, all the port's bounds where no area is given, and tells the system
/// that the area needs no painting.
pub fn copy_rect_to_screen_1060_631c(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
    area: Option<&Rect>,
) {
    let copied = area.unwrap_or(&port.bounds);
    host.copy_to_screen(port, screen, copied, copied);
    port_validate_rect_1060_6b4e(host, screen, Some(copied));
}

/// The original's `copy_rect_to_screen_1060_afe6`: copies an area of a game window's drawing
/// port onto its window, all the port's bounds where no area is given, and tells the system
/// that the area needs no painting.
pub fn copy_rect_to_screen_1060_afe6(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
    area: Option<&Rect>,
) {
    let copied = area.unwrap_or(&port.bounds);
    host.copy_to_screen(port, screen, copied, copied);
    port_validate_rect_1060_b0a8(host, screen, Some(copied));
}

/// The original's `copy_all_to_screen_1008_db30`: copies all of a game window's drawing port
/// onto its window.
pub fn copy_all_to_screen_1008_db30(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
) {
    copy_rect_to_screen_1008_e5b8(host, port, screen, None);
}

/// The original's `copy_all_to_screen_1010_2c4d`: copies all of a game window's drawing port
/// onto its window.
pub fn copy_all_to_screen_1010_2c4d(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
) {
    copy_rect_to_screen_1010_2f5a(host, port, screen, None);
}

/// The original's `copy_all_to_screen_1010_e3e6`: copies all of a game window's drawing port
/// onto its window.
pub fn copy_all_to_screen_1010_e3e6(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
) {
    copy_rect_to_screen_1010_e6a4(host, port, screen, None);
}

/// The original's `copy_all_to_screen_1020_abf0`: copies all of a game window's drawing port
/// onto its window.
pub fn copy_all_to_screen_1020_abf0(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
) {
    copy_rect_to_screen_1020_ae42(host, port, screen, None);
}

/// The original's `copy_all_to_screen_1030_e504`: copies all of a game window's drawing port
/// onto its window.
pub fn copy_all_to_screen_1030_e504(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
) {
    copy_rect_to_screen_1030_e699(host, port, screen, None);
}

/// The original's `copy_all_to_screen_1038_8819`: copies all of a game window's drawing port
/// onto its window.
pub fn copy_all_to_screen_1038_8819(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
) {
    copy_rect_to_screen_1038_888e(host, port, screen, None);
}

/// The original's `copy_all_to_screen_1038_e428`: copies all of a game window's drawing port
/// onto its window.
pub fn copy_all_to_screen_1038_e428(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
) {
    copy_rect_to_screen_1038_e38f(host, port, screen, None);
}

/// The original's `copy_all_to_screen_1040_abe0`: copies all of a game window's drawing port
/// onto its window.
pub fn copy_all_to_screen_1040_abe0(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
) {
    copy_rect_to_screen_1040_af03(host, port, screen, None);
}

/// The original's `copy_all_to_screen_1048_dd24`: copies all of a game window's drawing port
/// onto its window.
pub fn copy_all_to_screen_1048_dd24(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
) {
    copy_rect_to_screen(host, port, screen, None);
}

/// The original's `copy_all_to_screen_1050_843b`: copies all of a game window's drawing port
/// onto its window.
pub fn copy_all_to_screen_1050_843b(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
) {
    copy_rect_to_screen_1050_8bfa(host, port, screen, None);
}

/// The original's `copy_all_to_screen_1058_c1bf`: copies all of a game window's drawing port
/// onto its window.
pub fn copy_all_to_screen_1058_c1bf(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
) {
    copy_rect_to_screen_1058_c340(host, port, screen, None);
}

/// The original's `copy_all_to_screen_1060_610c`: copies all of a game window's drawing port
/// onto its window.
pub fn copy_all_to_screen_1060_610c(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
) {
    copy_rect_to_screen_1060_631c(host, port, screen, None);
}

/// The original's `copy_all_to_screen_1060_ae72`: copies all of a game window's drawing port
/// onto its window.
pub fn copy_all_to_screen_1060_ae72(
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    screen: &Screen,
) {
    copy_rect_to_screen_1060_afe6(host, port, screen, None);
}

/// The original's `win_show_and_focus_1008_dbda`: does to a window object's window what the
/// routine it calls first does, then gives the keyboard to the control of the window that
/// takes it first.
pub fn win_show_and_focus_1008_dbda(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    win_show(system, screen);
    dialog_win_set_default_control_focus(system, controls, screen, window);
}

/// The original's `win_show_and_focus_1010_2e7f`: does to a window object's window what the
/// routine it calls first does, then gives the keyboard to the control of the window that
/// takes it first.
pub fn win_show_and_focus_1010_2e7f(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    msshow_window_of_1010_29c1(system, screen);
    dialog_win_set_default_control_focus(system, controls, screen, window);
}

/// The original's `win_show_and_focus_1010_e4ff`: does to a window object's window what the
/// routine it calls first does, then gives the keyboard to the control of the window that
/// takes it first.
pub fn win_show_and_focus_1010_e4ff(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    msset_focus_of_1010_eb8f(system, screen);
    dialog_win_set_default_control_focus(system, controls, screen, window);
}

/// The original's `win_show_and_focus_1010_ecec`: does to a window object's window what the
/// routine it calls first does, then gives the keyboard to the control of the window that
/// takes it first.
pub fn win_show_and_focus_1010_ecec(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    msshow_window_of_1010_f0a0(system, screen);
    dialog_win_set_default_control_focus(system, controls, screen, window);
}

/// The original's `win_show_and_focus_1020_aedb`: does to a window object's window what the
/// routine it calls first does, then gives the keyboard to the control of the window that
/// takes it first.
pub fn win_show_and_focus_1020_aedb(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    msshow_window_of_1020_b106(system, screen);
    dialog_win_set_default_control_focus(system, controls, screen, window);
}

/// The original's `win_show_and_focus_1030_ecf6`: does to a window object's window what the
/// routine it calls first does, then gives the keyboard to the control of the window that
/// takes it first.
pub fn win_show_and_focus_1030_ecf6(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    msshow_window_of_1030_ef7f(system, screen);
    dialog_win_set_default_control_focus(system, controls, screen, window);
}

/// The original's `win_show_and_focus_1038_8aec`: does to a window object's window what the
/// routine it calls first does, then gives the keyboard to the control of the window that
/// takes it first.
pub fn win_show_and_focus_1038_8aec(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    msshow_window_of_1038_8c1b(system, screen);
    dialog_win_set_default_control_focus(system, controls, screen, window);
}

/// The original's `win_show_and_focus_1038_e279`: does to a window object's window what the
/// routine it calls first does, then gives the keyboard to the control of the window that
/// takes it first.
pub fn win_show_and_focus_1038_e279(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    msset_focus_of_1038_e53e(system, screen);
    dialog_win_set_default_control_focus(system, controls, screen, window);
}

/// The original's `win_show_and_focus_1040_ac70`: does to a window object's window what the
/// routine it calls first does, then gives the keyboard to the control of the window that
/// takes it first.
pub fn win_show_and_focus_1040_ac70(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    msset_focus_of_1040_b07b(system, screen);
    dialog_win_set_default_control_focus(system, controls, screen, window);
}

/// The original's `win_show_and_focus_1040_b052`: does to a window object's window what the
/// routine it calls first does, then gives the keyboard to the control of the window that
/// takes it first.
pub fn win_show_and_focus_1040_b052(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    msshow_window_of_1040_b3ca(system, screen);
    dialog_win_set_default_control_focus(system, controls, screen, window);
}

/// The original's `win_show_and_focus_1048_d8f7`: does to a window object's window what the
/// routine it calls first does, then gives the keyboard to the control of the window that
/// takes it first.
pub fn win_show_and_focus_1048_d8f7(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    msset_focus_of_1048_e0cd(system, screen);
    dialog_win_set_default_control_focus(system, controls, screen, window);
}

/// The original's `win_show_and_focus_1048_e7ca`: does to a window object's window what the
/// routine it calls first does, then gives the keyboard to the control of the window that
/// takes it first.
pub fn win_show_and_focus_1048_e7ca(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    msshow_window_of_1048_ecce(system, screen);
    dialog_win_set_default_control_focus(system, controls, screen, window);
}

/// The original's `win_show_and_focus_1050_911f`: does to a window object's window what the
/// routine it calls first does, then gives the keyboard to the control of the window that
/// takes it first.
pub fn win_show_and_focus_1050_911f(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    msset_focus_of_1050_954c(system, screen);
    dialog_win_set_default_control_focus(system, controls, screen, window);
}

/// The original's `win_show_and_focus_1050_94ab`: does to a window object's window what the
/// routine it calls first does, then gives the keyboard to the control of the window that
/// takes it first.
pub fn win_show_and_focus_1050_94ab(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    msshow_window_of_1050_8ff2(system, screen);
    dialog_win_set_default_control_focus(system, controls, screen, window);
}

/// The original's `win_show_and_focus_1058_bc47`: does to a window object's window what the
/// routine it calls first does, then gives the keyboard to the control of the window that
/// takes it first.
pub fn win_show_and_focus_1058_bc47(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    msset_focus_of_1058_c508(system, screen);
    dialog_win_set_default_control_focus(system, controls, screen, window);
}

/// The original's `win_show_and_focus_1058_c4df`: does to a window object's window what the
/// routine it calls first does, then gives the keyboard to the control of the window that
/// takes it first.
pub fn win_show_and_focus_1058_c4df(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    msshow_window_of_1058_c6e8(system, screen);
    dialog_win_set_default_control_focus(system, controls, screen, window);
}

/// The original's `win_show_and_focus_1060_6b25`: does to a window object's window what the
/// routine it calls first does, then gives the keyboard to the control of the window that
/// takes it first.
pub fn win_show_and_focus_1060_6b25(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    msshow_window_of_1060_6ce9(system, screen);
    dialog_win_set_default_control_focus(system, controls, screen, window);
}

/// The original's `win_show_and_focus_1060_8ae2`: does to a window object's window what the
/// routine it calls first does, then gives the keyboard to the control of the window that
/// takes it first.
pub fn win_show_and_focus_1060_8ae2(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    msshow_window_of_1060_8623(system, screen);
    dialog_win_set_default_control_focus(system, controls, screen, window);
}

/// The original's `win_take_focus`: does to a window object's window what the routine it calls
/// first does, then gives the keyboard to the control of the window that takes it first.
pub fn win_take_focus(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    win_set_focus(system, screen);
    dialog_win_set_default_control_focus(system, controls, screen, window);
}

/// The original's `show_window_1008_d117`: shows a game window and gives the keyboard to the
/// control of the window that takes it first.
pub fn show_window_1008_d117(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    win_show_and_focus_1008_dbda(system, controls, screen, window);
}

/// The original's `show_window_1010_2af0`: shows a game window and gives the keyboard to the
/// control of the window that takes it first.
pub fn show_window_1010_2af0(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    win_show_and_focus_1010_2e7f(system, controls, screen, window);
}

/// The original's `show_window_1010_e404`: shows a game window and gives the keyboard to the
/// control of the window that takes it first.
pub fn show_window_1010_e404(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    win_show_and_focus_1010_ecec(system, controls, screen, window);
}

/// The original's `show_window_1020_ac0e`: shows a game window and gives the keyboard to the
/// control of the window that takes it first.
pub fn show_window_1020_ac0e(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    win_show_and_focus_1020_aedb(system, controls, screen, window);
}

/// The original's `show_window_1030_e611`: shows a game window and gives the keyboard to the
/// control of the window that takes it first.
pub fn show_window_1030_e611(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    win_show_and_focus_1030_ecf6(system, controls, screen, window);
}

/// The original's `show_window_1038_885c`: shows a game window and gives the keyboard to the
/// control of the window that takes it first.
pub fn show_window_1038_885c(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    win_show_and_focus_1038_8aec(system, controls, screen, window);
}

/// The original's `show_window_1040_a79d`: shows a game window and gives the keyboard to the
/// control of the window that takes it first.
pub fn show_window_1040_a79d(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    win_show_and_focus_1040_b052(system, controls, screen, window);
}

/// The original's `show_window_1048_dd42`: shows a game window and gives the keyboard to the
/// control of the window that takes it first.
pub fn show_window_1048_dd42(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    win_show_and_focus_1048_e7ca(system, controls, screen, window);
}

/// The original's `show_window_1050_8bc8`: shows a game window and gives the keyboard to the
/// control of the window that takes it first.
pub fn show_window_1050_8bc8(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    win_show_and_focus_1050_94ab(system, controls, screen, window);
}

/// The original's `show_window_1058_bc28`: shows a game window and gives the keyboard to the
/// control of the window that takes it first.
pub fn show_window_1058_bc28(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    win_show_and_focus_1058_c4df(system, controls, screen, window);
}

/// The original's `show_window_1060_612a`: shows a game window and gives the keyboard to the
/// control of the window that takes it first.
pub fn show_window_1060_612a(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    win_show_and_focus_1060_6b25(system, controls, screen, window);
}

/// The original's `show_window_1060_87b1`: shows a game window and gives the keyboard to the
/// control of the window that takes it first.
pub fn show_window_1060_87b1(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    win_show_and_focus_1060_8ae2(system, controls, screen, window);
}

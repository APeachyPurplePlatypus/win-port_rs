//! Letting go of what a game window holds in the system.

use crate::drawing::Port;
use crate::host::{Drawing, WindowSystem};
use crate::port_setup::{
    grport_init_wh_1010_ee8c, grport_init_wh_1020_af30, grport_init_wh_1040_b0c8,
    grport_init_wh_1048_e613, grport_init_wh_1050_91ea, grport_init_wh_1058_c064,
    grport_init_wh_1060_65fc,
};
use crate::window_ref::Screen;
use crate::window_system::{
    dialog_dispose_window_1010_ef10, dialog_dispose_window_1020_af04,
    dialog_dispose_window_1040_b09c, dialog_dispose_window_1048_e895,
    dialog_dispose_window_1050_906a, dialog_dispose_window_1058_c529,
    dialog_dispose_window_1060_6c08,
};

/// The original's `win_release_1010_eb42`: has the system dispose of a game window's window,
/// and leaves the window's drawing port without a surface.
pub fn win_release_1010_eb42(
    host: &mut (impl Drawing + WindowSystem),
    port: &mut Port,
    screen: &mut Screen,
) {
    dialog_dispose_window_1010_ef10(host, screen);
    grport_init_wh_1010_ee8c(host, port);
}

/// The original's `win_release_1020_ac61`: has the system dispose of a game window's window,
/// and leaves the window's drawing port without a surface.
pub fn win_release_1020_ac61(
    host: &mut (impl Drawing + WindowSystem),
    port: &mut Port,
    screen: &mut Screen,
) {
    dialog_dispose_window_1020_af04(host, screen);
    grport_init_wh_1020_af30(host, port);
}

/// The original's `win_release_1040_acac`: has the system dispose of a game window's window,
/// and leaves the window's drawing port without a surface.
pub fn win_release_1040_acac(
    host: &mut (impl Drawing + WindowSystem),
    port: &mut Port,
    screen: &mut Screen,
) {
    dialog_dispose_window_1040_b09c(host, screen);
    grport_init_wh_1040_b0c8(host, port);
}

/// The original's `win_release_1048_e0a1`: has the system dispose of a game window's window,
/// and leaves the window's drawing port without a surface.
pub fn win_release_1048_e0a1(
    host: &mut (impl Drawing + WindowSystem),
    port: &mut Port,
    screen: &mut Screen,
) {
    dialog_dispose_window_1048_e895(host, screen);
    grport_init_wh_1048_e613(host, port);
}

/// The original's `win_release_1050_9148`: has the system dispose of a game window's window,
/// and leaves the window's drawing port without a surface.
pub fn win_release_1050_9148(
    host: &mut (impl Drawing + WindowSystem),
    port: &mut Port,
    screen: &mut Screen,
) {
    dialog_dispose_window_1050_906a(host, screen);
    grport_init_wh_1050_91ea(host, port);
}

/// The original's `win_release_1058_bca9`: has the system dispose of a game window's window,
/// and leaves the window's drawing port without a surface.
pub fn win_release_1058_bca9(
    host: &mut (impl Drawing + WindowSystem),
    port: &mut Port,
    screen: &mut Screen,
) {
    dialog_dispose_window_1058_c529(host, screen);
    grport_init_wh_1058_c064(host, port);
}

/// The original's `win_release_1060_659e`: has the system dispose of a game window's window,
/// and leaves the window's drawing port without a surface.
pub fn win_release_1060_659e(
    host: &mut (impl Drawing + WindowSystem),
    port: &mut Port,
    screen: &mut Screen,
) {
    dialog_dispose_window_1060_6c08(host, screen);
    grport_init_wh_1060_65fc(host, port);
}

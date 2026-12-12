//! The buttons of the window that plays the music on the game's disc.

use crate::dialog_buttons::CdControlWindow;
use crate::drawn_text::cdcontrol_win_draw_track;
use crate::game::Game;
use crate::host::{CdPlayer, Drawing, WindowSystem};
use crate::window_classes::ChildWindowParts;
use crate::window_ref::WindowRef;

const PLAY_BUTTON: i16 = 0x64;
const STOP_BUTTON: i16 = 0x65;
const PAUSE_BUTTON: i16 = 0x66;
const NEXT_TRACK_BUTTON: i16 = 0x67;
const PREVIOUS_TRACK_BUTTON: i16 = 0x68;
const TRAY_BUTTON: i16 = 0x69;
const FIRST_TRACK: i16 = 1;
const YES: i16 = 1;
const NO: i16 = 0;

/// The original's `CDControlWin_ButtonProc`: does what a button of the music window says to
/// the disc: plays the track shown, stops, pauses or goes on, shows and plays the next or
/// the previous track, or works the tray. The window is the one whose event is being
/// handled; a press of any other button does nothing. The original counts the disc's
/// tracks first, whichever button it was.
///
/// Panics for a button of the window while no window's event is being handled, where the
/// original reads and writes through a pointer to nothing.
pub fn cdcontrol_win_button_proc(
    game: &Game,
    host: &mut (impl CdPlayer + Drawing + WindowSystem),
    parts: &ChildWindowParts,
    window: &mut CdControlWindow,
    button: i16,
) {
    let track_count = host.cd_track_count();
    if !(PLAY_BUTTON..=TRAY_BUTTON).contains(&button) {
        return;
    }
    assert!(
        game.event_window != WindowRef::NONE,
        "CDControlWin_ButtonProc works the disc for no window"
    );
    match button {
        PLAY_BUTTON => {
            host.play_cd_track(window.track as u8);
            show_track(game, host, parts, window);
            window.stopped = NO;
        }
        STOP_BUTTON => {
            host.close_cd();
            window.stopped = YES;
        }
        PAUSE_BUTTON => toggle_pause(host, window),
        NEXT_TRACK_BUTTON if window.track != track_count => {
            window.track = window.track.wrapping_add(1);
            show_and_play_track(game, host, parts, window);
        }
        PREVIOUS_TRACK_BUTTON if window.track != FIRST_TRACK => {
            window.track = window.track.wrapping_sub(1);
            show_and_play_track(game, host, parts, window);
        }
        TRAY_BUTTON => work_the_tray(host, window),
        _ => {}
    }
}

fn show_track(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    parts: &ChildWindowParts,
    window: &CdControlWindow,
) {
    let game_window = &parts.window;
    cdcontrol_win_draw_track(
        game,
        host,
        &game_window.port,
        &game_window.screen,
        &parts.frame,
        window,
    );
}

/// Shows the track, and plays it unless the disc is stopped.
fn show_and_play_track(
    game: &Game,
    host: &mut (impl CdPlayer + Drawing + WindowSystem),
    parts: &ChildWindowParts,
    window: &CdControlWindow,
) {
    show_track(game, host, parts, window);
    if window.stopped == NO {
        host.play_cd_track(window.track as u8);
    }
}

fn toggle_pause(host: &mut impl CdPlayer, window: &mut CdControlWindow) {
    if window.paused != NO {
        host.unpause_cd();
        window.paused = NO;
    } else {
        host.pause_cd();
        window.paused = YES;
    }
}

fn work_the_tray(host: &mut impl CdPlayer, window: &mut CdControlWindow) {
    if window.tray_open != NO {
        host.close_cd();
        host.open_cd_tray();
        window.stopped = YES;
        window.tray_open = NO;
    } else {
        host.close_cd_tray();
        window.tray_open = YES;
    }
}

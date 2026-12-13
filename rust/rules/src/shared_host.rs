//! One host lent at once as the disc player and the clock, to the music routines that take
//! them apart: where the original reads one machine for both, the ticks the music reads
//! are the ticks the rest of the routine reads.

use std::cell::RefCell;

use crate::game::Game;
use crate::host::{CdPlayer, SoundPlayer, TickClock};
use crate::music::new_mood;

/// A share of a host: every share of the same host reaches it in turn.
pub struct SharedHost<'shares, 'host, H>(pub &'shares RefCell<&'host mut H>);

impl<H: CdPlayer> CdPlayer for SharedHost<'_, '_, H> {
    fn cd_time(&mut self) -> Option<(i16, i16)> {
        self.0.borrow_mut().cd_time()
    }

    fn cd_track_count(&mut self) -> i16 {
        self.0.borrow_mut().cd_track_count()
    }

    fn play_cd_track(&mut self, track: u8) -> i32 {
        self.0.borrow_mut().play_cd_track(track)
    }

    fn close_cd(&mut self) {
        self.0.borrow_mut().close_cd();
    }

    fn pause_cd(&mut self) {
        self.0.borrow_mut().pause_cd();
    }

    fn unpause_cd(&mut self) {
        self.0.borrow_mut().unpause_cd();
    }

    fn open_cd_tray(&mut self) {
        self.0.borrow_mut().open_cd_tray();
    }

    fn close_cd_tray(&mut self) {
        self.0.borrow_mut().close_cd_tray();
    }

    fn call_load_tray_when_a_track_ends(&mut self) {
        self.0.borrow_mut().call_load_tray_when_a_track_ends();
    }
}

impl<H: SoundPlayer> SoundPlayer for SharedHost<'_, '_, H> {
    fn play_sound(&mut self, file_name: &str) {
        self.0.borrow_mut().play_sound(file_name);
    }
}

impl<H: TickClock> TickClock for SharedHost<'_, '_, H> {
    fn ticks(&mut self) -> i32 {
        self.0.borrow_mut().ticks()
    }
}

/// Changes the group of tunes as [`new_mood`] does, the one host serving as the disc player
/// and the clock.
pub fn new_mood_with_one_host(
    game: &mut Game,
    host: &mut (impl CdPlayer + SoundPlayer + TickClock),
    mood: i16,
) {
    let shared = RefCell::new(host);
    new_mood(
        game,
        &mut SharedHost(&shared),
        &mut SharedHost(&shared),
        mood,
    );
}

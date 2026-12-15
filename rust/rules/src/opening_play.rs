//! Playing the opening through: its timer runs each of its ticks until it says it is done.

use crate::event_table::Handler;
use crate::game::Game;
use crate::host::WindowSystem;
use crate::opening::Opening;
use crate::window_system::msdo_all_tasks_1010_2a54;

/// The original's `Opening_TimerProc`, which the opening's timer calls.
pub const OPENING_TIMER_PROC: Handler = Handler(0x1010_0500);

const TICK_INTERVAL_MILLISECONDS: i16 = 150;
const UNTIL_STOPPED: i16 = -1;

/// The original's `Opening_Play`: has the opening's timer call each of its ticks, lets the
/// system handle events until the opening is done, then stops the timer and lets the
/// system handle what is left waiting.
pub fn opening_play(game: &mut Game, host: &mut impl WindowSystem, opening: &mut Opening) {
    let timer = host.start_timer(
        OPENING_TIMER_PROC,
        TICK_INTERVAL_MILLISECONDS,
        UNTIL_STOPPED,
    );
    while opening.sequence_done == 0 {
        host.do_opening_task(game, opening);
    }
    host.reset_timer(timer);
    msdo_all_tasks_1010_2a54(host);
}

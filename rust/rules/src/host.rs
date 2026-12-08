//! What the rules ask of the program around them.

use crate::screen_area::Rect;
use crate::window_ref::WindowRef;

/// Shows the player one of the game's messages and returns the player's answer.
pub trait MessageBoard {
    /// `text_key` names an entry of the game's text file. `original_argument` is the second
    /// argument the 1995 code gives its message routine; what it selects is not established
    /// yet, so it is passed through unchanged.
    fn show_message(&mut self, text_key: &str, original_argument: i16) -> i16;
}

/// How long the program has been running.
pub trait TickClock {
    /// The count the original reads when it reseeds its random numbers from elapsed time.
    fn ticks(&mut self) -> i32;
}

/// The windows of the system the game runs on, and the events waiting for them.
pub trait WindowSystem {
    /// Handles every event that is waiting.
    fn do_all_tasks(&mut self);
    /// Handles one waiting event. What the number given back says is not established yet.
    fn do_task(&mut self) -> i16;
    /// Throws away the keys and clicks that are waiting.
    fn flush_input(&mut self);
    fn wait_ticks(&mut self, ticks: i16);
    fn show_window(&mut self, window: WindowRef);
    fn hide_window(&mut self, window: WindowRef);
    /// Gives the keyboard to a window.
    fn set_focus(&mut self, window: WindowRef);
    /// Puts a window in the middle of the screen, shifted by the two numbers.
    fn center_window(&mut self, window: WindowRef, x_shift: i16, y_shift: i16);
    fn enable_window(&mut self, window: WindowRef, takes_input: bool);
    /// Sets the colour behind a window by its number in the palette.
    fn set_background(&mut self, window: WindowRef, color: u8);
    /// `title` is the text without the zero byte that ends it in the original.
    fn set_window_title(&mut self, window: WindowRef, title: &[u8]);
    /// Says that an area of a window needs no painting. `area` is `None` where the
    /// original hands the system no area.
    fn validate_rect(&mut self, window: WindowRef, area: Option<&Rect>);
    /// Closes a window, and gives what the original keeps in its place afterwards.
    fn dispose_window(&mut self, window: WindowRef) -> WindowRef;
}

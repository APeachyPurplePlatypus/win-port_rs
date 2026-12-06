//! What the rules ask of the program around them.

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

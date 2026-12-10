//! Laying a popup's lines of text out as the lines it shows, word-wrapped to its width.

use crate::host::WindowSystem;
use crate::popup::{Popup, PouredLine, POURED_LINE_SLOTS};
use crate::popup_lists::{LINE_FLAGS, LINE_NEXT, LINE_TEXT};
use crate::window_system::{msget_line_height_1050_834b, msget_text_length_1050_8391};

const ROUTINE: &str = "Popup_StringPourCalculate";
/// A line with either of these flags is shown whole on a line of its own.
const WHOLE_LINE_FLAGS: i16 = 3;
/// A whole line with this flag is centred in the popup's width.
const CENTRED_LINE_FLAG: i16 = 1;
/// The room between the left of the popup's text and the start of its lines.
const LEFT_MARGIN: i16 = 6;
/// The room kept free at the right of the popup's width.
const RIGHT_MARGIN: i16 = 6;
/// How far below its place a line's text is drawn.
const TEXT_DROP: i16 = 3;
const SPACE: u8 = b' ';
const END_OF_TEXT: u8 = 0;

/// Where the next piece of text goes, and how much room has been used.
struct Pouring {
    line_start_x: i16,
    room: i16,
    line_height: i16,
    space_width: i16,
    x: i16,
    y: i16,
    height: i16,
    width_used_on_the_line: i16,
    slot: usize,
}

/// How far a piece of text starting at one word reaches before it is too wide.
enum Reach {
    /// The text from the first word to the end fits, being this wide.
    ToTheEnd(i16),
    /// The text fits up to the space at this place, and the word after it does not.
    UpToTheSpaceAt(usize),
    /// Not even the first word fits.
    NotOneWord,
}

/// The original's `Popup_StringPourCalculate`: lays the popup's lines out into the lines
/// it shows, and gives the height they take, one line's height more than the last of
/// them. A line flagged as whole is shown on a line of its own, centred where it is so
/// flagged; any other is wrapped word by word, and its last piece leaves the next line of
/// text to go on after it. The slot after the last line shown holds no text.
pub fn popup_string_pour_calculate(system: &mut impl WindowSystem, popup: &mut Popup) -> i16 {
    let line_start_x = popup.text_left.wrapping_add(LEFT_MARGIN);
    let space_width = msget_text_length_1050_8391(system, &popup.font, &[SPACE]);
    let mut pouring = Pouring {
        line_start_x,
        room: popup.width.wrapping_sub(RIGHT_MARGIN),
        line_height: 0,
        space_width,
        x: line_start_x,
        y: popup.text_top,
        height: 0,
        width_used_on_the_line: 0,
        slot: 0,
    };
    pouring.line_height = msget_line_height_1050_834b(system, &popup.font);
    let mut line = popup.first_line;
    while let Some(place) = line {
        let flags = popup.arena.number_at(place + LINE_FLAGS, ROUTINE);
        let text = popup.arena.place_at(place + LINE_TEXT, ROUTINE);
        if flags & WHOLE_LINE_FLAGS != 0 {
            pour_whole_line(system, popup, &mut pouring, flags, text);
        } else if let Some(text) = text {
            pour_wrapped_line(system, popup, &mut pouring, text);
        }
        line = popup.arena.place_at(place + LINE_NEXT, ROUTINE);
    }
    pouring.height = pouring.height.wrapping_add(pouring.line_height);
    poured_line_slot(popup, pouring.slot).text = None;
    pouring.height
}

fn pour_whole_line(
    system: &mut impl WindowSystem,
    popup: &mut Popup,
    pouring: &mut Pouring,
    flags: i16,
    text: Option<usize>,
) {
    let text = text.unwrap_or_else(|| panic!("{ROUTINE} shows a whole line with no text"));
    let letters = text_from(popup, text);
    let indent = if flags & CENTRED_LINE_FLAG != 0 {
        let text_width = msget_text_length_1050_8391(system, &popup.font, letters);
        (popup.width >> 1).wrapping_sub(text_width >> 1)
    } else {
        0
    };
    let length = letters.len() as i16;
    let x = popup
        .text_left
        .wrapping_add(indent)
        .wrapping_add(LEFT_MARGIN);
    put_poured_line(popup, pouring, text, length, x);
    // BUG(1995) B74: the width used on the line is kept for the next wrapped line.
    pouring.move_down_a_line();
}

fn pour_wrapped_line(
    system: &mut impl WindowSystem,
    popup: &mut Popup,
    pouring: &mut Pouring,
    text: usize,
) {
    let mut start = text;
    loop {
        start = past_spaces(popup, start);
        match reach_from(system, popup, pouring, start) {
            Reach::NotOneWord => {
                if pouring.width_used_on_the_line == 0 {
                    // BUG(1995) B72: a word wider than the popup is tried again forever.
                    panic!("{ROUTINE} never ends: a word is wider than the popup");
                }
                pouring.start_empty_line();
            }
            Reach::UpToTheSpaceAt(end) => {
                let length = (end - start) as i16;
                put_poured_line(popup, pouring, start, length, pouring.x);
                pouring.start_empty_line();
                start = end;
            }
            Reach::ToTheEnd(text_width) => {
                let length = text_from(popup, start).len() as i16;
                put_poured_line(popup, pouring, start, length, pouring.x);
                let width_with_space = text_width.wrapping_add(pouring.space_width);
                pouring.width_used_on_the_line = pouring
                    .width_used_on_the_line
                    .wrapping_add(width_with_space);
                pouring.x = pouring.x.wrapping_add(width_with_space);
                return;
            }
        }
    }
}

/// Measures the text from `start` a word more at a time, up to each space and then to
/// the end, until it is too wide for what is left of the line.
fn reach_from(
    system: &mut impl WindowSystem,
    popup: &Popup,
    pouring: &Pouring,
    start: usize,
) -> Reach {
    let letters = text_from(popup, start);
    let mut word_start = 0;
    let mut space_before_word = None;
    loop {
        let space = letters[word_start..]
            .iter()
            .position(|&letter| letter == SPACE)
            .map(|offset| word_start + offset);
        let measured = &letters[..space.unwrap_or(letters.len())];
        let text_width = msget_text_length_1050_8391(system, &popup.font, measured);
        let is_too_wide = text_width.wrapping_add(pouring.width_used_on_the_line) > pouring.room;
        if is_too_wide {
            return match space_before_word {
                None => Reach::NotOneWord,
                Some(space) => Reach::UpToTheSpaceAt(start + space),
            };
        }
        let Some(space) = space else {
            return Reach::ToTheEnd(text_width);
        };
        space_before_word = Some(space);
        word_start = space + 1;
    }
}

impl Pouring {
    fn move_down_a_line(&mut self) {
        self.height = self.height.wrapping_add(self.line_height);
        self.y = self.y.wrapping_add(self.line_height);
        self.x = self.line_start_x;
    }

    fn start_empty_line(&mut self) {
        self.move_down_a_line();
        self.width_used_on_the_line = 0;
    }
}

fn put_poured_line(popup: &mut Popup, pouring: &mut Pouring, text: usize, length: i16, x: i16) {
    let y = pouring.y.wrapping_add(TEXT_DROP);
    *poured_line_slot(popup, pouring.slot) = PouredLine {
        text: Some(text),
        length,
        x,
        y,
    };
    pouring.slot += 1;
}

fn poured_line_slot(popup: &mut Popup, slot: usize) -> &mut PouredLine {
    // BUG(1995) B73: the original goes on writing past the last slot.
    popup
        .poured_lines
        .0
        .get_mut(slot)
        .unwrap_or_else(|| panic!("{ROUTINE} pours line {slot} of {POURED_LINE_SLOTS}"))
}

fn past_spaces(popup: &Popup, place: usize) -> usize {
    let spaces = text_from(popup, place)
        .iter()
        .take_while(|&&letter| letter == SPACE)
        .count();
    place + spaces
}

/// The letters of the text at `place` in the popup's block, up to its ending.
fn text_from(popup: &Popup, place: usize) -> &[u8] {
    let memory = popup.arena.locked_memory(ROUTINE);
    let rest = memory
        .get(place..)
        .unwrap_or_else(|| panic!("{ROUTINE} reads past the end of a heap's block"));
    let length = rest
        .iter()
        .position(|&letter| letter == END_OF_TEXT)
        .unwrap_or_else(|| panic!("{ROUTINE} reads a text with no ending"));
    &rest[..length]
}

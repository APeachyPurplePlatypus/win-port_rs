//! Which box of the dialogs that start a game the mouse is over.

use crate::drawn_text::CUSTOMIZE_BOX_COUNT;
use crate::screen_area::Rect;

/// Answered when the mouse is over no box.
pub const NO_BOX: i16 = 0;

/// A stretch of the screen across or down. Whether its ends belong to it differs between
/// the dialogs.
struct Span {
    first: i16,
    last: i16,
}

impl Span {
    fn holds_between_its_ends(&self, place: i16) -> bool {
        place > self.first && place < self.last
    }

    fn holds_with_its_ends(&self, place: i16) -> bool {
        place >= self.first && place <= self.last
    }
}

const DIFFICULTY_LEFT_COLUMN: Span = Span {
    first: 0x2d,
    last: 0xb6,
};
const DIFFICULTY_MIDDLE_COLUMN: Span = Span {
    first: 0xff,
    last: 0x188,
};
const DIFFICULTY_RIGHT_COLUMN: Span = Span {
    first: 0x1d1,
    last: 0x25a,
};
const DIFFICULTY_UPPER_ROW: Span = Span {
    first: 0x11,
    last: 0xe7,
};
const DIFFICULTY_LOWER_ROW: Span = Span {
    first: 0xf8,
    last: 0x1cf,
};

/// The original's `SetDifficulty_TrackMouse`: the level of difficulty whose box the mouse
/// is over, from one, or [`NO_BOX`]. Two levels are in the upper row, in its middle and
/// right columns, and three in the lower; the edges of a box are not part of it.
pub fn set_difficulty_track_mouse(x: i16, y: i16) -> i16 {
    let is_in = |column: &Span| column.holds_between_its_ends(x);
    if DIFFICULTY_UPPER_ROW.holds_between_its_ends(y) {
        if is_in(&DIFFICULTY_MIDDLE_COLUMN) {
            1
        } else if is_in(&DIFFICULTY_RIGHT_COLUMN) {
            2
        } else {
            NO_BOX
        }
    } else if DIFFICULTY_LOWER_ROW.holds_between_its_ends(y) {
        if is_in(&DIFFICULTY_LEFT_COLUMN) {
            3
        } else if is_in(&DIFFICULTY_MIDDLE_COLUMN) {
            4
        } else if is_in(&DIFFICULTY_RIGHT_COLUMN) {
            5
        } else {
            NO_BOX
        }
    } else {
        NO_BOX
    }
}

const NATIONS_LEFT_COLUMN: Span = Span {
    first: 0xdf,
    last: 0x18f,
};
const NATIONS_RIGHT_COLUMN: Span = Span {
    first: 0x1a6,
    last: 0x256,
};
const NATIONS_UPPER_ROW: Span = Span {
    first: 0x1e,
    last: 0xe6,
};
const NATIONS_LOWER_ROW: Span = Span {
    first: 0xfa,
    last: 0x1c2,
};

/// The original's `SetNations_TrackMouse`: the European power whose box the mouse is over,
/// from one, or [`NO_BOX`]. The first two powers are in the upper row and the others in
/// the lower; the edges of a box are part of it.
pub fn set_nations_track_mouse(x: i16, y: i16) -> i16 {
    let first_in_column = if NATIONS_LEFT_COLUMN.holds_with_its_ends(x) {
        1
    } else if NATIONS_RIGHT_COLUMN.holds_with_its_ends(x) {
        2
    } else {
        return NO_BOX;
    };
    if NATIONS_UPPER_ROW.holds_with_its_ends(y) {
        first_in_column
    } else if NATIONS_LOWER_ROW.holds_with_its_ends(y) {
        first_in_column + 2
    } else {
        NO_BOX
    }
}

/// The original's `Customize_TrackMouse`: the first of the dialog's boxes that the mouse
/// is over, from one, or [`NO_BOX`]. The edges of a box are part of it.
pub fn customize_track_mouse(boxes: &[Rect; CUSTOMIZE_BOX_COUNT], x: i16, y: i16) -> i16 {
    let is_over =
        |area: &Rect| area.left <= x && area.right >= x && area.top <= y && area.bottom >= y;
    boxes
        .iter()
        .position(is_over)
        .map_or(NO_BOX, |index| index as i16 + 1)
}

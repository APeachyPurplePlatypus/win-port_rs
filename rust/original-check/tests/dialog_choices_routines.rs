//! The routines that say which box of a dialog the mouse is over give the same results as
//! the original ones.

use colonization_rules::dialog_choices::{
    customize_track_mouse, set_difficulty_track_mouse, set_nations_track_mouse,
};
use colonization_rules::drawn_text::CUSTOMIZE_BOX_COUNT;
use colonization_rules::screen_area::Rect;
use original_check::assert_matches_original;

const FAR_PLACES: [i16; 5] = [i16::MIN, -1, 0, 1000, i16::MAX];

/// Each edge a routine compares with, the place before it and the place after it, and
/// places far from all of them.
fn places_around(edges: &[i16]) -> Vec<i16> {
    edges
        .iter()
        .flat_map(|edge| [edge - 1, *edge, edge + 1])
        .chain(FAR_PLACES)
        .collect()
}

fn assert_fixed_boxes_match(
    routine: &str,
    ported_routine: fn(i16, i16) -> i16,
    column_edges: &[i16],
    row_edges: &[i16],
) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for x in places_around(column_edges) {
        for y in places_around(row_edges) {
            oracle_input.extend([x, y].into_iter().flat_map(i16::to_le_bytes));
            ported_results.extend(ported_routine(x, y).to_le_bytes());
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// Every pairing of a place across with a place down, at, before and after each edge of
/// each column and row of boxes.
#[test]
fn set_difficulty_track_mouse_matches_the_original() {
    assert_fixed_boxes_match(
        "SetDifficulty_TrackMouse",
        set_difficulty_track_mouse,
        &[0x2d, 0xb6, 0xff, 0x188, 0x1d1, 0x25a],
        &[0x11, 0xe7, 0xf8, 0x1cf],
    );
}

/// Every pairing of a place across with a place down, at, before and after each edge of
/// each column and row of boxes.
#[test]
fn set_nations_track_mouse_matches_the_original() {
    assert_fixed_boxes_match(
        "SetNations_TrackMouse",
        set_nations_track_mouse,
        &[0xdf, 0x18f, 0x1a6, 0x256],
        &[0x1e, 0xe6, 0xfa, 0x1c2],
    );
}

const BOX_WIDTH: i16 = 40;
const BOX_HEIGHT: i16 = 30;

/// Twelve boxes in three rows of four that do not touch.
fn boxes_apart() -> [Rect; CUSTOMIZE_BOX_COUNT] {
    std::array::from_fn(|number| {
        let left = 10 + 50 * (number % 4) as i16;
        let top = 20 + 45 * (number / 4) as i16;
        Rect {
            left,
            top,
            right: left + BOX_WIDTH,
            bottom: top + BOX_HEIGHT,
        }
    })
}

/// Twelve boxes that all cover the same place, each a little further right and down.
fn boxes_overlapping() -> [Rect; CUSTOMIZE_BOX_COUNT] {
    std::array::from_fn(|number| {
        let shift = 3 * number as i16;
        Rect {
            left: -20 + shift,
            top: -10 + shift,
            right: 60 + shift,
            bottom: 70 + shift,
        }
    })
}

/// Boxes whose far edges come before their near ones, which hold no place, but for the
/// last, which is one place large.
fn boxes_inside_out() -> [Rect; CUSTOMIZE_BOX_COUNT] {
    let mut boxes = [Rect {
        left: 50,
        top: 50,
        right: 10,
        bottom: 10,
    }; CUSTOMIZE_BOX_COUNT];
    boxes[CUSTOMIZE_BOX_COUNT - 1] = Rect {
        left: 30,
        top: 30,
        right: 30,
        bottom: 30,
    };
    boxes
}

/// For boxes that lie apart, that overlap and that hold no place: the mouse at each
/// corner of each box, one place outside it each way, and far from them all.
#[test]
fn customize_track_mouse_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for boxes in [boxes_apart(), boxes_overlapping(), boxes_inside_out()] {
        let mut across: Vec<i16> = FAR_PLACES.to_vec();
        let mut down: Vec<i16> = FAR_PLACES.to_vec();
        for area in &boxes {
            across.extend(places_around(&[area.left, area.right]));
            down.extend(places_around(&[area.top, area.bottom]));
        }
        across.sort_unstable();
        across.dedup();
        down.sort_unstable();
        down.dedup();
        for &x in &across {
            for &y in &down {
                for area in &boxes {
                    let edges = [area.left, area.top, area.right, area.bottom];
                    oracle_input.extend(edges.into_iter().flat_map(i16::to_le_bytes));
                }
                oracle_input.extend([x, y].into_iter().flat_map(i16::to_le_bytes));
                ported_results.extend(customize_track_mouse(&boxes, x, y).to_le_bytes());
            }
        }
    }
    assert_matches_original("Customize_TrackMouse", &oracle_input, &ported_results);
}

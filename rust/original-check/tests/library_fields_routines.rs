//! The drawing library's one-line routines, and setting and resetting a port's clip, give
//! the same results as the original's.
//!
//! The routines that give a pointer are checked for giving the field it should point at:
//! the oracle answers 1 where the original's pointer is that field's.

use colonization_host::library_fields::{
    error_code_set, get_ctable_1068_d77f, get_win_1068_d72a, grport_get_win_1068_968c,
    grport_get_win_1068_d91d, max_int_1068_98e4, min_int_1068_9847, msget_ticks_1068_990a,
    port_bounds, port_height_1068_9886, port_stride_1068_986d, port_surface_1068_989f,
    rect_height_1068_96c8, rect_height_1068_99c8, rect_width_1068_96a9, rect_width_1068_99a9,
    report_error_1068_963d, sprite_get_hot_spot, sprite_set_hot_spot, swap_word_identity_1068_9518,
    text_color,
};
use colonization_host::ports::{grport_reset_clip, grport_set_clip, msset_clip};
use colonization_host::surfaces::DrawingSystem;
use colonization_rules::drawing::{Port, Sprite};
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::host::TickClock;
use colonization_rules::screen_area::Rect;
use colonization_rules::window_ref::{Screen, WindowRef};
use original_check::assert_drawing_matches_original;

/// Numbers from both ends of a word and around nought.
const WORDS: [i16; 11] = [
    i16::MIN,
    -32767,
    -1000,
    -2,
    -1,
    0,
    1,
    2,
    1000,
    32766,
    i16::MAX,
];
/// The field a port's pixels, surface and colours are put in, as a far pointer.
const FIELD: FarPointer = FarPointer(0x0005_0000);
const SURFACE: WindowRef = WindowRef(0x9000_0000);

fn push_words(bytes: &mut Vec<u8>, words: &[i16]) {
    for word in words {
        bytes.extend(word.to_le_bytes());
    }
}

fn push_rect(bytes: &mut Vec<u8>, area: &Rect) {
    push_words(bytes, &[area.left, area.top, area.right, area.bottom]);
}

fn rect(left: i16, top: i16, right: i16, bottom: i16) -> Rect {
    Rect {
        left,
        top,
        right,
        bottom,
    }
}

/// Areas of every kind of edge, empty and turned inside out among them.
fn areas() -> Vec<Rect> {
    let edges = [-200, -1, 0, 1, 5, 31, 640];
    let mut areas = Vec::new();
    for (left_place, left) in edges.into_iter().enumerate() {
        for top in edges {
            for (right_place, right) in edges.into_iter().enumerate() {
                let bottom = edges[(left_place + right_place) % edges.len()];
                areas.push(rect(left, top, right, bottom));
            }
        }
    }
    areas.push(rect(i16::MIN, i16::MIN, i16::MAX, i16::MAX));
    areas.push(rect(i16::MAX, i16::MAX, i16::MIN, i16::MIN));
    areas
}

fn check_rect_measure(routine: &str, measure: fn(&Rect) -> i16) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for area in areas() {
        push_rect(&mut oracle_input, &area);
        push_words(&mut ported_results, &[measure(&area)]);
    }
    assert_drawing_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn rect_width_1068_96a9_matches_the_original() {
    check_rect_measure("rect_width_1068_96a9", rect_width_1068_96a9);
}

#[test]
fn rect_height_1068_96c8_matches_the_original() {
    check_rect_measure("rect_height_1068_96c8", rect_height_1068_96c8);
}

fn check_sprite_measure(routine: &str, measure: fn(&Sprite) -> i16) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let all = areas();
    for (bounds, area) in all.iter().zip(all.iter().rev()) {
        push_rect(&mut oracle_input, bounds);
        push_rect(&mut oracle_input, area);
        let sprite = Sprite {
            bounds: *bounds,
            area: *area,
            ..Sprite::EMPTY
        };
        push_words(&mut ported_results, &[measure(&sprite)]);
    }
    assert_drawing_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn rect_width_1068_99a9_matches_the_original() {
    check_sprite_measure("rect_width_1068_99a9", rect_width_1068_99a9);
}

#[test]
fn rect_height_1068_99c8_matches_the_original() {
    check_sprite_measure("rect_height_1068_99c8", rect_height_1068_99c8);
}

fn check_port_field(routine: &str, read: fn(&Port, &mut Vec<u8>)) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (place, bounds) in areas().into_iter().enumerate() {
        let height = WORDS[place % WORDS.len()];
        let stride = WORDS[(place / WORDS.len()) % WORDS.len()];
        push_words(&mut oracle_input, &[height, stride]);
        push_rect(&mut oracle_input, &bounds);
        let port = Port {
            height,
            row_bytes: stride,
            bounds,
            pixels: FIELD,
            window: SURFACE,
            ..Port::default()
        };
        read(&port, &mut ported_results);
    }
    assert_drawing_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn port_stride_1068_986d_matches_the_original() {
    check_port_field("port_stride_1068_986d", |port, results| {
        push_words(results, &[port_stride_1068_986d(port)]);
    });
}

#[test]
fn port_height_1068_9886_matches_the_original() {
    check_port_field("port_height_1068_9886", |port, results| {
        push_words(results, &[port_height_1068_9886(port)]);
    });
}

#[test]
fn port_surface_1068_989f_matches_the_original() {
    check_port_field("port_surface_1068_989f", |port, results| {
        push_words(results, &[i16::from(port_surface_1068_989f(port) == FIELD)]);
    });
}

#[test]
fn port_bounds_matches_the_original() {
    check_port_field("port_bounds", |port, results| {
        let bounds = port_bounds(port);
        push_words(results, &[i16::from(std::ptr::eq(bounds, &port.bounds))]);
        push_rect(results, bounds);
    });
}

#[test]
fn grport_get_win_1068_968c_matches_the_original() {
    check_port_field("GRPort_GetWin_1068_968c", |port, results| {
        push_words(
            results,
            &[i16::from(grport_get_win_1068_968c(port) == SURFACE)],
        );
    });
}

#[test]
fn grport_get_win_1068_d91d_matches_the_original() {
    check_port_field("GRPort_GetWin_1068_d91d", |port, results| {
        push_words(
            results,
            &[i16::from(grport_get_win_1068_d91d(port) == SURFACE)],
        );
    });
}

fn check_screen_field(routine: &str, read: fn(&Screen) -> bool) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for style in WORDS {
        push_words(&mut oracle_input, &[style]);
        let screen = Screen {
            style,
            window: SURFACE,
            color_table: FIELD,
            ..Screen::default()
        };
        push_words(&mut ported_results, &[i16::from(read(&screen))]);
    }
    assert_drawing_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn get_win_1068_d72a_matches_the_original() {
    check_screen_field("get_win_1068_d72a", |screen| {
        get_win_1068_d72a(screen) == SURFACE
    });
}

#[test]
fn get_ctable_1068_d77f_matches_the_original() {
    check_screen_field("get_ctable_1068_d77f", |screen| {
        get_ctable_1068_d77f(screen) == FIELD
    });
}

#[test]
fn sprite_set_hot_spot_and_sprite_get_hot_spot_match_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for x in WORDS {
        for y in WORDS {
            push_words(&mut oracle_input, &[x, y, y, x]);
            let mut sprite = Sprite::EMPTY;
            sprite_set_hot_spot(&mut sprite, x, y);
            push_words(&mut ported_results, &[sprite.hot_spot.x, sprite.hot_spot.y]);
            sprite_set_hot_spot(&mut sprite, y, x);
            let read = sprite_get_hot_spot(&sprite);
            push_words(&mut ported_results, &[read.x, read.y]);
        }
    }
    assert_drawing_matches_original("Sprite_SetHotSpot", &oracle_input, &ported_results);
}

#[test]
fn text_color_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for kept in 0..=u8::MAX {
        for colour in [0, 1, kept, 0x7f, 0x80, 0xfe, 0xff] {
            push_words(&mut oracle_input, &[i16::from(kept), i16::from(colour)]);
            let mut system = DrawingSystem::default();
            system.line_colour = kept;
            let given_back = text_color(&mut system, colour);
            push_words(
                &mut ported_results,
                &[i16::from(given_back), i16::from(system.line_colour)],
            );
        }
    }
    assert_drawing_matches_original("TextColor", &oracle_input, &ported_results);
}

#[test]
fn error_code_set_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for code in WORDS {
        push_words(&mut oracle_input, &[code]);
        let mut system = DrawingSystem::default();
        system.error_code = -1;
        error_code_set(&mut system, code);
        push_words(&mut ported_results, &[system.error_code]);
    }
    assert_drawing_matches_original("error_code_set", &oracle_input, &ported_results);
}

fn check_pick(routine: &str, pick: fn(i16, i16) -> i16) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for first in WORDS {
        for second in WORDS {
            push_words(&mut oracle_input, &[first, second]);
            push_words(&mut ported_results, &[pick(first, second)]);
        }
    }
    assert_drawing_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn min_int_1068_9847_matches_the_original() {
    check_pick("min_int_1068_9847", min_int_1068_9847);
}

#[test]
fn max_int_1068_98e4_matches_the_original() {
    check_pick("max_int_1068_98e4", max_int_1068_98e4);
}

/// A clock that stands at one tick count.
struct StandingClock(i32);

impl TickClock for StandingClock {
    fn ticks(&mut self) -> i32 {
        self.0
    }
}

#[test]
fn msget_ticks_1068_990a_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for ticks in [i32::MIN, -1, 0, 1, 0xffff, 0x10000, 123_456_789, i32::MAX] {
        oracle_input.extend(ticks.to_le_bytes());
        let read = msget_ticks_1068_990a(&mut StandingClock(ticks));
        ported_results.extend(read.to_le_bytes());
    }
    assert_drawing_matches_original("MSGetTicks_1068_990a", &oracle_input, &ported_results);
}

#[test]
fn swap_word_identity_1068_9518_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for word in WORDS {
        push_words(&mut oracle_input, &[word]);
        push_words(&mut ported_results, &[swap_word_identity_1068_9518(word)]);
    }
    assert_drawing_matches_original(
        "swap_word_identity_1068_9518",
        &oracle_input,
        &ported_results,
    );
}

#[test]
fn report_error_1068_963d_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for log in [-128, -1, 0, 1, 127] {
        push_words(&mut oracle_input, &[log]);
        report_error_1068_963d();
        push_words(&mut ported_results, &[log]);
    }
    assert_drawing_matches_original("report_error_1068_963d", &oracle_input, &ported_results);
}

fn check_clip(routine: &str, change: fn(&mut Port, &Rect)) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let bounds_list = [rect(0, 0, 640, 480), rect(-5, 10, 30, 21), rect(3, 3, 3, 9)];
    let all = areas();
    for bounds in bounds_list {
        for (clip, area) in all.iter().zip(all.iter().rev()) {
            for edges in [bounds, *clip, *area] {
                push_rect(&mut oracle_input, &edges);
            }
            let mut port = Port {
                bounds,
                clip: *clip,
                window: SURFACE,
                ..Port::default()
            };
            change(&mut port, area);
            push_rect(&mut ported_results, &port.clip);
            push_rect(&mut ported_results, &port.bounds);
        }
    }
    assert_drawing_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn grport_set_clip_matches_the_original() {
    check_clip("GRPort_SetClip", grport_set_clip);
}

#[test]
fn grport_reset_clip_matches_the_original() {
    check_clip("GRPort_ResetClip", |port, _| grport_reset_clip(port));
}

#[test]
fn msset_clip_matches_the_original() {
    check_clip("MSSetClip", |port, area| msset_clip(port.window, area));
}

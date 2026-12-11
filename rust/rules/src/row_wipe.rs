//! The wipe that brings an area of one drawing port onto a window a few rows at a time, in
//! an order the game's random numbers shuffle.

use crate::drawing::{port_row_offsets, port_surface_1068_dd01, Port};
use crate::far_pointer::FarPointer;
use crate::host::{Drawing, WindowSystem};
use crate::random::RandomGenerator;
use crate::screen_area::{rect_height_1068_d7bb, rect_width_1068_d79c, Rect};
use crate::window_making::GameWindowParts;
use crate::window_system::{copy_rect_to_screen_1068_d86d, mswait_ticks_1068_d93a};

/// How many different values the random number generator gives.
const RANDOM_VALUES: i32 = 0x8000;
const NO_DELAY: i16 = 0;

/// What a wipe brings onto a window, and how.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wipe {
    /// The area of the drawing port the wipe brings over.
    pub area: Rect,
    /// Where on the window's port the area lands, across then down.
    pub x: i16,
    pub y: i16,
    /// The colour of the area that is not brought over, or below nought for none.
    pub transparent_color: i16,
    /// How many rows are brought over between one showing on the window and the next.
    pub rows_at_a_time: i16,
}

/// One pass of a wipe, as the system's blitter takes it: `rows_at_a_time` rows in the
/// shuffled order from `first_row` on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WipePass<'a> {
    pub from_pixels: FarPointer,
    pub onto_pixels: FarPointer,
    pub from_rows: FarPointer,
    pub onto_rows: FarPointer,
    /// The rows in their shuffled order, then a random row for each column, as the original
    /// keeps them in one block.
    pub order: &'a [i16],
    pub first_row: i16,
    pub width: i16,
    pub height: i16,
    pub rows_at_a_time: i16,
    pub source_left: i16,
    pub source_top: i16,
    pub x: i16,
    pub y: i16,
    pub transparent_color: i16,
}

/// The original's `rand_scaled`: a random whole number from nought up to `limit`, not
/// including it; nought for a limit of nought.
pub fn rand_scaled(random: &mut RandomGenerator, limit: i16) -> i16 {
    (i32::from(random.next_value()) * i32::from(limit) / RANDOM_VALUES) as i16
}

/// The original's `DoFizzle`: brings an area of a drawing port onto a game window as a wipe,
/// without waiting between its passes.
pub fn do_fizzle(
    random: &mut RandomGenerator,
    host: &mut (impl Drawing + WindowSystem),
    from: &Port,
    onto: &GameWindowParts,
    wipe: &Wipe,
) {
    wipe_rows(random, host, from, onto, wipe, NO_DELAY);
}

/// The original's `wipe_rows`: brings an area of a drawing port onto a game window's port a
/// few rows at a time in a shuffled order, showing on the window what has been brought
/// after each pass and waiting `delay` ticks there where it is not nought, then shows it
/// once more.
///
/// Panics for an area of a width or a height below nought or with more rows and columns
/// than a 16-bit count holds, and for a wipe that brings no rows over at a time, which the
/// original would never finish.
pub fn wipe_rows(
    random: &mut RandomGenerator,
    host: &mut (impl Drawing + WindowSystem),
    from: &Port,
    onto: &GameWindowParts,
    wipe: &Wipe,
    delay: i16,
) {
    let width = rect_width_1068_d79c(&wipe.area);
    let height = rect_height_1068_d7bb(&wipe.area);
    let landing = Rect {
        left: wipe.x,
        top: wipe.y,
        right: wipe.x.wrapping_add(width),
        bottom: wipe.y.wrapping_add(height),
    };
    let order = shuffled_order(random, width, height);
    let mut pass = WipePass {
        from_pixels: port_surface_1068_dd01(from),
        onto_pixels: port_surface_1068_dd01(&onto.port),
        from_rows: port_row_offsets(from),
        onto_rows: port_row_offsets(&onto.port),
        order: &order,
        first_row: 0,
        width,
        height,
        rows_at_a_time: wipe.rows_at_a_time,
        source_left: wipe.area.left,
        source_top: wipe.area.top,
        x: wipe.x,
        y: wipe.y,
        transparent_color: wipe.transparent_color,
    };
    assert!(
        height == 0 || wipe.rows_at_a_time > 0,
        "wipe_rows would never finish bringing {height} rows over {} at a time",
        wipe.rows_at_a_time
    );
    while pass.first_row < height {
        host.wipe_rows_pass(&pass);
        copy_rect_to_screen_1068_d86d(host, &onto.port, &onto.screen, Some(&landing));
        if delay != NO_DELAY {
            mswait_ticks_1068_d93a(host, delay);
        }
        pass.first_row = pass.first_row.wrapping_add(wipe.rows_at_a_time);
    }
    copy_rect_to_screen_1068_d86d(host, &onto.port, &onto.screen, Some(&landing));
}

/// The rows of an area shuffled by as many random swaps as there are rows, then a random row
/// for each column. The columns' numbers are drawn before the swaps.
fn shuffled_order(random: &mut RandomGenerator, width: i16, height: i16) -> Vec<i16> {
    assert!(
        width >= 0 && height >= 0 && width.checked_add(height).is_some(),
        "wipe_rows cannot keep an order for an area {width} wide and {height} high"
    );
    let row_for_each_column: Vec<i16> = (0..width).map(|_| rand_scaled(random, height)).collect();
    let mut rows: Vec<i16> = (0..height).collect();
    for _ in 0..height {
        let first = rand_scaled(random, height) as usize;
        let second = rand_scaled(random, height) as usize;
        rows.swap(first, second);
    }
    rows.extend(row_for_each_column);
    rows
}

//! How a row of the same picture, drawn several times, is laid out in a span of the screen.

use crate::arithmetic::{max_int_1038_86a6, min_int_1038_8680};
use crate::drawing::{sprite_height_1038_8752, sprite_width_1038_86f0, Sprite};
use crate::game::Game;

/// Set in a row's style for pictures drawn with a frame, which makes each two wider.
const FRAMED_STYLE: i16 = 2;
const FRAME_WIDTH: i16 = 2;
const CLOSEST_STEP: i16 = 1;
/// A 16-bit number halved this often is nought or minus one.
const MOST_HALVINGS: i16 = 16;

/// Where a row goes and how its pictures are drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconRowPlace {
    pub span: i16,
    /// A span the row is centred in; nought for a row that is not centred.
    pub wider_span: i16,
    pub style: i16,
}

/// How a row is laid out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconRow {
    /// How far each picture is from the one before it; nought for a row of nothing.
    pub step: i16,
    /// `None` for a row of nothing, where the original leaves what it would report unset.
    pub fit: Option<IconRowFit>,
}

/// How a row that holds something fits its span.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconRowFit {
    /// How often the distance of a picture from the first is halved to keep it in the span.
    pub halvings: i16,
    /// The room the row leaves in its span.
    pub room_left: i16,
}

fn icon(game: &Game, picture: i16) -> &Sprite {
    usize::try_from(picture)
        .ok()
        .and_then(|picture| game.icon_sprites.get(picture))
        .unwrap_or_else(|| panic!("ComputeIconRow reads picture {picture} of the row pictures"))
}

/// How wide a picture is in a row of the given style.
fn width_in_row(picture: &Sprite, style: i16) -> i16 {
    let width = sprite_width_1038_86f0(picture);
    if style & FRAMED_STYLE != 0 {
        width.wrapping_add(FRAME_WIDTH)
    } else {
        width
    }
}

/// How often a row's width is halved before it is no wider than the room for it.
fn halvings_to_fit(row_width: i16, room: i16) -> i16 {
    // BUG(1995) B65: the original halves for ever where no halving fits.
    let never_fits = if row_width < 0 {
        row_width > room
    } else {
        room < 0
    };
    assert!(
        !never_fits,
        "ComputeIconRow never ends: no halving of a row {row_width} wide fits {room}"
    );
    (0..MOST_HALVINGS)
        .find(|halvings| row_width >> halvings <= room)
        .expect("a width that can fit does so within sixteen halvings")
}

/// The original's `ComputeIconRow`: lays `shown` copies of a picture out in a span. The
/// pictures are as far apart as the span allows, at most one more than their width and at
/// least one; a row still too wide is halved until it fits. Where there is a wider span,
/// `x` moves right by half the room left in it, or in the span when the row is no
/// narrower than the wider span. A row of nothing, by either count, changes nothing.
///
/// The original is also given a height on the screen, which it never reads, and it
/// reports the halvings and the room left through pointers.
pub fn compute_icon_row(
    game: &Game,
    picture: i16,
    shown: i16,
    counted: i16,
    x: &mut i16,
    place: IconRowPlace,
) -> IconRow {
    let IconRowPlace {
        span,
        wider_span,
        style,
    } = place;
    if shown == 0 || counted == 0 {
        return IconRow { step: 0, fit: None };
    }
    let picture_width = width_in_row(icon(game, picture), style);
    let room = span.wrapping_sub(picture_width);
    let gaps = shown.wrapping_sub(1);
    let step = if shown > 1 {
        let widest_step = min_int_1038_8680(room / gaps, picture_width.wrapping_add(1));
        max_int_1038_86a6(widest_step, CLOSEST_STEP)
    } else {
        CLOSEST_STEP
    };
    let last_picture_offset = gaps.wrapping_mul(step);
    let halvings = halvings_to_fit(last_picture_offset, room);
    let row_width = (last_picture_offset >> halvings).wrapping_add(picture_width);
    let room_left = if wider_span.wrapping_sub(1) > row_width {
        wider_span.wrapping_sub(row_width)
    } else {
        span.wrapping_sub(row_width)
    };
    if wider_span != 0 {
        *x = x.wrapping_add(room_left >> 1);
    }
    IconRow {
        step,
        fit: Some(IconRowFit {
            halvings,
            room_left,
        }),
    }
}

/// What `in_icon_row` gives for a point on none of a row's pictures.
pub const ON_NO_PICTURE: i16 = -1;

/// The original's `InIconRow`: which of a row's `counted` pictures a point is on, the last
/// drawn first, or minus one. The row is laid out as `compute_icon_row` lays out `shown`
/// pictures from `start`; a picture takes the point inside its width, its edges not
/// counted, and from below its top to above its height.
pub fn in_icon_row(
    game: &Game,
    picture: i16,
    shown: i16,
    counted: i16,
    start: (i16, i16),
    place: IconRowPlace,
    point: (i16, i16),
) -> i16 {
    let (mut x, y) = start;
    let step = compute_icon_row(game, picture, shown, counted, &mut x, place).step;
    if step == 0 {
        return ON_NO_PICTURE;
    }
    let width = width_in_row(icon(game, picture), place.style);
    let height = sprite_height_1038_8752(icon(game, picture));
    let last_picture_offset = counted.wrapping_sub(1).wrapping_mul(step);
    x = x.wrapping_add(last_picture_offset).wrapping_sub(width >> 1);
    for index in (0..counted).rev() {
        let is_across = point.0 > x && x.wrapping_add(width).wrapping_sub(1) > point.0;
        let is_down = point.1 > y && y.wrapping_add(height) > point.1;
        if is_across && is_down {
            return index;
        }
        x = x.wrapping_sub(step);
    }
    ON_NO_PICTURE
}

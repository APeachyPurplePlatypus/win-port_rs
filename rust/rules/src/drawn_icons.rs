//! The pictures of people, goods and buildings the windows draw: one with its shadow, a row
//! of the same one, a row of several kinds, and a grid filled one at a time.

use crate::arithmetic::{max_int_1038_86a6, min_int_1038_8680};
use crate::drawing::{sprite_width_1038_86f0, Port, Sprite};
use crate::drawn_text::put_label;
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::icon_row::{compute_icon_row, IconRowPlace};
use crate::production_row::MOST_ROW_ENTRIES;
use crate::screen_area::Rect;

pub(crate) fn icon<'a>(game: &'a Game, picture: i16, routine: &str) -> &'a Sprite {
    usize::try_from(picture)
        .ok()
        .and_then(|picture| game.icon_sprites.get(picture))
        .unwrap_or_else(|| panic!("{routine} draws picture {picture} of the row pictures"))
}

/// The parts of a picture drawn with its shadow that a caller asks for.
pub(crate) const WITH_SHADOW: i16 = 1;
pub(crate) const WITH_PICTURE: i16 = 2;
pub(crate) const WITH_DARK_SHADOW: i16 = 4;
pub(crate) const DARK_SHADOW_COLOR: u8 = 0x5f;
/// How far to the side of a picture its shadow is drawn.
pub(crate) const SHADOW_OFFSET: i16 = 2;

/// The original's `draw_sprite_with_shadow`: draws a picture, its shape first two pixels
/// to the left as its shadow, each only where `parts` asks for it. The shadow is in the
/// colour boxes are filled with, or a dark one where that is asked for.
pub fn draw_sprite_with_shadow(
    game: &Game,
    drawing: &mut impl Drawing,
    port: &Port,
    sprite: &Sprite,
    x: i16,
    y: i16,
    parts: i16,
) {
    if parts & WITH_SHADOW != 0 {
        let shadow_color = if parts & WITH_DARK_SHADOW != 0 {
            DARK_SHADOW_COLOR
        } else {
            game.draw_color
        };
        drawing.draw_sprite_shape(sprite, port, x.wrapping_sub(SHADOW_OFFSET), y, shadow_color);
    }
    if parts & WITH_PICTURE != 0 {
        drawing.draw_sprite(sprite, port, x, y);
    }
}

/// The original's `PieceIconDraw`: draws one of the row pictures with its shadow, each
/// only where `parts` asks for it.
pub fn piece_icon_draw(
    game: &Game,
    drawing: &mut impl Drawing,
    port: &Port,
    picture: i16,
    x: i16,
    y: i16,
    parts: i16,
) {
    let sprite = icon(game, picture, "PieceIconDraw");
    draw_sprite_with_shadow(game, drawing, port, sprite, x, y, parts);
}

/// Where the next picture of a grid filled one at a time goes, from the corner of the
/// window the grid is in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IconGrid {
    pub x: i16,
    pub y: i16,
}

const GRID_STEP: i16 = 16;
const GRID_WIDTH: i16 = 0x248;
const GRID_HEIGHT: i16 = 0x120;
const GRID_ROW_START: i16 = 0x20;
/// The bit of a place past the grid's width that, halved, insets every other row.
const ROW_INSET_BIT: i16 = 4;

/// The original's `PopGuy`: moves the grid on by one place, to the start of the next row
/// where the row is full, and draws a row picture there unless the grid is full. Every
/// other row starts four pixels further in.
pub fn pop_guy(
    game: &mut Game,
    drawing: &mut impl Drawing,
    port: &Port,
    report_area: &Rect,
    picture: i16,
) {
    let grid = &mut game.icon_grid;
    grid.x = grid.x.wrapping_add(GRID_STEP);
    if grid.x >= GRID_WIDTH {
        grid.y = grid.y.wrapping_add(GRID_STEP);
        grid.x = ((grid.x >> 1) & ROW_INSET_BIT).wrapping_add(GRID_ROW_START);
    }
    if grid.y >= GRID_HEIGHT {
        return;
    }
    let place = *grid;
    drawing.draw_sprite(
        icon(game, picture, "PopGuy"),
        port,
        report_area.left.wrapping_add(place.x),
        report_area.top.wrapping_add(place.y),
    );
}

/// Set in a row's style for a row whose spare room is spread between its pictures.
const SPREAD_STYLE: i16 = 1;
/// Set in a row's style for pictures drawn with a frame.
const FRAMED_STYLE: i16 = 2;
const MARK_PICTURE: i16 = 0x38;
const LABEL_INSET: i16 = 2;
const PLAIN_LABEL_COLOR: i16 = 0xff;
const MARKED_LABEL_COLOR: i16 = 0xc;
const ON_A_BOX: i16 = 1;
/// A 16-bit count comes back to a value it had within this many steps.
const MOST_DISTINCT_COUNTS: u32 = 0x1_0000;

/// How many pixels of a row's spare room go after a picture: one for each time the
/// running count, once the room is added to it, reaches the pictures asked for.
fn spare_pixels_after_picture(running_count: &mut i16, room_left: i16, pictures_asked: i16) -> i16 {
    let mut pixels: i16 = 0;
    *running_count = running_count.wrapping_add(room_left);
    for _ in 0..MOST_DISTINCT_COUNTS {
        if *running_count < pictures_asked {
            return pixels;
        }
        *running_count = running_count.wrapping_sub(pictures_asked);
        pixels = pixels.wrapping_add(1);
    }
    // BUG(1995) B67: the original hands pixels out for ever where the count never gets
    // below the pictures asked for.
    panic!("DrawIconRow never ends: a count of {running_count} never gets below {pictures_asked}");
}

/// The original's `DrawIconRow`: draws `counted` copies of a row picture, laid out as
/// `compute_icon_row` lays out `shown` of them, the last `marked` of them under the mark.
/// The counts of the unmarked and of the marked are written over the row when the game
/// draws them, or when the pictures are a pixel apart.
#[allow(clippy::too_many_arguments)]
pub fn draw_icon_row(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    picture: i16,
    shown: i16,
    counted: i16,
    start: (i16, i16),
    place: IconRowPlace,
    marked: i16,
) {
    const ROUTINE: &str = "DrawIconRow";

    let (mut x, y) = start;
    let row = compute_icon_row(game, picture, shown, counted, &mut x, place);
    let Some(fit) = row.fit else {
        return;
    };
    let unmarked = counted.wrapping_sub(marked);
    let first_marked = unmarked >> fit.halvings;
    let shown_halved = shown >> fit.halvings;
    let drawn = counted >> fit.halvings;
    let is_a_pair_split_by_halving = fit.halvings != 0 && marked & unmarked & 1 != 0;
    let unmarked_label = if is_a_pair_split_by_halving {
        unmarked.wrapping_add(1)
    } else {
        unmarked
    };
    let row_start = x;
    let mut marked_start = 0;
    let mut running_count = 0;
    let sprite = icon(game, picture, ROUTINE);
    let picture_y = y.wrapping_add(1);
    for index in 0..drawn {
        if place.style & FRAMED_STYLE != 0 {
            host.draw_sprite_shape(sprite, port, x, y, 0);
        }
        host.draw_sprite(sprite, port, x, picture_y);
        if index == first_marked {
            marked_start = x;
        }
        if index >= first_marked {
            host.draw_sprite(icon(game, MARK_PICTURE, ROUTINE), port, x, picture_y);
        }
        x = x.wrapping_add(row.step);
        if place.style & SPREAD_STYLE != 0 {
            let spare = spare_pixels_after_picture(&mut running_count, fit.room_left, shown_halved);
            x = x.wrapping_add(spare);
        }
    }
    let are_pictures_a_pixel_apart = row.step == 1 && counted > 1;
    if game.draw_labels == 0 && !are_pictures_a_pixel_apart {
        return;
    }
    let font = &game.fonts.heading;
    put_label(
        host,
        port,
        font,
        unmarked_label,
        row_start.wrapping_add(LABEL_INSET),
        y,
        PLAIN_LABEL_COLOR,
        ON_A_BOX,
    );
    put_label(
        host,
        port,
        font,
        marked,
        marked_start.wrapping_add(LABEL_INSET),
        y,
        MARKED_LABEL_COLOR,
        ON_A_BOX,
    );
}

/// The bits of an entry's kind that say which row picture it is.
const PICTURE_BITS: u16 = 0xfff;
/// Set in an entry's kind for a shortfall: every picture is under the mark.
const SHORTFALL_KIND: u16 = 0x8000;
/// Set in an entry's kind where the unmarked pictures are drawn as another picture.
const REPLACED_KIND: u16 = 0x4000;
const REPLACEMENT_PICTURE: i16 = 0x3a;
const COUNT_ALWAYS_LABELLED: i16 = 12;
const NOT_SPLIT: i16 = -1;

/// One entry of the row of several kinds, as it is drawn.
struct Stack {
    kind: u16,
    count: i16,
    marked: i16,
}

impl Stack {
    fn picture(&self) -> i16 {
        (self.kind & PICTURE_BITS) as i16
    }

    fn is_shortfall(&self) -> bool {
        self.kind & SHORTFALL_KIND != 0
    }

    fn is_replaced(&self) -> bool {
        self.kind & REPLACED_KIND != 0
    }
}

fn stacks(game: &Game) -> Vec<Stack> {
    let row = &game.production_row;
    let entry_count = usize::try_from(row.entry_count)
        .ok()
        .filter(|count| *count <= MOST_ROW_ENTRIES)
        .unwrap_or_else(|| {
            panic!(
                "DrawMultiIconRow reads {} entries of a row that holds {MOST_ROW_ENTRIES}",
                row.entry_count
            )
        });
    (0..entry_count)
        .map(|entry| Stack {
            kind: row.kinds[entry],
            count: row.counts[entry],
            marked: row.marked_counts[entry],
        })
        .collect()
}

/// How a row of several kinds fits the room it is given.
struct MultiRowFit {
    /// The room for the pictures of each stack after its first.
    room_for_extras: i16,
    gap: i16,
    /// How much narrower than its picture each stack's place is.
    narrowing: i16,
}

/// Fits the stacks' first pictures and the gaps between them into `available`, leaving a
/// pixel for each stack of more than one: the gaps shrink first, then the places of the
/// pictures; when neither can, the room is taken to be enough.
fn fit_multi_row(
    widths: i16,
    stack_count: i16,
    stacks_of_several: i16,
    available: i16,
    gap: i16,
) -> MultiRowFit {
    let mut gap = gap;
    let mut narrowing: i16 = 0;
    loop {
        let pictures =
            max_int_1038_86a6(0, widths.wrapping_sub(narrowing.wrapping_mul(stack_count)));
        let gaps = stack_count.wrapping_sub(1).wrapping_mul(gap);
        let mut room_for_extras = available.wrapping_sub(pictures).wrapping_sub(gaps);
        if room_for_extras < stacks_of_several {
            if gap > 0 {
                gap -= 1;
            } else if pictures > 0 {
                narrowing = narrowing.wrapping_add(1);
            } else {
                room_for_extras = stacks_of_several;
            }
        }
        if room_for_extras >= stacks_of_several {
            return MultiRowFit {
                room_for_extras,
                gap,
                narrowing,
            };
        }
    }
}

/// The original's `DrawMultiIconRow`: draws the row of several kinds the colony window has
/// put together, each kind a stack of its picture, fitted into `available` pixels. The
/// last of a stack are under the mark, all of them for a shortfall; where the unmarked
/// are replaced by another picture nothing is marked. The counts of the two parts are
/// written over a stack when the game draws them or the stack holds twelve or more.
pub fn draw_multi_icon_row(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    x: i16,
    y: i16,
    available: i16,
    gap: i16,
) {
    const ROUTINE: &str = "DrawMultiIconRow";

    let stacks = stacks(game);
    let stack_count = stacks.len() as i16;
    let mut stacks_of_several: i16 = 0;
    let mut extras: i16 = 0;
    let mut widths: i16 = 0;
    for stack in &stacks {
        if stack.count > 1 {
            stacks_of_several += 1;
            extras = extras.wrapping_add(stack.count.wrapping_sub(1));
        }
    }
    for stack in &stacks {
        let width = sprite_width_1038_86f0(icon(game, stack.picture(), ROUTINE));
        widths = widths.wrapping_add(width);
    }
    let fit = fit_multi_row(widths, stack_count, stacks_of_several, available, gap);
    let mut widest_step = 0;
    let mut halvings = 0;
    if extras != 0 {
        widest_step = fit.room_for_extras / extras;
        if widest_step == 0 {
            halvings = 1;
            while extras >> halvings > fit.room_for_extras {
                halvings += 1;
            }
        }
    }
    let mark = icon(game, MARK_PICTURE, ROUTINE);
    let replacement = icon(game, REPLACEMENT_PICTURE, ROUTINE);
    let mut x = x;
    for stack in &stacks {
        let sprite = icon(game, stack.picture(), ROUTINE);
        let width = sprite_width_1038_86f0(sprite);
        let step = if widest_step != 0 {
            min_int_1038_8680(width.wrapping_add(1), widest_step)
        } else {
            1
        };
        let mut unmarked = stack.count.wrapping_sub(stack.marked);
        let first_marked = unmarked >> halvings;
        let drawn = stack.count >> halvings;
        let stack_start = x;
        let mut marked_start = NOT_SPLIT;
        let mut index: i16 = 0;
        while drawn > index {
            if index == first_marked {
                marked_start = x;
            }
            let shadow_x = x.wrapping_sub(1);
            if stack.is_replaced() && index < first_marked {
                host.draw_sprite_shape(replacement, port, shadow_x, y, 0);
                host.draw_sprite(replacement, port, x, y);
            } else {
                host.draw_sprite_shape(sprite, port, shadow_x, y, 0);
                host.draw_sprite(sprite, port, x, y);
                if stack.is_shortfall() || (index >= first_marked && !stack.is_replaced()) {
                    host.draw_sprite_shape(mark, port, shadow_x, y, 0);
                    host.draw_sprite(mark, port, x, y);
                }
            }
            if drawn.wrapping_sub(1) > index {
                x = x.wrapping_add(step);
            }
            index += 1;
        }
        if game.draw_labels != 0 || stack.count >= COUNT_ALWAYS_LABELLED {
            let mut marked = stack.marked;
            if stack.is_replaced() {
                unmarked = unmarked.wrapping_add(marked);
                marked = 0;
            }
            let unmarked_color = if stack.is_shortfall() {
                MARKED_LABEL_COLOR
            } else {
                PLAIN_LABEL_COLOR
            };
            let marked_color = if stack.is_replaced() {
                PLAIN_LABEL_COLOR
            } else {
                MARKED_LABEL_COLOR
            };
            let font = &game.fonts.heading;
            put_label(
                host,
                port,
                font,
                unmarked,
                stack_start.wrapping_add(LABEL_INSET),
                y,
                unmarked_color,
                ON_A_BOX,
            );
            put_label(
                host,
                port,
                font,
                marked,
                marked_start.wrapping_add(LABEL_INSET),
                y,
                marked_color,
                ON_A_BOX,
            );
        }
        x = x
            .wrapping_add(width)
            .wrapping_sub(fit.narrowing)
            .wrapping_add(fit.gap);
    }
}

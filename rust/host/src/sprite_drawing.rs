//! Drawing pictures on the drawing library's ports, at the scale set for all pictures and
//! clipped to the port.

use colonization_rules::drawing::{Port, Sprite};
use colonization_rules::screen_area::Rect;

use crate::blitters::{asm_draw_mono_sprite, asm_draw_sprite, CopyBitmaps, SpriteBlit};
use crate::library_fields::{rect_height_1068_96c8, rect_width_1068_96a9};
use crate::ports::bitmap_shape;
use crate::sprite_scale::{scale_mult, SpriteScale, SCALE_MAP_ENTRIES};
use crate::surfaces::{intersect_rect, DrawingSystem};

/// The colour argument that asks for the picture's own key.
const THE_PICTURES_OWN_KEY: i16 = -1;
/// The key `sprite_draw_colour_fe` draws with: colour -2 as a byte.
const COLOUR_FE: i16 = -2;

/// How a picture's pixels are put on the port: as they are, or all in one colour.
#[derive(Clone, Copy)]
enum Ink {
    Own,
    One(u8),
}

/// The original's `sprite_width_1068_9abd`: how wide the drawn area of a picture is.
pub fn sprite_width_1068_9abd(sprite: &Sprite) -> i16 {
    sprite.area.right.wrapping_sub(sprite.area.left)
}

/// The original's `sprite_height_1068_9ae0`: how tall the drawn area of a picture is.
pub fn sprite_height_1068_9ae0(sprite: &Sprite) -> i16 {
    sprite.area.bottom.wrapping_sub(sprite.area.top)
}

/// The original's `sprite_draw`: draws a picture with its own key, its hot spot at `x` and
/// `y`, and gives the area of the port drawn on.
pub fn sprite_draw(
    system: &mut DrawingSystem,
    scale: &SpriteScale,
    sprite: &Sprite,
    port: &Port,
    x: i16,
    y: i16,
) -> Rect {
    sprite_draw_sprite(system, scale, sprite, port, THE_PICTURES_OWN_KEY, x, y)
}

/// The original's `sprite_draw_in_colour`: draws a picture leaving out the pixels of the
/// colour `key` in place of its own key.
pub fn sprite_draw_in_colour(
    system: &mut DrawingSystem,
    scale: &SpriteScale,
    sprite: &Sprite,
    port: &Port,
    key: u8,
    x: i16,
    y: i16,
) -> Rect {
    sprite_draw_sprite(system, scale, sprite, port, i16::from(key), x, y)
}

/// The original's `sprite_draw_colour_fe`: draws a picture leaving out the pixels of colour
/// 0xfe in place of its own key.
pub fn sprite_draw_colour_fe(
    system: &mut DrawingSystem,
    scale: &SpriteScale,
    sprite: &Sprite,
    port: &Port,
    x: i16,
    y: i16,
) -> Rect {
    sprite_draw_sprite(system, scale, sprite, port, COLOUR_FE, x, y)
}

/// The original's `Sprite_DrawMono`: draws the shape of a picture, all in the colour `ink`,
/// leaving out the pixels of its own key.
#[allow(clippy::too_many_arguments)]
pub fn sprite_draw_mono(
    system: &mut DrawingSystem,
    scale: &SpriteScale,
    sprite: &Sprite,
    port: &Port,
    x: i16,
    y: i16,
    ink: u8,
) -> Rect {
    sprite_draw_mono_sprite(system, scale, sprite, port, THE_PICTURES_OWN_KEY, x, y, ink)
}

/// The original's `sprite_draw9_in_colour`: draws the shape of a picture, all in the colour
/// `ink`, leaving out the pixels of the colour `key`.
#[allow(clippy::too_many_arguments)]
pub fn sprite_draw9_in_colour(
    system: &mut DrawingSystem,
    scale: &SpriteScale,
    sprite: &Sprite,
    port: &Port,
    key: u8,
    x: i16,
    y: i16,
    ink: u8,
) -> Rect {
    sprite_draw_mono_sprite(system, scale, sprite, port, i16::from(key), x, y, ink)
}

/// The original's `Sprite_DrawSprite`: draws a picture at the scale set for all pictures,
/// its hot spot at `x` and `y`, clipped to the port, leaving out the pixels of the colour
/// `key`, or of its own key where `key` is -1. Gives the area of the port drawn on, or an
/// area of noughts where nothing of it lands on the port or it is too large to scale.
pub fn sprite_draw_sprite(
    system: &mut DrawingSystem,
    scale: &SpriteScale,
    sprite: &Sprite,
    port: &Port,
    key: i16,
    x: i16,
    y: i16,
) -> Rect {
    draw_scaled(
        system,
        scale,
        sprite,
        port,
        key,
        x,
        y,
        Ink::Own,
        "Sprite_DrawSprite",
    )
}

/// The original's `Sprite_DrawMonoSprite`: as `Sprite_DrawSprite`, every pixel drawn in the
/// colour `ink`.
#[allow(clippy::too_many_arguments)]
pub fn sprite_draw_mono_sprite(
    system: &mut DrawingSystem,
    scale: &SpriteScale,
    sprite: &Sprite,
    port: &Port,
    key: i16,
    x: i16,
    y: i16,
    ink: u8,
) -> Rect {
    let routine = "Sprite_DrawMonoSprite";
    draw_scaled(
        system,
        scale,
        sprite,
        port,
        key,
        x,
        y,
        Ink::One(ink),
        routine,
    )
}

#[allow(clippy::too_many_arguments)]
fn draw_scaled(
    system: &mut DrawingSystem,
    scale: &SpriteScale,
    sprite: &Sprite,
    port: &Port,
    key: i16,
    x: i16,
    y: i16,
    ink: Ink,
    routine: &str,
) -> Rect {
    let key = if key == THE_PICTURES_OWN_KEY {
        sprite.key
    } else {
        key as u8
    };
    let inset_left = sprite.area.left.wrapping_sub(sprite.bounds.left);
    let inset_top = sprite.area.top.wrapping_sub(sprite.bounds.top);
    if is_too_large_to_scale(scale, &sprite.bounds) {
        return Rect::default();
    }
    let scaled_inset_left = scale_mult(scale, inset_left, 0, 1);
    let scaled_inset_top = scale_mult(scale, inset_top, 0, 1);
    let mut left = scale_mult(scale, sprite.hot_spot.x, 0, 0)
        .wrapping_add(x)
        .wrapping_add(scaled_inset_left);
    let mut top = scale_mult(scale, sprite.hot_spot.y, 0, 0)
        .wrapping_add(y)
        .wrapping_add(scaled_inset_top);
    let width = scale_mult(scale, sprite_width_1068_9abd(sprite), scaled_inset_left, 0);
    let height = scale_mult(scale, sprite_height_1068_9ae0(sprite), scaled_inset_top, 0);
    let unclipped = Rect {
        left,
        top,
        right: left.wrapping_add(width),
        bottom: top.wrapping_add(height),
    };
    let drawn = intersect_rect(&unclipped, &port.clip);
    if drawn.is_empty() {
        return drawn;
    }
    let clipped_left = (drawn.left > left).then(|| drawn.left.wrapping_sub(left));
    let clipped_top = (drawn.top > top).then(|| drawn.top.wrapping_sub(top));
    left = left.max(drawn.left);
    top = top.max(drawn.top);
    let shape = bitmap_shape(system, port);
    let CopyBitmaps::Apart {
        from: sprite_rows,
        onto: port_pixels,
    } = system
        .memory
        .copy_bitmaps(sprite.pixels, port.pixels, routine)
    else {
        panic!("`{routine}` draws a picture onto its own pixels");
    };
    let blit = SpriteBlit {
        sprite_rows,
        scale_map: scale.map(routine),
        key,
        x: left,
        y: top,
        bitmap: shape,
        columns: rect_width_1068_96a9(&drawn),
        rows: rect_height_1068_96c8(&drawn),
        clipped_left: clipped_left.unwrap_or(0),
        clipped_top: clipped_top.unwrap_or(0),
        first_row: inset_top,
        scaled_inset_left,
        scaled_inset_top,
    };
    match ink {
        Ink::Own => asm_draw_sprite(&blit, port_pixels),
        Ink::One(colour) => asm_draw_mono_sprite(&blit, port_pixels, colour),
    }
    drawn
}

/// Whether a picture's bounds, scaled, are wider or taller than a scale map reaches. The
/// original works the scaled size out in 32 bits and keeps the lower 16.
fn is_too_large_to_scale(scale: &SpriteScale, bounds: &Rect) -> bool {
    let scaled = |size: i16| {
        let scaled = i32::from(size) * i32::from(scale.numerator) / i32::from(scale.denominator);
        scaled as i16
    };
    let width = rect_width_1068_96a9(bounds);
    let height = rect_height_1068_96c8(bounds);
    let largest = SCALE_MAP_ENTRIES as i16;
    scaled(width) > largest || scaled(height) > largest
}

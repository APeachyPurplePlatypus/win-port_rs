//! Setting the scale pictures are drawn at, scaling sizes by it, and drawing pictures on
//! ports give the same results as the original's.
//!
//! The clock reads one count through each step, only ever moves forward and never reads
//! below nought, as Windows' tick count does; where it would not, the original can find no
//! kept scale old enough to replace and writes before the first. Amounts of -32768 are left out of the scaling: the oracle negates
//! them in 32 bits, the original in 16. Every picture is drawn inside its port and reads
//! inside its own rows and the scale map, as the game's pictures do; a picture whose bounds
//! scale past 32767 is left out, where the oracle's 32-bit size and the original's 16-bit one
//! part.

use colonization_host::sprite_drawing::{
    sprite_draw, sprite_draw9_in_colour, sprite_draw_colour_fe, sprite_draw_in_colour,
    sprite_draw_mono, sprite_draw_mono_sprite, sprite_draw_sprite,
};
use colonization_host::sprite_scale::{
    get_global_sprite_scale, scale_cache_reset, scale_mult, set_global_sprite_scale, SpriteScale,
};
use colonization_host::surfaces::{DrawingSystem, GrafRec};
use colonization_rules::drawing::{Port, Sprite};
use colonization_rules::host::TickClock;
use colonization_rules::screen_area::{Point, Rect};
use original_check::{assert_drawing_matches_original, pattern_byte};

const SCALE_STEPS: usize = 20;
const SPRITE_BYTES: usize = 512;
const BITMAP_BYTES: usize = 768;
/// The numerator of a step that resets the kept scales in place of setting one.
const RESET_STEP: i16 = -100;

/// A clock that stands at one tick count until it is moved.
struct StandingClock(i32);

impl TickClock for StandingClock {
    fn ticks(&mut self) -> i32 {
        self.0
    }
}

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

/// Everything the oracle reports of the kept scales after a step.
fn push_kept_scales(results: &mut Vec<u8>, scale: &SpriteScale) {
    let (numerator, denominator) = get_global_sprite_scale(scale);
    let current = scale.current.map_or(-1, |slot| slot as i16);
    push_words(results, &[numerator, denominator, current]);
    for slot in &scale.slots {
        push_words(results, &[slot.numerator, slot.denominator]);
        results.extend(slot.stamp.to_le_bytes());
    }
    push_words(results, scale.map("test"));
}

fn tick_lists() -> Vec<[i32; SCALE_STEPS]> {
    vec![
        [0; SCALE_STEPS],
        std::array::from_fn(|step| step as i32 + 1),
        std::array::from_fn(|step| (step / 3) as i32 * 7),
        std::array::from_fn(|step| 100_000 + (step as i32) * 40_000),
        std::array::from_fn(|step| if step < 10 { 5 } else { step as i32 }),
    ]
}

fn step_lists() -> Vec<[[i16; 2]; SCALE_STEPS]> {
    let distinct: [[i16; 2]; SCALE_STEPS] =
        std::array::from_fn(|step| [step as i16 % 5 + 1, step as i16 / 5 + 1]);
    let repeated: [[i16; 2]; SCALE_STEPS] = std::array::from_fn(|step| {
        let scales = [[1, 1], [2, 1], [1, 2], [2, 1], [3, 2], [1, 1], [2, 3]];
        scales[step % scales.len()]
    });
    let with_resets: [[i16; 2]; SCALE_STEPS] = std::array::from_fn(|step| match step % 6 {
        0 => [RESET_STEP, 0],
        1 => [0, 0],
        2 => [-3, 4],
        3 => [5, -2],
        4 => [1, 7],
        _ => [7, 1],
    });
    let many: [[i16; 2]; SCALE_STEPS] =
        std::array::from_fn(|step| [step as i16 + 1, (step as i16 * 3) % 7 + 1]);
    vec![distinct, repeated, with_resets, many]
}

#[test]
fn set_global_sprite_scale_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for ticks in tick_lists() {
        for steps in step_lists() {
            for tick in ticks {
                oracle_input.extend(tick.to_le_bytes());
            }
            for [numerator, denominator] in steps {
                push_words(&mut oracle_input, &[numerator, denominator]);
            }
            let mut scale = SpriteScale::default();
            let mut clock = StandingClock(0);
            for ([numerator, denominator], tick) in steps.into_iter().zip(ticks) {
                clock.0 = tick;
                if numerator == RESET_STEP {
                    scale_cache_reset(&mut scale, &mut clock);
                } else {
                    set_global_sprite_scale(&mut scale, &mut clock, numerator, denominator);
                }
                push_kept_scales(&mut ported_results, &scale);
            }
        }
    }
    assert_drawing_matches_original("SetGlobalSpriteScale", &oracle_input, &ported_results);
}

/// A scale set from nothing, with a clock that stands still.
fn scale_of(numerator: i16, denominator: i16) -> SpriteScale {
    let mut scale = SpriteScale::default();
    set_global_sprite_scale(&mut scale, &mut StandingClock(0), numerator, denominator);
    scale
}

const SCALES: [(i16, i16); 9] = [
    (1, 1),
    (2, 1),
    (1, 2),
    (3, 2),
    (2, 3),
    (4, 1),
    (1, 4),
    (5, 3),
    (0, -2),
];

#[test]
fn scale_mult_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (numerator, denominator) in SCALES {
        let scale = scale_of(numerator, denominator);
        for amount in -40..=40 {
            for start in [0, 1, 2, 3, 5, 7, 20] {
                for exact in [0, 1, 2] {
                    push_words(
                        &mut oracle_input,
                        &[numerator, denominator, amount, start, exact],
                    );
                    let (kept_numerator, kept_denominator) = get_global_sprite_scale(&scale);
                    push_words(
                        &mut ported_results,
                        &[
                            kept_numerator,
                            kept_denominator,
                            scale_mult(&scale, amount, start, exact),
                        ],
                    );
                }
            }
        }
    }
    assert_drawing_matches_original("ScaleMult", &oracle_input, &ported_results);
}

/// A picture to draw, the port to draw it on, and what to draw it with.
#[derive(Clone, Copy)]
struct SpriteCase {
    numerator: i16,
    denominator: i16,
    bounds: Rect,
    area: Rect,
    hot_spot: Point,
    key: i16,
    port_height: i16,
    port_stride: i16,
    top_down: i16,
    clip: Rect,
    colour: i16,
    x: i16,
    y: i16,
    ink: i16,
}

impl SpriteCase {
    fn oracle_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        push_words(&mut bytes, &[self.numerator, self.denominator]);
        push_rect(&mut bytes, &self.bounds);
        push_rect(&mut bytes, &self.area);
        push_words(
            &mut bytes,
            &[
                self.hot_spot.x,
                self.hot_spot.y,
                self.key,
                self.port_height,
                self.port_stride,
                self.top_down,
            ],
        );
        push_rect(&mut bytes, &self.clip);
        push_words(&mut bytes, &[self.colour, self.x, self.y, self.ink]);
        bytes
    }
}

/// The colours a picture's pixels are drawn from: keys of the cases among them.
const PICTURE_COLOURS: [u8; 7] = [3, 5, 0xfe, 0xff, 7, 0, 9];

/// The picture's rows from its area's top: each a start column within the bounds, a count,
/// and that many pixels; rows of nothing follow to the end of the buffer.
fn picture_rows(case: &SpriteCase, salt: usize) -> [u8; SPRITE_BYTES] {
    let mut rows = Vec::new();
    let inset_left = case.area.left - case.bounds.left;
    let width = case.area.right - case.area.left;
    let height = case.area.bottom - case.area.top;
    for row in 0..height {
        let start = inset_left + (row * 3 + salt as i16) % 4;
        let count = (width - (start - inset_left) - row % 3).max(0);
        let count = if row % 5 == 4 { 0 } else { count };
        push_words(&mut rows, &[start, count]);
        for column in 0..count as usize {
            let shade = pattern_byte(row as usize * 31 + column, salt) as usize;
            rows.push(PICTURE_COLOURS[shade % PICTURE_COLOURS.len()]);
        }
    }
    let mut buffer = [0; SPRITE_BYTES];
    buffer[..rows.len()].copy_from_slice(&rows);
    buffer
}

fn port_pixels(salt: usize) -> [u8; BITMAP_BYTES] {
    std::array::from_fn(|position| pattern_byte(position, salt))
}

const PICTURE_SHAPES: [(Rect, Rect); 4] = [
    (
        Rect {
            left: 0,
            top: 0,
            right: 12,
            bottom: 10,
        },
        Rect {
            left: 0,
            top: 0,
            right: 12,
            bottom: 10,
        },
    ),
    (
        Rect {
            left: 0,
            top: 0,
            right: 16,
            bottom: 16,
        },
        Rect {
            left: 2,
            top: 3,
            right: 13,
            bottom: 14,
        },
    ),
    (
        Rect {
            left: 4,
            top: -2,
            right: 9,
            bottom: 4,
        },
        Rect {
            left: 5,
            top: -1,
            right: 9,
            bottom: 3,
        },
    ),
    (
        Rect {
            left: -1000,
            top: 0,
            right: 30,
            bottom: 8,
        },
        Rect {
            left: -1000,
            top: 0,
            right: -992,
            bottom: 8,
        },
    ),
];

const PORT_SHAPES: [(i16, i16, i16); 4] = [(24, 32, 1), (24, 32, 0), (21, 36, 1), (21, 36, 2)];
const PLACES: [(i16, i16); 9] = [
    (0, 0),
    (6, 5),
    (-5, -4),
    (25, 18),
    (10, 20),
    (-30, 3),
    (40, 2),
    (3, -40),
    (14, 8),
];
const HOT_SPOTS: [Point; 3] = [
    Point { x: 0, y: 0 },
    Point { x: -4, y: -3 },
    Point { x: 3, y: 5 },
];
const COLOURS: [i16; 5] = [-1, -2, 5, 0x1ff, 0];

fn sprite_cases() -> Vec<SpriteCase> {
    let mut cases = Vec::new();
    for (numerator, denominator) in SCALES {
        for (bounds, area) in PICTURE_SHAPES {
            for (port_height, port_stride, top_down) in PORT_SHAPES {
                let clips = [
                    rect(0, 0, 32, port_height),
                    rect(5, 3, 27, port_height - 4),
                    rect(10, 10, 10, 12),
                ];
                for clip in clips {
                    for (x, y) in PLACES {
                        let turn = cases.len();
                        cases.push(SpriteCase {
                            numerator,
                            denominator,
                            bounds,
                            area,
                            hot_spot: HOT_SPOTS[turn % HOT_SPOTS.len()],
                            key: i16::from(PICTURE_COLOURS[turn % PICTURE_COLOURS.len()]),
                            port_height,
                            port_stride,
                            top_down,
                            clip,
                            colour: COLOURS[turn % COLOURS.len()],
                            x,
                            y,
                            ink: (turn % 256) as i16,
                        });
                    }
                }
            }
        }
    }
    cases.extend(too_large_cases());
    cases
}

/// Pictures whose bounds, scaled, are wider or taller than a scale map, or just fit.
fn too_large_cases() -> Vec<SpriteCase> {
    let small_area = rect(0, 0, 6, 6);
    let sized = [
        ((1, 1), rect(0, 0, 1025, 6)),
        ((1, 1), rect(0, 0, 1024, 6)),
        ((1, 1), rect(0, 0, 6, 1025)),
        ((2, 1), rect(0, 0, 513, 6)),
        ((2, 1), rect(0, 0, 512, 6)),
        ((1, 2), rect(0, 0, 2050, 6)),
        ((1, 2), rect(0, 0, 2049, 6)),
        ((3, 2), rect(0, 0, 6, 700)),
    ];
    sized
        .into_iter()
        .map(|((numerator, denominator), bounds)| SpriteCase {
            numerator,
            denominator,
            bounds,
            area: small_area,
            hot_spot: Point { x: 0, y: 0 },
            key: 0,
            port_height: 24,
            port_stride: 32,
            top_down: 1,
            clip: rect(0, 0, 32, 24),
            colour: -1,
            x: 4,
            y: 4,
            ink: 9,
        })
        .collect()
}

/// A drawing routine, given the system, the scale, the picture, the port and the case.
type DrawRoutine = fn(&mut DrawingSystem, &SpriteScale, &Sprite, &Port, &SpriteCase) -> Rect;

fn check_drawing(routine: &str, draw: DrawRoutine) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (turn, case) in sprite_cases().iter().enumerate() {
        let rows = picture_rows(case, turn);
        let pixels = port_pixels(turn);
        oracle_input.extend(case.oracle_bytes());
        oracle_input.extend(rows);
        oracle_input.extend(pixels);

        let mut system = DrawingSystem::default();
        let sprite_pixels = system.memory.allocate(SPRITE_BYTES);
        system
            .memory
            .bytes_mut(sprite_pixels, "test")
            .copy_from_slice(&rows);
        let port_bits = system.memory.allocate(BITMAP_BYTES);
        system
            .memory
            .bytes_mut(port_bits, "test")
            .copy_from_slice(&pixels);
        let window = system.keep_record(GrafRec {
            top_down: case.top_down,
            ..GrafRec::default()
        });
        let port = Port {
            height: case.port_height,
            row_bytes: case.port_stride,
            clip: case.clip,
            pixels: port_bits,
            window,
            ..Port::default()
        };
        let sprite = Sprite {
            bounds: case.bounds,
            area: case.area,
            hot_spot: case.hot_spot,
            key: case.key as u8,
            pixels: sprite_pixels,
            ..Sprite::EMPTY
        };
        let scale = scale_of(case.numerator, case.denominator);
        let drawn = draw(&mut system, &scale, &sprite, &port, case);
        push_rect(&mut ported_results, &drawn);
        ported_results.extend_from_slice(system.memory.bytes(port_bits, "test"));
    }
    assert_drawing_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn sprite_draw_sprite_matches_the_original() {
    check_drawing("Sprite_DrawSprite", |system, scale, sprite, port, case| {
        sprite_draw_sprite(system, scale, sprite, port, case.colour, case.x, case.y)
    });
}

#[test]
fn sprite_draw_mono_sprite_matches_the_original() {
    check_drawing(
        "Sprite_DrawMonoSprite",
        |system, scale, sprite, port, case| {
            let ink = case.ink as u8;
            sprite_draw_mono_sprite(
                system,
                scale,
                sprite,
                port,
                case.colour,
                case.x,
                case.y,
                ink,
            )
        },
    );
}

#[test]
fn sprite_draw_matches_the_original() {
    check_drawing("sprite_draw", |system, scale, sprite, port, case| {
        sprite_draw(system, scale, sprite, port, case.x, case.y)
    });
}

#[test]
fn sprite_draw_mono_matches_the_original() {
    check_drawing("Sprite_DrawMono", |system, scale, sprite, port, case| {
        sprite_draw_mono(system, scale, sprite, port, case.x, case.y, case.ink as u8)
    });
}

#[test]
fn sprite_draw_in_colour_matches_the_original() {
    check_drawing(
        "sprite_draw_in_colour",
        |system, scale, sprite, port, case| {
            let key = case.colour as u8;
            sprite_draw_in_colour(system, scale, sprite, port, key, case.x, case.y)
        },
    );
}

#[test]
fn sprite_draw9_in_colour_matches_the_original() {
    check_drawing(
        "sprite_draw9_in_colour",
        |system, scale, sprite, port, case| {
            let (key, ink) = (case.colour as u8, case.ink as u8);
            sprite_draw9_in_colour(system, scale, sprite, port, key, case.x, case.y, ink)
        },
    );
}

#[test]
fn sprite_draw_colour_fe_matches_the_original() {
    check_drawing(
        "sprite_draw_colour_fe",
        |system, scale, sprite, port, case| {
            sprite_draw_colour_fe(system, scale, sprite, port, case.x, case.y)
        },
    );
}

//! A row of pictures is laid out as in the original.
//!
//! Left out: rows whose picture is wider than the span, where the original never comes
//! back (entry B65) and the port stops; the last test shows the port stopping. Every
//! number the routine works out for the cases here fits 16 bits: the widest row is 999
//! steps of one.

use colonization_rules::drawing::Sprite;
use colonization_rules::game::Game;
use colonization_rules::icon_row::{compute_icon_row, in_icon_row, IconRow, IconRowPlace};
use colonization_rules::screen_area::Rect;
use original_check::assert_matches_original;

/// Matches `oracle/groups/icon_row.c`.
const LEFT_UNSET: i16 = 0x5a5a;
const FRAMED_STYLE: i16 = 2;
const FRAME_WIDTH: i16 = 2;

/// The first and last picture and the one the fort's row uses.
const PICTURES: [i16; 3] = [0, 0x67, 0x83];
/// Left and right edges of a picture's drawn area: no width, one, and widths on both
/// sides of a power of two, the last away from the left edge.
const AREAS: [(i16, i16); 5] = [(0, 0), (0, 1), (0, 16), (0, 32), (5, 38)];
/// Below nought, none, one (no gap), and rows that fit, that need each step shortened
/// and that need halving.
const SHOWN: [i16; 9] = [-1, 0, 1, 2, 3, 10, 100, 500, 1000];
const COUNTED: [i16; 3] = [0, 1, -1];
const SPANS: [i16; 6] = [0, 34, 40, 100, 320, 640];
/// No wider span, one narrower than any row, and ones narrower and wider than the span.
const WIDER_SPANS: [i16; 5] = [0, 1, 90, 330, 640];
/// The frame's bit alone, with others, and others without it.
const STYLES: [i16; 5] = [0, 2, 1, 3, 0x102];
const STARTS: [i16; 2] = [0, 117];

fn game_with_picture(picture: i16, area: (i16, i16)) -> Game {
    let mut game = Game::blank();
    game.icon_sprites[picture as usize] = Sprite {
        area: Rect {
            left: area.0,
            top: 0,
            right: area.1,
            bottom: 0,
        },
        ..Sprite::EMPTY
    };
    game
}

fn picture_is_wider_than_span(area: (i16, i16), place: IconRowPlace) -> bool {
    let frame = if place.style & FRAMED_STYLE != 0 {
        FRAME_WIDTH
    } else {
        0
    };
    area.1 - area.0 + frame > place.span
}

#[test]
fn compute_icon_row_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let mut case_number = 0usize;
    for area in AREAS {
        for shown in SHOWN {
            for span in SPANS {
                for wider_span in WIDER_SPANS {
                    for style in STYLES {
                        let place = IconRowPlace {
                            span,
                            wider_span,
                            style,
                        };
                        if picture_is_wider_than_span(area, place) {
                            continue;
                        }
                        case_number += 1;
                        let picture = PICTURES[case_number % PICTURES.len()];
                        let counted = COUNTED[case_number % COUNTED.len()];
                        let start = STARTS[case_number % STARTS.len()];
                        let wants_room_left = i16::from(!case_number.is_multiple_of(4));
                        for number in [
                            picture,
                            area.0,
                            area.1,
                            shown,
                            counted,
                            start,
                            200,
                            span,
                            wider_span,
                            style,
                            wants_room_left,
                        ] {
                            oracle_input.extend(number.to_le_bytes());
                        }
                        let game = game_with_picture(picture, area);
                        let mut x = start;
                        let row = compute_icon_row(&game, picture, shown, counted, &mut x, place);
                        let halvings = row.fit.map_or(LEFT_UNSET, |fit| fit.halvings);
                        let room_left = match row.fit {
                            Some(fit) if wants_room_left != 0 => fit.room_left,
                            _ => LEFT_UNSET,
                        };
                        for number in [row.step, x, halvings, room_left] {
                            ported_results.extend(number.to_le_bytes());
                        }
                    }
                }
            }
        }
    }
    assert_matches_original("ComputeIconRow", &oracle_input, &ported_results);
}

/// Rows of no, one, a few and crowded pictures, plain and framed, centred and not, with
/// points every third dot from left of the row to right of it, on four heights: the
/// picture's top edge and the dot below it, its last dot and the one below that.
#[test]
fn in_icon_row_matches_the_original() {
    const PICTURE: i16 = 0x52;
    /// Left, top, right and bottom of the picture's drawn area.
    const AREAS: [[i16; 4]; 2] = [[0, 0, 16, 20], [4, 3, 37, 11]];
    const COUNTS: [(i16, i16); 7] = [(0, 3), (3, 0), (1, 1), (3, 3), (2, 5), (30, 30), (1, -1)];
    const SPANS: [i16; 3] = [40, 100, 320];
    const STYLES: [i16; 2] = [0, 2];
    const START: (i16, i16) = (50, 60);

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for area in AREAS {
        let game = {
            let mut game = Game::blank();
            game.icon_sprites[PICTURE as usize] = Sprite {
                area: Rect {
                    left: area[0],
                    top: area[1],
                    right: area[2],
                    bottom: area[3],
                },
                ..Sprite::EMPTY
            };
            game
        };
        let height = area[3] - area[1];
        for (shown, counted) in COUNTS {
            for span in SPANS {
                for wider_span in [0, span] {
                    for style in STYLES {
                        let place = IconRowPlace {
                            span,
                            wider_span,
                            style,
                        };
                        for point_x in (START.0 - 30..START.0 + span + 30).step_by(3) {
                            for point_y in [0, 1, height - 1, height].map(|down| START.1 + down) {
                                let numbers = [PICTURE, area[0], area[1], area[2], area[3]]
                                    .into_iter()
                                    .chain([shown, counted, START.0, START.1])
                                    .chain([span, wider_span, style, point_x, point_y]);
                                for number in numbers {
                                    oracle_input.extend(number.to_le_bytes());
                                }
                                let found = in_icon_row(
                                    &game,
                                    PICTURE,
                                    shown,
                                    counted,
                                    START,
                                    place,
                                    (point_x, point_y),
                                );
                                ported_results.extend(found.to_le_bytes());
                            }
                        }
                    }
                }
            }
        }
    }
    assert_matches_original("InIconRow", &oracle_input, &ported_results);
}

#[test]
fn a_row_of_nothing_reports_no_fit() {
    let game = game_with_picture(0, (0, 16));
    let place = IconRowPlace {
        span: 100,
        wider_span: 100,
        style: 0,
    };
    let mut x = 7;
    let row = compute_icon_row(&game, 0, 0, 3, &mut x, place);
    assert_eq!((row, x), (IconRow { step: 0, fit: None }, 7));
}

#[test]
#[should_panic(expected = "ComputeIconRow never ends: no halving of a row 1 wide fits -6")]
fn a_span_narrower_than_the_picture_is_refused() {
    let game = game_with_picture(0, (0, 16));
    let place = IconRowPlace {
        span: 10,
        wider_span: 0,
        style: 0,
    };
    compute_icon_row(&game, 0, 2, 2, &mut 0, place);
}

#[test]
#[should_panic(expected = "ComputeIconRow reads picture 132 of the row pictures")]
fn a_picture_past_the_row_pictures_is_refused() {
    let place = IconRowPlace {
        span: 100,
        wider_span: 0,
        style: 0,
    };
    compute_icon_row(&Game::blank(), 0x84, 2, 2, &mut 0, place);
}

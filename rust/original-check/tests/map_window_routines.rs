//! What the map window works out from its frame, its zoom and the square the map is
//! centred on is what the original works out.

use colonization_rules::child_window::MapWindow;
use colonization_rules::event_table::Handler;
use colonization_rules::game::Game;
use colonization_rules::map::MapSize;
use colonization_rules::map_window::{
    compute_view_parameters, map_win_compute_view_parameters, map_win_conform_to_view_window,
    mappos_to_winpos, MapWindowObject,
};
use colonization_rules::screen_area::Rect;
use colonization_rules::window_object::ChildWindow;
use original_check::assert_matches_original;

fn child_window_framed(frame: Rect) -> ChildWindow {
    ChildWindow {
        repaint: Handler::NONE,
        resize: Handler::NONE,
        rect: frame,
        ..ChildWindow::default()
    }
}

fn extend_with_edges(bytes: &mut Vec<u8>, area: Rect) {
    for edge in [area.left, area.top, area.right, area.bottom] {
        bytes.extend(edge.to_le_bytes());
    }
}

/// Frames at and away from the window's corner, with areas that end before, at and past
/// each frame's width and height, counted from the area's own edges.
///
/// Left out: edges past a few thousand either way, whose sums the oracle's wider `int`
/// would not wrap as the original's does.
#[test]
fn map_win_conform_to_view_window_matches_the_original() {
    const FRAMES: [Rect; 3] = [
        Rect {
            left: 10,
            top: 32,
            right: 630,
            bottom: 470,
        },
        Rect {
            left: 0,
            top: 0,
            right: 100,
            bottom: 50,
        },
        Rect {
            left: 40,
            top: 20,
            right: 30,
            bottom: 10,
        },
    ];
    const STARTS: [i16; 5] = [-20, 0, 1, 49, 300];
    const LENGTHS: [i16; 9] = [-30, 0, 1, 50, 51, 99, 100, 320, 621];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for frame in FRAMES {
        for left in STARTS {
            for width in LENGTHS {
                for top in STARTS {
                    for height in LENGTHS {
                        let mut area = Rect {
                            left,
                            top,
                            right: left + width,
                            bottom: top + height,
                        };
                        extend_with_edges(&mut oracle_input, frame);
                        extend_with_edges(&mut oracle_input, area);
                        map_win_conform_to_view_window(&child_window_framed(frame), &mut area);
                        extend_with_edges(&mut ported_results, area);
                    }
                }
            }
        }
    }
    assert_matches_original("MapWin_ConformToViewWindow", &oracle_input, &ported_results);
}

/// Every zoom the map window reaches and some past them, frames whose sides are and are
/// not whole squares, and centres near each edge of the map and off it.
///
/// Left out: frames that show as many squares as the map has or more. The file the oracle
/// is built from limits the view to the map there, which the 1995 program does not, so
/// the two would differ. No frame here is larger than 640 by 480, which at the smallest
/// square the zooms here give is 40 by 30 squares, fewer than either map has.
#[test]
fn computing_the_view_matches_the_original() {
    type Compute = fn(&mut Game, MapWindow, ChildWindow);
    const ROUTINES: [(&str, Compute); 2] = [
        ("MapWin_ComputeViewParameters", |game, map_window, child| {
            map_win_compute_view_parameters(game, &map_window, &child)
        }),
        ("ComputeViewParameters", |game, map_window, child| {
            game.map_window = MapWindowObject {
                map: map_window,
                child,
                ..MapWindowObject::default()
            };
            compute_view_parameters(game)
        }),
    ];
    const ZOOMS: [i16; 11] = [-4, -3, -2, -1, 0, 1, 2, 3, 4, 5, 9];
    const FRAMES: [Rect; 6] = [
        Rect {
            left: 10,
            top: 32,
            right: 630,
            bottom: 470,
        },
        Rect {
            left: 0,
            top: 0,
            right: 640,
            bottom: 480,
        },
        Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        Rect {
            left: 5,
            top: 5,
            right: 6,
            bottom: 38,
        },
        Rect {
            left: 100,
            top: 90,
            right: 60,
            bottom: 70,
        },
        Rect {
            left: 0,
            top: 0,
            right: 333,
            bottom: 97,
        },
    ];
    const CENTERS: [(i16, i16); 9] = [
        (0, 0),
        (1, 1),
        (5, 9),
        (29, 36),
        (20, 15),
        (41, 31),
        (56, 70),
        (57, 71),
        (-3, 200),
    ];
    const MAP_SIZES: [MapSize; 2] = [
        MapSize {
            width: 58,
            height: 72,
        },
        MapSize {
            width: 42,
            height: 32,
        },
    ];

    for (routine, compute) in ROUTINES {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for zoom in ZOOMS {
            for frame in FRAMES {
                for (center_column, center_row) in CENTERS {
                    for map_size in MAP_SIZES {
                        oracle_input.extend(zoom.to_le_bytes());
                        extend_with_edges(&mut oracle_input, frame);
                        for number in [center_column, center_row, map_size.width, map_size.height] {
                            oracle_input.extend(number.to_le_bytes());
                        }
                        let mut game = Game::blank();
                        game.map_size = map_size;
                        game.view.center_column = center_column;
                        game.view.center_row = center_row;
                        compute(
                            &mut game,
                            MapWindow {
                                zoom,
                                ..MapWindow::default()
                            },
                            child_window_framed(frame),
                        );
                        let view = game.view;
                        for number in [
                            view.columns,
                            view.rows,
                            view.square_width,
                            view.square_height,
                            view.first_column,
                            view.first_row,
                            view.last_column,
                            view.last_row,
                        ] {
                            ported_results.extend(number.to_le_bytes());
                        }
                    }
                }
            }
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

#[test]
#[should_panic(expected = "MapWin_ComputeViewParameters divides by a square size of 0 at zoom -8")]
fn a_square_size_of_nought_is_refused() {
    map_win_compute_view_parameters(
        &mut Game::blank(),
        &MapWindow {
            zoom: -8,
            ..MapWindow::default()
        },
        &child_window_framed(Rect::default()),
    );
}

/// Every zoom the map window reaches, frames whose sides less a square are even, odd and
/// less than nought, and squares at, beside and far from the centre square: nearer it as
/// they are, nearer one map to the west, nearer one map to the east, and as near either
/// way.
///
/// Left out: squares more than a few hundred from the centre, whose distance in pixels
/// the oracle's wider `int` would not wrap as the original's does.
#[test]
fn mappos_to_winpos_matches_the_original() {
    const ZOOMS: [i16; 10] = [-8, -4, -3, -1, 0, 1, 2, 3, 4, 5];
    const FRAMES: [Rect; 4] = [
        Rect {
            left: 10,
            top: 32,
            right: 630,
            bottom: 470,
        },
        Rect {
            left: 0,
            top: 0,
            right: 333,
            bottom: 97,
        },
        Rect {
            left: -7,
            top: 5,
            right: -6,
            bottom: 6,
        },
        Rect {
            left: 100,
            top: 90,
            right: 60,
            bottom: 71,
        },
    ];
    const CENTERS: [(i16, i16); 4] = [(1, 1), (29, 36), (56, 70), (-3, 200)];
    const MAP_WIDTHS: [i16; 4] = [58, 42, 0, -58];
    const COLUMNS: [i16; 12] = [-60, -30, -1, 0, 1, 27, 28, 29, 30, 57, 58, 120];
    const ROWS: [i16; 5] = [-5, 0, 36, 71, 150];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for zoom in ZOOMS {
        for frame in FRAMES {
            for (center_column, center_row) in CENTERS {
                for map_width in MAP_WIDTHS {
                    for column in COLUMNS {
                        for row in ROWS {
                            oracle_input.extend(zoom.to_le_bytes());
                            extend_with_edges(&mut oracle_input, frame);
                            for number in [center_column, center_row, map_width, column, row] {
                                oracle_input.extend(number.to_le_bytes());
                            }
                            let drawn_at = mappos_to_winpos(
                                &MapWindow {
                                    zoom,
                                    center_column,
                                    center_row,
                                },
                                &child_window_framed(frame),
                                MapSize {
                                    width: map_width,
                                    height: 72,
                                },
                                column,
                                row,
                            );
                            ported_results.extend(drawn_at.x.to_le_bytes());
                            ported_results.extend(drawn_at.y.to_le_bytes());
                        }
                    }
                }
            }
        }
    }
    assert_matches_original("mappos_to_winpos", &oracle_input, &ported_results);
}

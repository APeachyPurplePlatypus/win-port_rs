//! The ship of the opening: its voyage along its path, its stop, its time at anchor, and
//! the title screen put together once it has arrived.

use crate::drawing::{port_width_1010_2ba0, Sprite};
use crate::event_table::EventTable;
use crate::game::Game;
use crate::host::{CdPlayer, Drawing, SoundPlayer, TickClock, WindowSystem};
use crate::opening::{
    opening_refresh_update_port, Opening, LAST_SCENE, OPENING_TUNE, SET, TITLE_SCREEN_SCENE,
};
use crate::opening_credits::{BAND_WITHOUT_CREDIT, CREDIT_BAND};
use crate::row_wipe::{do_fizzle, Wipe};
use crate::screen_area::{rect_height_1010_2b81, rect_width_1010_2b62, Point, Rect};
use crate::sound::sound_play;
use crate::window_making::GameWindowParts;
use crate::window_object::{DialogWindow, GameWindow};
use crate::window_ref::EventWindow;
use crate::window_system::msget_ticks_1010_2bbf;

const ROUTINE: &str = "Opening_DoShip";

const SAILING: i16 = 0;
const STOPPING: i16 = 1;
const ANCHORED: i16 = 2;

/// How many frames the ship spends in each part of its voyage that has an end.
const STOPPING_FRAME_COUNT: i16 = 18;
const ANCHORED_FRAME_COUNT: i16 = 54;
/// The sailing frames go round and round until the path ends.
const SAILING_FRAME_COUNT: i16 = 8;

/// The scene moves two pixels for each place on the ship's path.
const SCROLL_PER_PLACE: i16 = 2;

/// The title screen: the lower band put back without a credit, the ship at anchor, the logo
/// across the top, all brought onto the window with a fizzle, which then stays up a while.
const SHIP_AT_ANCHOR: Point = Point { x: 0x144, y: 0x111 };
const TITLE_FIZZLE: Wipe = Wipe {
    area: Rect {
        left: 0,
        top: 0,
        right: 0x280,
        bottom: 0x1e0,
    },
    x: 0,
    y: 0,
    transparent_color: -1,
    rows_at_a_time: 0x1e,
};
const TITLE_SCREEN_TICKS: i32 = 0x1e0;

/// The original's `Opening_DoShip`: one step of the ship's part of the opening. While it
/// sails, stops and lies at anchor, the ship's next frame is drawn on the scene, after
/// keeping what it covers. Then the title screen is put together and fizzled onto the
/// window, and the opening ends once its time is up.
///
/// Panics for a frame or a place on the path past those there are, which the original reads
/// from whatever follows them.
pub fn opening_do_ship(
    game: &mut Game,
    opening: &mut Opening,
    host: &mut (impl Drawing + WindowSystem + CdPlayer + SoundPlayer),
    clock: &mut impl TickClock,
) {
    match opening.state {
        SAILING => sail(opening, host),
        STOPPING => stop(opening, host),
        ANCHORED => lie_at_anchor(game, opening, host),
        TITLE_SCREEN_SCENE => put_up_the_title_screen(game, opening, host, clock),
        LAST_SCENE => end_once_the_title_has_been_up_long_enough(opening, clock),
        _ => {}
    }
}

fn end_once_the_title_has_been_up_long_enough(opening: &mut Opening, clock: &mut impl TickClock) {
    if msget_ticks_1010_2bbf(clock) > opening.title_deadline {
        opening.sequence_done = SET;
    }
}

fn sail(opening: &mut Opening, host: &mut impl Drawing) {
    let place_index = opening.scroll / SCROLL_PER_PLACE;
    let place = place_on_path(opening, place_index);
    let ship = *frame_of(&opening.sailing_frames, opening.frame);
    draw_the_ship(opening, host, &ship, place);
    opening.frame = next_frame(opening.frame, SAILING_FRAME_COUNT);
    if place_on_path(opening, place_index.wrapping_add(1)).x < 0 {
        opening.state = STOPPING;
        opening.frame = 0;
        opening.ship_stopped_at = place_on_path(opening, place_index.wrapping_sub(1));
    }
}

fn stop(opening: &mut Opening, host: &mut impl Drawing) {
    let ship = *frame_of(&opening.stopping_frames, opening.frame);
    draw_the_ship(opening, host, &ship, opening.ship_stopped_at);
    opening.frame = opening.frame.wrapping_add(1);
    if opening.frame >= STOPPING_FRAME_COUNT {
        opening.frame = 0;
        opening.state = ANCHORED;
    }
}

fn lie_at_anchor(
    game: &mut Game,
    opening: &mut Opening,
    host: &mut (impl Drawing + CdPlayer + SoundPlayer),
) {
    if !opening.sound_played {
        sound_play(game, host, OPENING_TUNE);
        opening.sound_played = true;
    }
    let ship = *frame_of(&opening.anchored_frames, opening.frame);
    draw_the_ship(opening, host, &ship, opening.ship_stopped_at);
    opening.frame = opening.frame.wrapping_add(1);
    if opening.frame >= ANCHORED_FRAME_COUNT {
        opening.frame = 0;
        opening.state = TITLE_SCREEN_SCENE;
        opening_refresh_update_port(game, opening, host);
    }
}

fn next_frame(frame: i16, frame_count: i16) -> i16 {
    let next = frame.wrapping_add(1);
    if next >= frame_count {
        0
    } else {
        next
    }
}

/// Keeps what the ship is to cover on the scene, by the ship's picture's size and its hot
/// spot, then draws the ship at the place and notes it as the ship last drawn.
fn draw_the_ship(opening: &mut Opening, host: &mut impl Drawing, ship: &Sprite, place: Point) {
    opening.behind_ship_area = Rect {
        left: 0,
        top: 0,
        right: rect_width_1010_2b62(&ship.bounds),
        bottom: rect_height_1010_2b81(&ship.bounds),
    };
    let (hot_x, hot_y) = host.hot_spot(ship);
    opening.ship_area = moved_by(
        &opening.behind_ship_area,
        place.x.wrapping_add(hot_x),
        place.y.wrapping_add(hot_y),
    );
    host.copy_to_port(
        &opening.scene,
        &opening.behind_ship,
        &opening.ship_area,
        &opening.behind_ship_area,
    );
    host.draw_sprite(ship, &opening.scene, place.x, place.y);
    opening.ship_x = place.x;
    opening.ship_y = place.y;
    opening.ship_sprite = Some(*ship);
}

fn moved_by(area: &Rect, across: i16, down: i16) -> Rect {
    Rect {
        left: area.left.wrapping_add(across),
        top: area.top.wrapping_add(down),
        right: area.right.wrapping_add(across),
        bottom: area.bottom.wrapping_add(down),
    }
}

fn put_up_the_title_screen(
    game: &mut Game,
    opening: &mut Opening,
    host: &mut (impl Drawing + WindowSystem),
    clock: &mut impl TickClock,
) {
    host.copy_to_port(
        &opening.scene,
        &opening.scene,
        &BAND_WITHOUT_CREDIT,
        &CREDIT_BAND,
    );
    let last_anchored_frame = opening.anchored_frames[opening.anchored_frames.len() - 1];
    host.draw_sprite(
        &last_anchored_frame,
        &opening.scene,
        SHIP_AT_ANCHOR.x,
        SHIP_AT_ANCHOR.y,
    );
    let logo_x = port_width_1010_2ba0(&opening.window) >> 1;
    host.draw_sprite(&opening.logo, &opening.scene, logo_x, 0);
    do_fizzle(
        &mut game.random,
        host,
        &opening.scene,
        &window_of(opening),
        &TITLE_FIZZLE,
    );
    opening.state = LAST_SCENE;
    opening.title_deadline = msget_ticks_1010_2bbf(clock).wrapping_add(TITLE_SCREEN_TICKS);
}

/// The opening's window as a game window, of which a fizzle uses the port and the screen.
fn window_of(opening: &Opening) -> GameWindowParts {
    GameWindowParts {
        port: opening.window,
        screen: opening.screen,
        table: EventTable::EMPTY,
        events: EventWindow::default(),
        dialog: DialogWindow::default(),
        game: GameWindow::default(),
    }
}

fn place_on_path(opening: &Opening, index: i16) -> Point {
    usize::try_from(index)
        .ok()
        .and_then(|index| opening.ship_path.get(index))
        .copied()
        .unwrap_or_else(|| {
            panic!(
                "{ROUTINE} reads place {index} of the {} on the ship's path",
                opening.ship_path.len()
            )
        })
}

fn frame_of(frames: &[Sprite], frame: i16) -> &Sprite {
    usize::try_from(frame)
        .ok()
        .and_then(|frame| frames.get(frame))
        .unwrap_or_else(|| {
            panic!(
                "{ROUTINE} draws frame {frame} of the ship's {}",
                frames.len()
            )
        })
}

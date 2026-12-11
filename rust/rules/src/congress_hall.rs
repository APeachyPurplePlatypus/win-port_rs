//! The Continental Congress: the hall with each founding father the nation has in his seat,
//! and a father who has just joined brought in with a wipe.

use crate::control_chain::Controls;
use crate::desktop_backdrop::GAME_PALETTE_AT;
use crate::drawing::{Port, Sprite};
use crate::event_table::EventTable;
use crate::fathers::FATHER_COUNT;
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::nation::{has_father, set_father};
use crate::port_making::grport_ctor;
use crate::row_wipe::{do_fizzle, Wipe};
use crate::screen_area::{rect_height_1020_ad08, rect_width_1020_ace9, Rect};
use crate::super_window::{super_win_execute, super_win_go_away, super_win_init};
use crate::window_classes::{
    super_win_ctor_1020_ac8d, super_win_dtor, SuperWindowParts, GAME_COLOR_BYTES,
};
use crate::window_making::GameWindowParts;
use crate::window_object::{DialogWindow, GameWindow};
use crate::window_ref::{EventWindow, Screen, WindowRef};
use crate::window_system::{
    copy_all_to_screen_1020_abf0, msdo_all_tasks_1020_ac2d, show_window_1020_ac0e,
    win_center_1020_abcb,
};

/// The seats of the hall, as the program's data holds them: the father who sits in each,
/// and where his portrait is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FatherSeats {
    pub fathers: [u8; FATHER_COUNT],
    pub lefts: [i16; FATHER_COUNT],
    pub tops: [i16; FATHER_COUNT],
}

impl FatherSeats {
    pub const BLANK: FatherSeats = FatherSeats {
        fathers: [0; FATHER_COUNT],
        lefts: [0; FATHER_COUNT],
        tops: [0; FATHER_COUNT],
    };
}

/// A father not newly joined: the hall is shown as it is.
pub const NO_NEW_FATHER: i16 = -1;

const HALL_PICTURE: i16 = 0x2ee;
const HALL_FIRST_COLOR: i16 = 0x10;
const HALL_COLOR_COUNT: i16 = 0xcc;
const FIRST_PORTRAIT: i16 = 0x2bc;
const WHOLE_SCREEN: Rect = Rect {
    left: 0,
    top: 0,
    right: 0x280,
    bottom: 0x1e0,
};
const PORTRAIT_TRANSPARENT_COLOR: i16 = -1;
const PORTRAIT_ROWS_AT_A_TIME: i16 = 8;

/// The original's `show_fathers`: shows the hall with every father `nation` has. Where
/// `new_father` is not [`NO_NEW_FATHER`], the hall is shown first without him, he is given
/// to the nation, and his portrait is brought in with a wipe; the hall then waits until it
/// is sent away.
///
/// Panics where the new father has no seat, for which the original wipes in an area it
/// never set.
pub fn show_fathers(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing),
    controls: &Controls,
    nation: i16,
    new_father: i16,
) {
    let mut window = new_window();
    let mut hall = Port::default();
    grport_ctor(&mut hall);
    let mut portrait = Sprite::EMPTY;
    super_win_init(game, host, &mut window, WindowRef::ON_THE_STACK);
    let is_father_new = new_father >= 0;
    if is_father_new {
        set_father(&mut game.nations, nation, new_father, false);
    }
    draw_the_hall(game, host, &mut hall, &mut portrait, nation);
    show_the_hall(host, controls, &mut window.window, &hall);
    if is_father_new {
        set_father(&mut game.nations, nation, new_father, true);
        let seat = draw_the_hall(game, host, &mut hall, &mut portrait, nation)
            .into_iter()
            .rev()
            .find(|seat| seat.father == new_father)
            .unwrap_or_else(|| {
                panic!("show_fathers has no seat to bring father {new_father} into")
            });
        msdo_all_tasks_1020_ac2d(host);
        let wipe = Wipe {
            area: seat.area,
            x: seat.area.left,
            y: seat.area.top,
            transparent_color: PORTRAIT_TRANSPARENT_COLOR,
            rows_at_a_time: PORTRAIT_ROWS_AT_A_TIME,
        };
        do_fizzle(&mut game.random, host, &hall, &window.window, &wipe);
    }
    super_win_execute(game, host, controls, &mut window);
    super_win_go_away(host, &mut window);
    host.dispose_sprite(&mut portrait);
    host.dispose_port(&mut hall);
    super_win_dtor(host, game, &mut window);
}

/// The original's `ShowFloor`: the button of the report on the Continental Congress that
/// shows the hall of the nation the report is about.
pub fn show_floor(game: &mut Game, host: &mut (impl WindowSystem + Drawing), controls: &Controls) {
    let nation = game.congress_nation;
    show_fathers(game, host, controls, nation, NO_NEW_FATHER);
}

fn new_window() -> SuperWindowParts {
    let mut window = SuperWindowParts {
        window: GameWindowParts {
            port: Port::default(),
            screen: Screen::default(),
            table: EventTable::EMPTY,
            events: EventWindow::default(),
            dialog: DialogWindow::default(),
            game: GameWindow::default(),
        },
        backdrop_screen: Screen::default(),
        backdrop_table: EventTable::EMPTY,
        backdrop_events: EventWindow::default(),
        saved_colors: [0; GAME_COLOR_BYTES],
    };
    super_win_ctor_1020_ac8d(&mut window);
    window
}

/// A seat of the hall with a father in it, and the area of his portrait.
struct FilledSeat {
    father: i16,
    area: Rect,
}

/// Loads the hall and draws in it, seat by seat, each father the nation has.
fn draw_the_hall(
    game: &Game,
    host: &mut impl Drawing,
    hall: &mut Port,
    portrait: &mut Sprite,
    nation: i16,
) -> Vec<FilledSeat> {
    host.load_picture(
        hall,
        HALL_PICTURE,
        HALL_FIRST_COLOR,
        HALL_COLOR_COUNT,
        GAME_PALETTE_AT,
    );
    let seats = &game.father_seats;
    let mut filled = Vec::new();
    for seat in 0..FATHER_COUNT {
        let father = i16::from(seats.fathers[seat]);
        if !has_father(&game.nations, nation, father) {
            continue;
        }
        let (left, top) = (seats.lefts[seat], seats.tops[seat]);
        host.init_sprite(portrait, father.wrapping_add(FIRST_PORTRAIT));
        host.draw_sprite(portrait, hall, left, top);
        let area = Rect {
            left,
            top,
            right: rect_width_1020_ace9(&portrait.bounds).wrapping_add(left),
            bottom: rect_height_1020_ad08(&portrait.bounds).wrapping_add(top),
        };
        filled.push(FilledSeat { father, area });
    }
    filled
}

fn show_the_hall(
    host: &mut (impl WindowSystem + Drawing),
    controls: &Controls,
    shown: &mut GameWindowParts,
    hall: &Port,
) {
    host.copy_to_port(hall, &shown.port, &WHOLE_SCREEN, &WHOLE_SCREEN);
    copy_all_to_screen_1020_abf0(host, &shown.port, &shown.screen);
    win_center_1020_abcb(host, &shown.screen);
    show_window_1020_ac0e(host, controls, &shown.screen, &shown.dialog);
    msdo_all_tasks_1020_ac2d(host);
}

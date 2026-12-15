//! The credits of the window about the game: the founding fathers' portraits brought onto
//! its page a group at a time, with a word above and below for each group, then the whole
//! page with the game's logo and its copyright line.

use crate::about_pictures::{AboutPictures, LETTER_COUNT};
use crate::control_chain::Controls;
use crate::drawing::{
    port_height_1060_86e2, port_width_1060_86c9, sprite_height_1060_8842, sprite_width_1060_881f,
    Port, Sprite,
};
use crate::fathers::FATHER_COUNT;
use crate::game::Game;
use crate::host::{Drawing, TickClock, WindowSystem};
use crate::row_wipe::{do_fizzle, Wipe};
use crate::screen_area::{rect_width_1060_8865, Rect};
use crate::window_classes::{FIRST_GAME_COLOR, GAME_COLOR_BYTES, GAME_COLOR_COUNT};
use crate::window_making::{EventWindowParts, GameWindowParts};
use crate::window_ref::ColorTable;
use crate::window_system::{
    msdo_all_tasks_1060_86b6, msget_ticks_1060_87d0, mshide_window_of_1060_87fe,
    show_window_1060_87b1,
};

const ROUTINE: &str = "AboutWin_UpdateCredits";

pub const CREDIT_STEP_COUNT: usize = 14;
pub const CREDIT_GROUP_COUNT: usize = 7;
pub const CREDIT_GROUP_SIZE: usize = 8;

/// The steps below this one each bring a group of portraits in.
const PAUSE_STEP: i16 = 0xe;
const WHOLE_PAGE_STEP: i16 = 0xf;
/// The step a key or a click in the window skips to.
const HURRIED_STEP: i16 = 0x10;
const TICKS_BETWEEN_STEPS: i32 = 0x3c;

const NO_GROUP: i16 = -1;
const NO_MEMBER: i16 = -1;
const SHOWN: i16 = 1;

const FIRST_PORTRAIT: i16 = 0x2bc;
const WORD_ABOVE_TOP: i16 = 0x1e;
const WORD_BELOW_ABOVE_THE_BOTTOM: i16 = 0x3c;

const LOGO_BOX_WIDER_THAN_THE_LOGO: i16 = 0x10;
const LOGO_BOX_HIGHER_THAN_THE_LOGO: i16 = 0x20;
const LOGO_BOX_ABOVE_THE_BOTTOM: i16 = 0xb6;
const LOGO_ABOVE_THE_BOTTOM: i16 = 0xfa;
const COPYRIGHT_ABOVE_THE_BOTTOM: i16 = 0x2c;
const COPYRIGHT_COLOR: u8 = 0xfb;
const CENTERED: i16 = 0x10;
const COPYRIGHT: &[u8] = b"Copyright\xa9 1994, 1995 by MicroProse Software Inc.";

const WIPE_TRANSPARENT_COLOR: i16 = -1;
const WIPE_ROWS_AT_A_TIME: i16 = 0x1e;

/// What each step of the credits shows: the group of portraits it brings in, or
/// [`NO_GROUP`], and the letter pictures drawn above and below the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreditSteps {
    /// The fathers in each group, [`NO_MEMBER`] where a group has fewer.
    pub group_members: [[i16; CREDIT_GROUP_SIZE]; CREDIT_GROUP_COUNT],
    pub groups: [i16; CREDIT_STEP_COUNT],
    pub words_above: [i16; CREDIT_STEP_COUNT],
    pub words_below: [i16; CREDIT_STEP_COUNT],
}

impl CreditSteps {
    pub const BLANK: CreditSteps = CreditSteps {
        group_members: [[0; CREDIT_GROUP_SIZE]; CREDIT_GROUP_COUNT],
        groups: [0; CREDIT_STEP_COUNT],
        words_above: [0; CREDIT_STEP_COUNT],
        words_below: [0; CREDIT_STEP_COUNT],
    };
}

/// The window about the game, with the pictures its credits are drawn from.
#[derive(Debug)]
pub struct AboutWindowParts {
    pub window: GameWindowParts,
    /// The black window over the whole screen that the window about the game stands on.
    pub backdrop: EventWindowParts,
    /// The colour table the original makes with the window.
    pub colors: ColorTable,
    /// The game's colours as they were before the window changed them.
    pub saved_colors: [u8; GAME_COLOR_BYTES],
    /// The page as it is drawn, before it is brought onto the window.
    pub page: Port,
    /// The background the page is drawn on.
    pub background: Port,
    pub overlay: Port,
    pub whole: Rect,
    pub top_strip: Rect,
    pub bottom_strip: Rect,
    pub pictures: AboutPictures,
    /// The picture the box behind the logo is tiled with.
    pub tile: Sprite,
    pub start: i32,
    /// When the last step was shown, in ticks.
    pub last: i32,
    /// [`SHOWN`] for each father whose portrait the credits have brought in.
    pub shown: [i16; FATHER_COUNT],
}

/// The original's `AboutWin_DoCredits`: shows the window about the game and runs its
/// credits until a key or a click has sent it away, then hides it, puts the game's colours
/// back and hides the backdrop.
pub fn about_win_do_credits(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + TickClock),
    controls: &Controls,
    about: &mut AboutWindowParts,
) {
    let window = &about.window;
    show_window_1060_87b1(host, controls, &window.screen, &window.dialog);
    msdo_all_tasks_1060_86b6(host);
    let now = msget_ticks_1060_87d0(host);
    about.last = now;
    about.start = now;
    while !game.is_about_done {
        about_win_update_credits(game, host, about);
        host.do_dialog_task(game, &about.window.table);
    }
    mshide_window_of_1060_87fe(host, &about.window.screen);
    host.fill_game_palette(FIRST_GAME_COLOR, GAME_COLOR_COUNT, &about.saved_colors);
    msdo_all_tasks_1060_86b6(host);
    mshide_window_of_1060_87fe(host, &about.backdrop.screen);
    msdo_all_tasks_1060_86b6(host);
}

/// The original's `AboutWin_UpdateCredits`: once a second has passed since the last step,
/// shows the next step of the credits: a group of portraits, a pause, or the whole page with
/// the logo. A window hurried to its end is shown with every portrait.
///
/// Panics where the tables of the steps name a step, a group, a father or a word past
/// their ends, which the original would read and write all the same.
pub fn about_win_update_credits(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + TickClock),
    about: &mut AboutWindowParts,
) {
    if game.about_step < PAUSE_STEP && has_a_step_passed(host, about) {
        bring_in_the_next_group(game, host, about);
        finish_the_step(game, host, about);
    } else if game.about_step == PAUSE_STEP && has_a_step_passed(host, about) {
        game.about_step = game.about_step.wrapping_add(1);
        about.last = msget_ticks_1060_87d0(host).wrapping_add(TICKS_BETWEEN_STEPS);
    } else if game.about_step == HURRIED_STEP {
        about.shown = [SHOWN; FATHER_COUNT];
        game.about_step = WHOLE_PAGE_STEP;
    }
    if game.about_step == WHOLE_PAGE_STEP && has_a_step_passed(host, about) {
        draw_the_whole_page(game, host, about);
        finish_the_step(game, host, about);
    }
}

fn has_a_step_passed(clock: &mut impl TickClock, about: &AboutWindowParts) -> bool {
    msget_ticks_1060_87d0(clock) > about.last.wrapping_add(TICKS_BETWEEN_STEPS)
}

fn bring_in_the_next_group(game: &Game, host: &mut impl Drawing, about: &mut AboutWindowParts) {
    let step = step_index(game.about_step);
    let steps = &game.credit_steps;
    let group = steps.groups[step];
    if group != NO_GROUP {
        for member in members_of(steps, group) {
            if member != NO_MEMBER {
                about.shown[father_index(member)] = SHOWN;
            }
        }
    }
    lay_the_background(host, about);
    let mut portrait = Sprite::EMPTY;
    for seat in 0..FATHER_COUNT {
        let father = game.father_seats.fathers[seat];
        if about.shown[father_index(i16::from(father))] == SHOWN {
            draw_portrait(game, host, about, &mut portrait, seat);
        }
        // The words depend only on the step, yet the original draws them for every seat.
        draw_word(host, about, steps.words_above[step], WORD_ABOVE_TOP);
        let below = port_height_1060_86e2(&about.page).wrapping_sub(WORD_BELOW_ABOVE_THE_BOTTOM);
        draw_word(host, about, steps.words_below[step], below);
    }
}

fn draw_the_whole_page(game: &Game, host: &mut impl Drawing, about: &AboutWindowParts) {
    lay_the_background(host, about);
    let mut portrait = Sprite::EMPTY;
    for seat in 0..FATHER_COUNT {
        draw_portrait(game, host, about, &mut portrait, seat);
    }
    tile_the_logo_box(host, about);
    let page = &about.page;
    let middle = port_width_1060_86c9(page) >> 1;
    let bottom = port_height_1060_86e2(page);
    host.draw_sprite(
        &about.pictures.logo,
        page,
        middle,
        bottom.wrapping_sub(LOGO_ABOVE_THE_BOTTOM),
    );
    host.set_text_color(COPYRIGHT_COLOR);
    host.draw_text(
        page,
        &game.fonts.small,
        COPYRIGHT,
        middle,
        bottom.wrapping_sub(COPYRIGHT_ABOVE_THE_BOTTOM),
        CENTERED,
    );
}

fn lay_the_background(host: &mut impl Drawing, about: &AboutWindowParts) {
    host.copy_to_port(
        &about.background,
        &about.page,
        &about.top_strip,
        &about.top_strip,
    );
    host.copy_to_port(
        &about.overlay,
        &about.page,
        &about.top_strip,
        &about.bottom_strip,
    );
}

fn draw_portrait(
    game: &Game,
    host: &mut impl Drawing,
    about: &AboutWindowParts,
    portrait: &mut Sprite,
    seat: usize,
) {
    let seats = &game.father_seats;
    let father = i16::from(seats.fathers[seat]);
    host.init_sprite(portrait, father.wrapping_add(FIRST_PORTRAIT));
    host.draw_sprite(portrait, &about.page, seats.lefts[seat], seats.tops[seat]);
}

fn draw_word(host: &mut impl Drawing, about: &AboutWindowParts, word: i16, y: i16) {
    let middle = port_width_1060_86c9(&about.page) >> 1;
    host.draw_sprite(
        &about.pictures.letters[letter_index(word)],
        &about.page,
        middle,
        y,
    );
}

/// Fills the box behind the logo with the tile, the box being centred across the page.
fn tile_the_logo_box(host: &mut impl Drawing, about: &AboutWindowParts) {
    let page = &about.page;
    let mut logo_box = Rect {
        left: 0,
        top: 0,
        right: sprite_width_1060_881f(&about.pictures.logo)
            .wrapping_add(LOGO_BOX_WIDER_THAN_THE_LOGO),
        bottom: sprite_height_1060_8842(&about.pictures.logo)
            .wrapping_add(LOGO_BOX_HIGHER_THAN_THE_LOGO),
    };
    let across = port_width_1060_86c9(page).wrapping_sub(rect_width_1060_8865(&logo_box)) >> 1;
    let down = port_height_1060_86e2(page).wrapping_sub(LOGO_BOX_ABOVE_THE_BOTTOM);
    logo_box = moved(&logo_box, across, down);
    host.set_clip(page, &logo_box);
    let tile_width = sprite_width_1060_881f(&about.tile);
    let tile_height = sprite_height_1060_8842(&about.tile);
    for x in steps_across(logo_box.left, logo_box.right, tile_width) {
        for y in steps_across(logo_box.top, logo_box.bottom, tile_height) {
            host.draw_sprite(&about.tile, page, x, y);
        }
    }
    host.reset_clip(page);
}

fn moved(area: &Rect, across: i16, down: i16) -> Rect {
    Rect {
        left: area.left.wrapping_add(across),
        top: area.top.wrapping_add(down),
        right: area.right.wrapping_add(across),
        bottom: area.bottom.wrapping_add(down),
    }
}

/// The places from `start` up to `end`, `step` apart.
///
/// Panics for a step that is not above nought where there is a place to step from, which
/// the original would never or only after wrapping around finish.
fn steps_across(start: i16, end: i16, step: i16) -> Vec<i16> {
    assert!(
        start >= end || step > 0,
        "{ROUTINE} would step from {start} to {end} by {step}"
    );
    let mut places = Vec::new();
    let mut place = start;
    while place < end {
        places.push(place);
        place = place.wrapping_add(step);
    }
    places
}

fn finish_the_step(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + TickClock),
    about: &mut AboutWindowParts,
) {
    let wipe = Wipe {
        area: about.whole,
        x: 0,
        y: 0,
        transparent_color: WIPE_TRANSPARENT_COLOR,
        rows_at_a_time: WIPE_ROWS_AT_A_TIME,
    };
    do_fizzle(&mut game.random, host, &about.page, &about.window, &wipe);
    game.about_step = game.about_step.wrapping_add(1);
    about.last = msget_ticks_1060_87d0(host);
}

fn step_index(step: i16) -> usize {
    usize::try_from(step)
        .ok()
        .filter(|&index| index < CREDIT_STEP_COUNT)
        .unwrap_or_else(|| panic!("{ROUTINE} has no step {step} in its tables"))
}

fn members_of(steps: &CreditSteps, group: i16) -> [i16; CREDIT_GROUP_SIZE] {
    usize::try_from(group)
        .ok()
        .and_then(|index| steps.group_members.get(index))
        .copied()
        .unwrap_or_else(|| panic!("{ROUTINE} has no group {group} of portraits"))
}

fn father_index(father: i16) -> usize {
    usize::try_from(father)
        .ok()
        .filter(|&index| index < FATHER_COUNT)
        .unwrap_or_else(|| panic!("{ROUTINE} has no portrait of father {father} to show"))
}

fn letter_index(word: i16) -> usize {
    usize::try_from(word)
        .ok()
        .filter(|&index| index < LETTER_COUNT)
        .unwrap_or_else(|| panic!("{ROUTINE} has no letter picture {word} to draw"))
}

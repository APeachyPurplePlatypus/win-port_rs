//! The colony screen's panel of its people: their portraits, the food, crosses and bells
//! they make, and how many of them back independence.

use crate::arithmetic::{max_int_1010_e632, min_int_1010_e5d0};
use crate::colony_facts::colony_rebel;
use crate::current::set_colony;
use crate::drawing::{sprite_width_1010_e60f, Port};
use crate::drawn_icons::draw_multi_icon_row;
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::icon::get_icon;
use crate::nation::{european_controls, is_played_by_human};
use crate::production_row::{add_multi_icon, reset_multi_icon};
use crate::screen_area::Rect;
use crate::screen_windows::{colony_win_update_colony, ColonyWindow, ScreenPicture};
use crate::text::{
    close_string, open_string, percent_string, say_number, space_string, terminated_text,
    TERMINATOR,
};
use crate::window_ref::Screen;
use crate::window_system::{copy_rect_to_screen_1010_e6a4, msget_text_length_1010_e2d2};

const ROUTINE: &str = "ColonyWin_DrawColonists";

/// The part of the colony screen's picture the panel covers.
const PANEL: Rect = Rect {
    left: 0,
    top: 0x110,
    right: 0xf0,
    bottom: 0x183,
};

const PORTRAITS_ACROSS: i16 = 2;
const PORTRAITS_DOWN: i16 = 0x138;
/// The row of portraits must stay narrower than this.
const PORTRAIT_ROW_LIMIT: i16 = 0xda;
const WIDEST_PORTRAIT_GAP: i8 = 2;
/// The space left before the colonists standing on the colony's square.
const SQUARE_COLONISTS_GAP: i16 = 8;
/// A portrait counted at half its width, the colonist who is not yet anything.
const HALF_WIDTH_PORTRAIT: i16 = 0x5a;
const NARROWEST_STEP: i16 = 1;
const SELECTION_HEIGHT: i16 = 0x20;
const SELECTION_COLOR: u8 = 0;
const PANEL_SHOWS_ROW: i16 = 1;

const FOOD_ROW_ACROSS: i16 = 0x12;
const FOOD_ROW_DOWN: i16 = 0x161;
const FOOD_ROW_WIDTH: i16 = 0xe4;
const FOOD_ROW_GAP: i16 = 8;
const FOOD: usize = 0;
const CROSSES: usize = 17;
const BELLS: usize = 18;
/// Food with the part that is fish marked, and food the colony is short of.
const FOOD_PICTURE: i16 = 0x4017;
const FOOD_SHORT_PICTURE: i16 = 0x8017_u16 as i16;
const CROSSES_PICTURE: i16 = 0x39;
const BELLS_PICTURE: i16 = 0x3f;

const SUPPORT_DOWN: i16 = 0x10d;
const REBEL_FLAG_ACROSS: i16 = 0xe;
const FLAG_WIDTH: i16 = 0xe;
const TORY_FLAG_ACROSS: i16 = 0xe2;
const FLAG_SHADOW_OFFSET: i16 = 2;
const FLAG_SHADOW_COLOR: u8 = 0xf;
const SUPPORT_TEXT_DOWN: i16 = 0xa;
const SUPPORT_TEXT_ALIGNMENT: i16 = 5;
const REBEL_FLAG_PICTURE: usize = 124;
const TORY_FLAG_PICTURE: usize = 125;
const WHOLE_PERCENT: i16 = 100;
const HALF_PERCENT: i16 = 50;

/// How many tories a colony may hold before its count is shown in warning colours: the
/// player's limit falls as the difficulty rises; other colonies have a high one.
const EASIEST_TORY_LIMIT: i16 = 10;
const OTHERS_TORY_LIMIT: i16 = 0x32;
const CALM_COLOR: u8 = 0xe;
const WARNING_COLOR: u8 = 4;
const DANGER_COLOR: u8 = 0xc;
const LINE_BYTES: usize = 0x50;

/// The original's `ColonyWin_DrawColonists`: draws the colony screen's panel of its
/// people over a fresh copy of the screen's picture: a portrait of each, those working
/// inside first, with the picked one boxed; a row of the food they eat and make and of
/// the crosses and bells; and, unless a scout is visiting, the shares of rebels and tories.
/// The screen's colony becomes the current one, and the gap between portraits is kept.
/// With `redraw` the panel is copied onto the window.
pub fn colony_win_draw_colonists(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    colony_screen: &ScreenPicture,
    screen: &Screen,
    window: &ColonyWindow,
    redraw: bool,
) {
    set_colony(game, window.colony);
    colony_win_update_colony(
        host,
        colony_screen,
        PANEL.left,
        PANEL.top,
        PANEL.right,
        PANEL.bottom - PANEL.top,
    );
    let port = colony_screen.window_port;
    let frame = colony_screen.shown_at;
    draw_portraits(game, host, port, frame, window);
    game.draw_labels = i16::from(game.show_icon_counts);
    fill_food_row(game);
    let food_row_across = frame.left.wrapping_add(FOOD_ROW_ACROSS);
    let food_row_down = frame.top.wrapping_add(FOOD_ROW_DOWN);
    draw_multi_icon_row(
        game,
        host,
        port,
        food_row_across,
        food_row_down,
        FOOD_ROW_WIDTH,
        FOOD_ROW_GAP,
    );
    let support = Support::of(game, window.colony);
    if game.scout_visit == 0 {
        draw_support(game, host, port, frame, &support);
    }
    game.draw_labels = 0;
    if redraw {
        let panel = Rect {
            left: frame.left,
            top: frame.top.wrapping_add(PANEL.top),
            right: frame.left.wrapping_add(PANEL.right),
            bottom: frame.top.wrapping_add(PANEL.bottom),
        };
        copy_rect_to_screen_1010_e6a4(host, port, screen, Some(&panel));
    }
}

fn population_of(game: &Game, colony: i16) -> i16 {
    let record = usize::try_from(colony)
        .ok()
        .and_then(|colony| game.colonies.get(colony))
        .unwrap_or_else(|| panic!("{ROUTINE} reads colony {colony}, outside the colony table"));
    i16::from(record.population())
}

/// How wide a person's portrait counts in the row.
fn counted_width(game: &Game, picture: i16) -> i16 {
    let width = portrait_width(game, picture);
    if picture == HALF_WIDTH_PORTRAIT {
        width / 2
    } else {
        width
    }
}

fn portrait_width(game: &Game, picture: i16) -> i16 {
    sprite_width_1010_e60f(&game.icon_sprites[picture as usize])
}

/// The widest gap, two pixels or fewer, at which the row stays narrower than its limit.
fn fitting_portrait_gap(gaps: i16, widths: i16) -> i8 {
    let mut gap = WIDEST_PORTRAIT_GAP;
    let mut tries = 0;
    while i16::from(gap).wrapping_mul(gaps).wrapping_add(widths) >= PORTRAIT_ROW_LIMIT {
        // BUG(1995) B76: the gap wraps round from -128 to 127 and never fits.
        tries += 1;
        assert!(
            tries <= u8::MAX as usize,
            "{ROUTINE} never ends: no gap fits a row of {} portraits {widths} wide",
            gaps.wrapping_add(1)
        );
        gap = gap.wrapping_sub(1);
    }
    gap
}

fn draw_portraits(
    game: &mut Game,
    drawing: &mut impl Drawing,
    port: &Port,
    frame: &Rect,
    window: &ColonyWindow,
) {
    let inside = population_of(game, window.colony);
    let people = inside.wrapping_add(game.colony_square_colonists);
    let pictures: Vec<i16> = (0..people).map(|person| get_icon(game, person)).collect();
    let widths = pictures.iter().fold(0i16, |sum, picture| {
        sum.wrapping_add(counted_width(game, *picture))
    });
    let square_gap = if game.colony_square_colonists == 0 {
        0
    } else {
        SQUARE_COLONISTS_GAP
    };
    game.portrait_gap =
        fitting_portrait_gap(people.wrapping_sub(1), widths.wrapping_add(square_gap));

    let mut across = frame.left.wrapping_add(PORTRAITS_ACROSS);
    let down = frame.top.wrapping_add(PORTRAITS_DOWN);
    let mut squeeze_owed: i16 = 0;
    for (person, picture) in (0..people).zip(pictures) {
        let width = portrait_width(game, picture);
        let middle = across.wrapping_add(width >> 1);
        drawing.draw_sprite(&game.icon_sprites[picture as usize], port, middle, down);
        if game.scout_visit == 0 {
            let selection = Rect {
                left: across,
                top: down,
                right: width.wrapping_add(across),
                bottom: down.wrapping_add(SELECTION_HEIGHT),
            };
            box_picked_person(game, drawing, port, window, person, &selection);
        }
        let mut step = counted_width(game, picture).wrapping_add(i16::from(game.portrait_gap));
        if step < NARROWEST_STEP {
            squeeze_owed = squeeze_owed.wrapping_add(NARROWEST_STEP.wrapping_sub(step));
        }
        step = max_int_1010_e632(NARROWEST_STEP, step);
        while step > NARROWEST_STEP && squeeze_owed > 0 {
            step -= 1;
            squeeze_owed -= 1;
        }
        across = across.wrapping_add(step);
        if inside.wrapping_sub(1) == person {
            across = across.wrapping_add(SQUARE_COLONISTS_GAP);
        }
    }
}

/// Boxes the colonist picked on the screen while the panel shows the people, and the one
/// picked in the panel's row.
fn box_picked_person(
    game: &Game,
    drawing: &mut impl Drawing,
    port: &Port,
    window: &ColonyWindow,
    person: i16,
    selection: &Rect,
) {
    let is_row_shown = game.panel_mode == PANEL_SHOWS_ROW;
    let is_screen_pick_shown = (!is_row_shown || game.panel_toggle != 0) && window.panel != 0;
    if game.selected_colonist == person && is_screen_pick_shown {
        drawing.set_text_color(SELECTION_COLOR);
        drawing.draw_rect(port, selection);
    }
    if game.row_colonist == person && is_row_shown {
        drawing.set_text_color(game.text_color);
        drawing.draw_rect(port, selection);
    }
}

/// The food eaten and the food left over, the part from fish marked in each, or all the
/// food made and what the colony is short of; then the crosses and the bells.
fn fill_food_row(game: &mut Game) {
    let tally = game.cash_flow;
    let fish = i16::from(game.fish_food);
    let row = &mut game.production_row;
    reset_multi_icon(row);
    if tally.deficit[FOOD] == 0 {
        let eaten = tally.consumption[FOOD];
        let fish_eaten = min_int_1010_e5d0(fish, eaten);
        let fish_left = max_int_1010_e632(0, fish.wrapping_sub(fish_eaten));
        add_multi_icon(row, FOOD_PICTURE, eaten, eaten.wrapping_sub(fish_eaten));
        let left_over = tally.production[FOOD].wrapping_sub(eaten);
        add_multi_icon(
            row,
            FOOD_PICTURE,
            left_over,
            left_over.wrapping_sub(fish_left),
        );
    } else {
        let made = tally.production[FOOD];
        add_multi_icon(row, FOOD_PICTURE, made, made.wrapping_sub(fish));
        add_multi_icon(row, FOOD_SHORT_PICTURE, tally.deficit[FOOD], 0);
    }
    if tally.production[CROSSES] != 0 {
        add_multi_icon(row, CROSSES_PICTURE, tally.production[CROSSES], 0);
    }
    if tally.production[BELLS] != 0 {
        add_multi_icon(row, BELLS_PICTURE, tally.production[BELLS], 0);
    }
}

/// How the colony's people split between rebels and tories.
struct Support {
    rebel_percent: i16,
    tory_percent: i16,
    rebels: i16,
    tories: i16,
    color: u8,
}

impl Support {
    fn of(game: &Game, colony: i16) -> Support {
        let rebel_percent = colony_rebel(game);
        let tory_percent = WHOLE_PERCENT.wrapping_sub(rebel_percent);
        let population = population_of(game, colony);
        let tories = population
            .wrapping_mul(tory_percent)
            .wrapping_add(HALF_PERCENT)
            / WHOLE_PERCENT;
        let limit = tory_limit(game, colony);
        let color = if limit.wrapping_mul(2) <= tories {
            DANGER_COLOR
        } else if tories >= limit {
            WARNING_COLOR
        } else {
            CALM_COLOR
        };
        Support {
            rebel_percent,
            tory_percent,
            rebels: population.wrapping_sub(tories),
            tories,
            color,
        }
    }
}

fn tory_limit(game: &Game, colony: i16) -> i16 {
    let owner = game.colonies[colony as usize].nation();
    if is_played_by_human(owner, &european_controls(&game.nation_texts)) {
        EASIEST_TORY_LIMIT.wrapping_sub(i16::from(game.header.difficulty()))
    } else {
        OTHERS_TORY_LIMIT
    }
}

/// "N% (M)", the share in percent and the number of people.
fn share_text(percent: i16, people: i16) -> [u8; LINE_BYTES] {
    let mut line = [TERMINATOR; LINE_BYTES];
    say_number(&mut line, percent);
    percent_string(&mut line);
    space_string(&mut line);
    open_string(&mut line);
    say_number(&mut line, people);
    close_string(&mut line);
    line
}

fn draw_flag(drawing: &mut impl Drawing, game: &Game, port: &Port, flag: usize, x: i16, y: i16) {
    let sprite = &game.icon_sprites[flag];
    drawing.draw_sprite_shape(
        sprite,
        port,
        x.wrapping_sub(FLAG_SHADOW_OFFSET),
        y.wrapping_add(FLAG_SHADOW_OFFSET),
        FLAG_SHADOW_COLOR,
    );
    drawing.draw_sprite(sprite, port, x, y);
}

/// The rebels' flag and share at the left, the tories' share and flag at the right.
fn draw_support(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    frame: &Rect,
    support: &Support,
) {
    let font = &game.fonts.report_small;
    let down = frame.top.wrapping_add(SUPPORT_DOWN);
    let text_down = down.wrapping_add(SUPPORT_TEXT_DOWN);
    if support.rebel_percent != 0 {
        let flag_across = frame.left.wrapping_add(REBEL_FLAG_ACROSS);
        draw_flag(host, game, port, REBEL_FLAG_PICTURE, flag_across, down);
        let line = share_text(support.rebel_percent, support.rebels);
        let text = terminated_text(&line, 0, ROUTINE);
        host.set_text_color(support.color);
        let text_across = flag_across.wrapping_add(FLAG_WIDTH);
        host.draw_text(
            port,
            font,
            text,
            text_across,
            text_down,
            SUPPORT_TEXT_ALIGNMENT,
        );
    }
    if support.tory_percent != 0 {
        let line = share_text(support.tory_percent, support.tories);
        let text = terminated_text(&line, 0, ROUTINE);
        let flag_across = frame.left.wrapping_add(TORY_FLAG_ACROSS);
        let text_width = msget_text_length_1010_e2d2(host, font, text);
        let text_across = flag_across
            .wrapping_sub(text_width)
            .wrapping_sub(FLAG_WIDTH);
        host.set_text_color(support.color);
        host.draw_text(
            port,
            font,
            text,
            text_across,
            text_down,
            SUPPORT_TEXT_ALIGNMENT,
        );
        draw_flag(host, game, port, TORY_FLAG_PICTURE, flag_across, down);
    }
}

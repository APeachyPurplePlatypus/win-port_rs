//! A friendly force landing beside one of the rebels' colonies in the War of Independence:
//! the intervening power's troops, or the mercenaries the rebels paid for.

use crate::arithmetic::min_int_1038_8680;
use crate::army::type_of_army;
use crate::colony::NAME_OFFSET;
use crate::control_chain::Controls;
use crate::current::set_colony;
use crate::directions::DIRECTION_COUNT;
use crate::game::{Game, FORCE_KINDS};
use crate::host::{
    CdPlayer, Drawing, Handlers, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::map_icon_slide::map_win_slide_icon;
use crate::map_planes::{continent_at, is_city, is_unit, land_region_at, terrain_is_ocean};
use crate::map_redraw::{draw_map_region, set_center};
use crate::map_searches::top_unit_in_square;
use crate::message_arguments::{popup_say, set_name_slot_1038_8775};
use crate::mini_map_highlight::MiniMapPicture;
use crate::music::set_mood;
use crate::nation_words::get_adjective;
use crate::popup_text::PopupFonts;
use crate::random::rand_range;
use crate::sighting::spot_unit;
use crate::sound::sound_play;
use crate::stack_order::relocate_stacked_units;
use crate::stack_placing::Square;
use crate::text::terminated_text;
use crate::text_dialogs::popm;
use crate::unit::{Specialty, UnitKind};
use crate::unit_chain::next_unit;
use crate::unit_creation::create_unit;
use crate::unit_removal::delete_unit;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "allied_invasion";

/// Only colonies whose status has this bit may be landed beside, and only the first of them.
const LANDING_COLONY_FLAG: u8 = 0x40;
const MOST_COLONIES_WEIGHED: usize = 10;
/// The region of the map's water a ship may land from: the open sea.
const OPEN_SEA: u8 = 1;
/// A man-of-war of the crown's beside a square rules it out, however much land is free.
const SCORE_OF_A_SQUARE: i16 = 1;
const SCORE_LOST_TO_A_ROYAL_MAN_O_WAR: i16 = 999;

const REGULARS: usize = 0;
const CAVALRY: usize = 1;
const MEN_O_WAR: usize = 2;
const ARTILLERY: usize = 3;
const TROOP_KINDS: [usize; 3] = [REGULARS, CAVALRY, ARTILLERY];
const MOST_TROOPS_A_SHIP_CARRIES: i16 = 6;
const MOST_OF_A_MOUNTED_OR_ARTILLERY_KIND: i16 = 2;

const TROOPS_MADE_OFF_THE_MAP: Square = Square { x: -2, y: -2 };
const SLIDE_FLAGS: i16 = 0xc0;
/// The squares around the colony drawn afresh as each soldier comes ashore, on each side.
const SQUARES_AROUND_REDRAWN: i16 = 2;
const SIDE_REDRAWN: i16 = 2 * SQUARES_AROUND_REDRAWN + 1;
const CURSOR_LEFT_IN_PLACE: bool = false;

const COLONY_SLOT: i16 = 0;
const ADJECTIVE_SLOT: i16 = 1;
const MOOD_OF_WAR: i16 = 3;
const SOUND_OF_THE_INTERVENTION: u16 = 0x3f;
const INTERVENTION_TEXT: &[u8] = b"INTERVENE";
const MERCENARIES_TEXT: &[u8] = b"MERCS";
const LANDING_FIGURE: i16 = 1;

/// Every host call the landing makes.
pub trait LandingHost:
    Drawing + Handlers + WindowSystem + SystemControls + TickClock + Resources + CdPlayer + SoundPlayer
{
}

impl<T> LandingHost for T where
    T: Drawing
        + Handlers
        + WindowSystem
        + SystemControls
        + TickClock
        + Resources
        + CdPlayer
        + SoundPlayer
{
}

/// What the landing draws on and with, apart from the game.
pub struct LandingWindows<'a> {
    pub report: &'a mut ReportWindowParts,
    pub mini_map: &'a MiniMapPicture<'a>,
    pub fonts: PopupFonts,
}

/// The original's `allied_invasion`: a friendly force lands beside one of the player's
/// colonies, picked at random by population among the first ten whose status has bit 0x40.
/// It lands from the square of open sea beside the colony with no man-of-war of the crown's,
/// held by nobody else's units, and with the most free land of the colony's region around
/// it. A man-of-war is made there and the landing announced; then up to a ship-load of
/// veterans slide ashore into the colony: with `mercenaries` nought, the intervening power's
/// troops, taken from its force with the man-of-war; otherwise the mercenaries offered,
/// whose man-of-war is removed once they are ashore. Making a unit that fails ends it.
pub fn allied_invasion(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    mercenaries: i16,
) {
    let is_mercenaries = mercenaries != 0;
    let player = game.header.player_nation();
    let Some(colony) = choose_colony(game, player) else {
        return;
    };
    set_colony(game, colony);
    let Some(landing) = choose_landing(game, host, controls, windows, player) else {
        return;
    };
    if !is_mercenaries {
        take_from_the_intervention_force(game, MEN_O_WAR);
    }
    let report = &mut *windows.report;
    let fonts = windows.fonts;
    let ship = create_unit(
        game,
        host,
        clock,
        controls,
        report,
        i16::from(UnitKind::MAN_O_WAR.0),
        player,
        landing.x,
        landing.y,
        fonts,
    );
    if ship < 0 {
        return;
    }
    spot_unit(&mut game.units, ship, player);
    set_center(
        game,
        host,
        controls,
        report,
        landing.x,
        landing.y,
        CURSOR_LEFT_IN_PLACE,
        fonts,
    );
    announce_the_landing(game, host, controls, windows, is_mercenaries);
    land_the_troops(
        game,
        host,
        clock,
        controls,
        windows,
        landing,
        is_mercenaries,
    );
    if is_mercenaries {
        delete_unit(game, ship);
    }
}

/// One of the player's first ten colonies with the landing flag, picked at random with
/// odds as its population; none when there is none, or when the roll passes them all,
/// which populations below nought allow.
fn choose_colony(game: &mut Game, player: i16) -> Option<i16> {
    let mut candidates = Vec::with_capacity(MOST_COLONIES_WEIGHED);
    let mut total_population: i16 = 0;
    for colony in 0..game.header.colony_count() {
        set_colony(game, colony);
        let record = &game.colonies[game.current.colony_record];
        if record.nation() != player as u8 || record.status() & LANDING_COLONY_FLAG == 0 {
            continue;
        }
        if candidates.len() < MOST_COLONIES_WEIGHED {
            let population = i16::from(record.population());
            total_population = total_population.wrapping_add(population);
            candidates.push((colony, population));
        }
    }
    if candidates.is_empty() {
        return None;
    }
    let mut roll = rand_range(&mut game.random, 1, total_population);
    candidates.into_iter().find_map(|(colony, population)| {
        roll = roll.wrapping_sub(population);
        (roll <= 0).then_some(colony)
    })
}

/// The square of open sea beside the current colony to land from: the first of those that
/// score best, or none when none scores above nought.
fn choose_landing(
    game: &mut Game,
    host: &mut impl LandingHost,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    player: i16,
) -> Option<Square> {
    let colony = current_colony_square(game);
    let region = land_region_at(game, colony.x, colony.y);
    let mut best_score = 0;
    let mut best_square = None;
    for direction in 0..DIRECTION_COUNT {
        let (x, y) = game.steps.neighbour(colony.x, colony.y, direction);
        let square = Square { x, y };
        let Some(score) = landing_score(game, host, controls, windows, square, region, player)
        else {
            continue;
        };
        if score > best_score {
            best_score = score;
            best_square = Some(square);
        }
    }
    best_square
}

/// How good a square beside the colony is to land from: one, and one more for each square
/// of free land of the colony's region beside it; none for land, water other than the open
/// sea, a square with a man-of-war of the crown's, or one held by another power's units.
fn landing_score(
    game: &mut Game,
    host: &mut impl LandingHost,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    square: Square,
    region: i16,
    player: i16,
) -> Option<i16> {
    if !terrain_is_ocean(game, square.x, square.y)
        || continent_at(game, square.x, square.y) != OPEN_SEA
    {
        return None;
    }
    let royal_men_o_war = royal_men_o_war_on(game, host, controls, windows, square);
    let score = SCORE_OF_A_SQUARE
        .wrapping_sub(royal_men_o_war.wrapping_mul(SCORE_LOST_TO_A_ROYAL_MAN_O_WAR));
    if score < 0 {
        return None;
    }
    let holder = is_unit(game, square.x, square.y);
    if holder >= 0 && holder != player {
        return None;
    }
    let free_land = (0..DIRECTION_COUNT)
        .map(|direction| game.steps.neighbour(square.x, square.y, direction))
        .filter(|&(x, y)| is_free_land_of_region(game, x, y, region))
        .count() as i16;
    Some(score.wrapping_add(free_land))
}

/// How many men-of-war are on a square, when the unit on top of it is the crown's.
fn royal_men_o_war_on(
    game: &mut Game,
    host: &mut impl LandingHost,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    square: Square,
) -> i16 {
    let top = top_unit_in_square(
        game,
        host,
        controls,
        windows.report,
        square.x,
        square.y,
        windows.fonts,
    );
    let crown = game.header.mother_country() as u8;
    if top < 0 || game.units.records[top as usize].owner_nation() != crown {
        return 0;
    }
    let mut men_o_war: i16 = 0;
    let mut unit = top;
    while unit >= 0 {
        if game.units.records[unit as usize].kind() == UnitKind::MAN_O_WAR {
            men_o_war = men_o_war.wrapping_add(1);
        }
        unit = next_unit(&game.units, unit);
    }
    men_o_war
}

fn is_free_land_of_region(game: &Game, x: i16, y: i16, region: i16) -> bool {
    !terrain_is_ocean(game, x, y) && land_region_at(game, x, y) == region && is_city(game, x, y) < 0
}

fn announce_the_landing(
    game: &mut Game,
    host: &mut impl LandingHost,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    is_mercenaries: bool,
) {
    let colony_name = current_colony_name(game);
    set_name_slot_1038_8775(&mut game.message_arguments, COLONY_SLOT, &colony_name);
    let text = if is_mercenaries {
        let adjective = get_adjective(game, game.header.mercenary_nation());
        popup_say(game, ADJECTIVE_SLOT, adjective);
        MERCENARIES_TEXT
    } else {
        set_mood(game, MOOD_OF_WAR);
        let adjective = get_adjective(game, game.header.intervention_nation());
        popup_say(game, ADJECTIVE_SLOT, adjective);
        sound_play(game, host, SOUND_OF_THE_INTERVENTION);
        INTERVENTION_TEXT
    };
    popm(
        game,
        host,
        controls,
        windows.report,
        text,
        LANDING_FIGURE,
        windows.fonts,
    );
}

/// Brings each kind of troop ashore in turn: regulars, cavalry, then artillery.
fn land_the_troops(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    landing: Square,
    is_mercenaries: bool,
) {
    let player = game.header.player_nation();
    let ship_load = ship_load(game.header.intervention_forces());
    for kind in TROOP_KINDS {
        let count = if is_mercenaries {
            game.mercenaries_offered[kind]
        } else {
            min_int_1038_8680(game.header.intervention_forces()[kind], ship_load[kind])
        };
        let unit_kind = type_of_army(game, kind as i16, player);
        for _ in 0..count {
            let soldier = create_unit(
                game,
                host,
                clock,
                controls,
                windows.report,
                i16::from(unit_kind.0),
                player,
                TROOPS_MADE_OFF_THE_MAP.x,
                TROOPS_MADE_OFF_THE_MAP.y,
                windows.fonts,
            );
            if soldier < 0 {
                return;
            }
            bring_ashore(game, host, controls, windows, soldier, landing, player);
            if !is_mercenaries {
                take_from_the_intervention_force(game, kind);
            }
        }
    }
}

/// How many of each kind one ship carries: up to two cavalry and two artillery, as the
/// intervention force has them, and regulars for the rest of the six places.
fn ship_load(force: [i16; FORCE_KINDS]) -> [i16; FORCE_KINDS] {
    let mut load = [0; FORCE_KINDS];
    load[CAVALRY] = min_int_1038_8680(force[CAVALRY], MOST_OF_A_MOUNTED_OR_ARTILLERY_KIND);
    load[ARTILLERY] = min_int_1038_8680(force[ARTILLERY], MOST_OF_A_MOUNTED_OR_ARTILLERY_KIND);
    load[REGULARS] =
        MOST_TROOPS_A_SHIP_CARRIES.wrapping_sub(load[ARTILLERY].wrapping_add(load[CAVALRY]));
    load
}

/// A soldier made a veteran, seen by the player, slid from the landing square into the
/// colony and put there, and the colony's surroundings drawn afresh.
fn bring_ashore(
    game: &mut Game,
    host: &mut impl LandingHost,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    soldier: i16,
    landing: Square,
    player: i16,
) {
    game.units.records[soldier as usize].set_specialty(Specialty::SOLDIER);
    spot_unit(&mut game.units, soldier, player);
    let colony = current_colony_square(game);
    map_win_slide_icon(
        game,
        host,
        controls,
        windows.report,
        windows.mini_map,
        soldier,
        SLIDE_FLAGS,
        (landing.x, landing.y),
        (colony.x, colony.y),
        windows.fonts,
    );
    let colony = current_colony_square(game);
    relocate_stacked_units(
        game,
        host,
        controls,
        windows.report,
        soldier,
        colony,
        windows.fonts,
    );
    let colony = current_colony_square(game);
    draw_map_region(
        game,
        host,
        controls,
        windows.report,
        windows.mini_map,
        colony.x.wrapping_sub(SQUARES_AROUND_REDRAWN),
        colony.y.wrapping_sub(SQUARES_AROUND_REDRAWN),
        SIDE_REDRAWN,
        SIDE_REDRAWN,
        true,
        windows.fonts,
    );
}

fn take_from_the_intervention_force(game: &mut Game, kind: usize) {
    let mut force = game.header.intervention_forces();
    force[kind] = force[kind].wrapping_sub(1);
    game.header.set_intervention_forces(force);
}

fn current_colony_square(game: &Game) -> Square {
    let record = &game.colonies[game.current.colony_record];
    Square {
        x: i16::from(record.x()),
        y: i16::from(record.y()),
    }
}

fn current_colony_name(game: &Game) -> Vec<u8> {
    let record = &game.colonies[game.current.colony_record];
    terminated_text(&record.0, NAME_OFFSET, ROUTINE).to_vec()
}

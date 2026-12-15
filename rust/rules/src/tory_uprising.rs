//! The Tory uprising: the loyalists of a rebel colony rising around it as the crown's
//! soldiers.

use crate::colony::NAME_OFFSET;
use crate::colony_facts::colony_rebel;
use crate::control_chain::Controls;
use crate::current::set_colony;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Handlers, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};

use crate::map_planes::{is_city, is_unit, terrain_is_ocean};
use crate::map_redraw::force_map;
use crate::map_searches::top_unit_in_square;
use crate::message_arguments::set_name_slot_1038_8775;
use crate::popup_text::PopupFonts;
use crate::random::rand_range;
use crate::text::terminated_text;
use crate::text_dialogs::popm;
use crate::unit::{Specialty, UnitKind};
use crate::unit_chain::next_unit;
use crate::unit_creation::create_unit;
use crate::unit_type::{unit_type_byte, ATTACK_OFFSET};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "tory_unrest";

type Square = (i16, i16);

const FULL_SUPPORT_PERCENT: i16 = 100;
/// Each Tory counts twice towards the uprising.
const TORY_WEIGHT: i16 = 2;
/// The score of a colony whose Tories cannot rise: the crown's units stand beside it, or no
/// square beside it is free.
const CANNOT_RISE: i16 = -1;
const DIRECTION_COUNT: usize = 8;
/// A loyalist landed on an odd count may be a veteran, and on a count divisible by three
/// a dragoon.
const VETERAN_COUNT_DIVISOR: i16 = 2;
const DRAGOON_COUNT_DIVISOR: i16 = 3;

const COLONY_SLOT: i16 = 0;
const UPRISING_TEXT: &[u8] = b"TORYUPRISING";
const UPRISING_FIGURE: i16 = 1;

/// The original's `tory_unrest`: unless a roll of the level of difficulty fails, the
/// Tories rise in the colony of `nation` that scores best: its population weighed by twice
/// its share of Tories, plus the level, less the attack of every unit in it; a colony with
/// the crown's units beside it or no free square beside it cannot rise, nor one where they
/// have risen before. The crown's soldiers are landed on the free squares around it, some
/// of them veterans and some dragoons, and the uprising is announced.
#[allow(clippy::too_many_arguments)]
pub fn tory_unrest(
    game: &mut Game,
    host: &mut (impl Drawing
              + Handlers
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    nation: i16,
    fonts: PopupFonts,
) {
    let odds = i16::from(game.header.difficulty()).wrapping_add(1);
    if rand_range(&mut game.random, 0, odds) == 0 {
        return;
    }
    let Some(choice) = choose_colony(game, host, controls, report, nation, odds, fonts) else {
        return;
    };
    set_colony(game, choice.colony);
    set_tories_risen(game, true);
    let landing = Landing {
        count: choice.loyalist_count,
        odds,
    };
    let has_landed_any = land_loyalists(game, host, clock, controls, report, landing, fonts);
    if !has_landed_any {
        set_tories_risen(game, false);
        return;
    }
    announce_uprising(game, host, controls, report, fonts);
}

/// The colony where the Tories rise, and how many loyalists land around it.
struct Choice {
    colony: i16,
    loyalist_count: i16,
}

/// The colony of `nation` with the best score above nought, among those where the Tories
/// have not risen before.
#[allow(clippy::too_many_arguments)]
fn choose_colony(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    nation: i16,
    odds: i16,
    fonts: PopupFonts,
) -> Option<Choice> {
    let mut best_score = 0;
    let mut best_colony = None;
    let mut last_score = 0;
    for colony in 0..game.header.colony_count() {
        set_colony(game, colony);
        let record = &game.colonies[game.current.colony_record];
        if record.nation() != nation as u8 || record.have_tories_risen() {
            continue;
        }
        let score = score_colony(game, host, controls, report, odds, fonts);
        last_score = score;
        if score > best_score {
            best_score = score;
            best_colony = Some(colony);
        }
    }
    best_colony.map(|colony| Choice {
        colony,
        // BUG(1995) B127: the loyalists landed are the last colony's score, not the chosen
        // colony's.
        loyalist_count: last_score,
    })
}

/// The current colony's score: its population weighed by twice its share of Tories, plus
/// the odds, less the attack of each unit on its square; or [`CANNOT_RISE`].
fn score_colony(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    odds: i16,
    fonts: PopupFonts,
) -> i16 {
    let tories = FULL_SUPPORT_PERCENT
        .wrapping_sub(colony_rebel(game))
        .wrapping_mul(TORY_WEIGHT);
    let population = i16::from(game.colonies[game.current.colony_record].population());
    let mut score = population.wrapping_mul(tories) / FULL_SUPPORT_PERCENT;
    score = score.wrapping_add(odds);
    let (x, y) = current_colony_square(game);
    let mut unit_index = top_unit_in_square(game, host, controls, report, x, y, fonts);
    while unit_index >= 0 {
        let kind = game.units.records[unit_index as usize].kind();
        let attack = unit_type_byte(&game.unit_types, kind, ATTACK_OFFSET, ROUTINE);
        score = score.wrapping_sub(i16::from(attack));
        unit_index = next_unit(&game.units, unit_index);
    }
    let mut free_squares = 0;
    for direction in 0..DIRECTION_COUNT {
        let (x, y) = neighbour(game, direction);
        if terrain_is_ocean(game, x, y) || is_city(game, x, y) >= 0 {
            continue;
        }
        let top = top_unit_in_square(game, host, controls, report, x, y, fonts);
        if top < 0 {
            free_squares += 1;
            continue;
        }
        let holder = game.units.records[top as usize].owner_nation();
        if holder == game.header.mother_country() as u8 {
            score = CANNOT_RISE;
        }
    }
    if free_squares == 0 {
        score = CANNOT_RISE;
    }
    score
}

/// How many loyalists are still to land, and the odds of the level of difficulty that
/// each is a veteran or a dragoon.
struct Landing {
    count: i16,
    odds: i16,
}

/// Lands the crown's soldiers on the squares around the current colony that are land, hold
/// no colony or settlement and no units but the crown's, a round of the eight at a time,
/// each attempt counting one off, until the count runs out or a round lands none. Gives
/// whether any landed.
#[allow(clippy::too_many_arguments)]
fn land_loyalists(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    mut landing: Landing,
    fonts: PopupFonts,
) -> bool {
    let crown = game.header.mother_country();
    let mut has_landed_any = false;
    while landing.count > 0 {
        let mut has_landed = false;
        for direction in 0..DIRECTION_COUNT {
            if landing.count <= 0 {
                break;
            }
            let (x, y) = neighbour(game, direction);
            if terrain_is_ocean(game, x, y) || is_city(game, x, y) >= 0 {
                continue;
            }
            let holder = is_unit(game, x, y);
            if holder >= 0 && holder != i16::from(crown as i8) {
                continue;
            }
            let soldiers = i16::from(UnitKind::SOLDIERS.0);
            let unit = create_unit(
                game, host, clock, controls, report, soldiers, crown, x, y, fonts,
            );
            if unit >= 0 {
                has_landed = true;
                has_landed_any = true;
                equip_loyalist(game, unit, &landing);
            }
            landing.count = landing.count.wrapping_sub(1);
        }
        if !has_landed {
            landing.count = 0;
        }
    }
    has_landed_any
}

/// Makes the loyalist a veteran on an odd count and a dragoon on a count divisible by
/// three, each if its roll of the odds does not fail.
fn equip_loyalist(game: &mut Game, unit: i16, landing: &Landing) {
    let is_veteran = landing.count % VETERAN_COUNT_DIVISOR != 0
        && rand_range(&mut game.random, 0, landing.odds) != 0;
    if is_veteran {
        game.units.records[unit as usize].set_specialty(Specialty::SOLDIER);
    }
    let is_dragoon = landing.count % DRAGOON_COUNT_DIVISOR == 0
        && rand_range(&mut game.random, 0, landing.odds) != 0;
    if is_dragoon {
        game.units.records[unit as usize].set_kind(UnitKind::DRAGOONS);
    }
}

fn announce_uprising(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let (x, y) = current_colony_square(game);
    force_map(game, host, controls, report, x, y, fonts);
    let record = &game.colonies[game.current.colony_record];
    let colony_name = terminated_text(&record.0, NAME_OFFSET, ROUTINE).to_vec();
    set_name_slot_1038_8775(&mut game.message_arguments, COLONY_SLOT, &colony_name);
    popm(
        game,
        host,
        controls,
        report,
        UPRISING_TEXT,
        UPRISING_FIGURE,
        fonts,
    );
}

fn set_tories_risen(game: &mut Game, have_risen: bool) {
    game.colonies[game.current.colony_record].set_tories_risen(have_risen);
}

fn current_colony_square(game: &Game) -> Square {
    let record = &game.colonies[game.current.colony_record];
    (i16::from(record.x()), i16::from(record.y()))
}

/// The square beside the current colony in a direction.
fn neighbour(game: &Game, direction: usize) -> Square {
    let (x, y) = current_colony_square(game);
    let steps = &game.steps;
    (
        x.wrapping_add(i16::from(steps.column_steps[direction])),
        y.wrapping_add(i16::from(steps.row_steps[direction])),
    )
}

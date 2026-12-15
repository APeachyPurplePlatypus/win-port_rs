//! The War of Spanish Succession: the weakest rival power leaves the game and another takes
//! over everything it had in the New World.

use crate::arithmetic::sort_16x16;
use crate::control_chain::Controls;
use crate::current::{set_colony, set_village};
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::intervention::play_the_mood_of_war;
use crate::map::on_map;
use crate::map_planes::owner_set;
use crate::map_redraw::draw_map;
use crate::message_arguments::{popup_say, set_name_slot_1038_8775};
use crate::named_lines::popup_country;
use crate::nation::{NationControl, EUROPEAN_NATION_COUNT};
use crate::nation_census::collect_stats;
use crate::nation_words::get_name;
use crate::popup_text::PopupFonts;
use crate::text::terminated_text;
use crate::text_dialogs::popm;
use crate::unit_removal::delete_unit;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "conquest";

const SUCCESSION_TEXT: &[u8] = b"SUCCESSION";
const SUCCESSION_FIGURE: i16 = 2;

const LOSER_COUNTRY_SLOT: i16 = 0;
const LOSER_COUNTRY_NAME_SLOT: i16 = 1;
const WINNER_NAME_SLOT: i16 = 2;
const LOSER_NAME_SLOT: i16 = 3;
const CAPITAL_KEPT: i16 = 1;

const COLONY_WEIGHT: i16 = 2;
const SHIP_WEIGHT: i16 = 3;

/// A square's site byte has one bit per European power, from this bit up.
const FIRST_POWER_SITE_BIT: u8 = 0x10;
const OWNER_SHIFT: u32 = 4;
const LOW_NIBBLE: u8 = 0x0f;
const MISSION_NATION_MASK: u8 = 0x0f;

/// The two powers of the succession.
#[derive(Clone, Copy)]
struct Succession {
    loser: i16,
    winner: i16,
}

/// The original's `conquest`: the War of Spanish Succession. The powers are ranked by
/// colonists, colonies and ships; the weakest one that is not the player leaves the game,
/// and the weakest computer power left takes its squares, its units in the New World, its
/// colonies and its missions. Its units in Europe or at sea to it are removed. The loser's
/// number is kept as the mother country's.
pub fn conquest(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let succession = choose_succession(game);
    play_the_mood_of_war(game, host);
    announce_succession(game, host, controls, report, succession, fonts);
    hand_over_squares(game, succession);
    hand_over_units(game, succession);
    hand_over_colonies(game, succession);
    hand_over_missions(game, succession);
    collect_stats(game, host, controls, report, succession.loser, fonts);
    collect_stats(game, host, controls, report, succession.winner, fonts);
    game.nation_texts[succession.loser as usize].set_control(NationControl::DEFEATED);
    game.header.set_mother_country(succession.loser);
    draw_map(game, host, controls, report, true, fonts);
}

/// The loser is the weakest power that is not the player; the winner the weakest one left
/// that no person plays. Powers are compared by the low byte of the player's nation.
fn choose_succession(game: &Game) -> Succession {
    let powers_weakest_first = powers_weakest_first(game);
    let player = game.header.player_nation() as u8;
    let loser = *powers_weakest_first
        .iter()
        .find(|&&power| power as u8 != player)
        .expect("four powers hold one that is not the player");
    let winner = powers_weakest_first
        .iter()
        .copied()
        .find(|&power| power != loser && !is_human(game, power))
        .unwrap_or_else(|| {
            panic!("{ROUTINE} finds no power left for a computer player to take over")
        });
    Succession { loser, winner }
}

pub(crate) fn powers_weakest_first(game: &Game) -> [i16; EUROPEAN_NATION_COUNT as usize] {
    let standings = &game.standings;
    let mut powers = [0, 1, 2, 3];
    let mut strengths = powers.map(|power| {
        let power = power as usize;
        i16::from(standings.populations[power])
            + i16::from(standings.colony_counts[power]) * COLONY_WEIGHT
            + i16::from(standings.ship_counts[power]) * SHIP_WEIGHT
    });
    sort_16x16(
        i16::from(EUROPEAN_NATION_COUNT),
        &mut powers,
        &mut strengths,
    );
    powers
}

fn is_human(game: &Game, power: i16) -> bool {
    game.nation_texts[power as usize].control() == NationControl::HUMAN
}

fn announce_succession(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    succession: Succession,
    fonts: PopupFonts,
) {
    popup_country(game, LOSER_COUNTRY_SLOT, CAPITAL_KEPT, succession.loser);
    let loser_country = terminated_text(
        game.nation_texts[succession.loser as usize].country(),
        0,
        ROUTINE,
    )
    .to_vec();
    set_name_slot_1038_8775(
        &mut game.message_arguments,
        LOSER_COUNTRY_NAME_SLOT,
        &loser_country,
    );
    let winner_name = get_name(game, succession.winner);
    popup_say(game, WINNER_NAME_SLOT, winner_name);
    let loser_name = get_name(game, succession.loser);
    popup_say(game, LOSER_NAME_SLOT, loser_name);
    popm(
        game,
        host,
        controls,
        report,
        SUCCESSION_TEXT,
        SUCCESSION_FIGURE,
        fonts,
    );
}

/// Squares where the loser has been gain the winner's bit, and squares the loser holds
/// become the winner's.
fn hand_over_squares(game: &mut Game, succession: Succession) {
    let square_count = square_count(game);
    let loser_bit = FIRST_POWER_SITE_BIT << succession.loser;
    let winner_bit = FIRST_POWER_SITE_BIT << succession.winner;
    let winner_owner = (succession.winner as u8) << OWNER_SHIFT;
    for site in &mut game.map.sites[..square_count] {
        if *site & loser_bit != 0 {
            *site |= winner_bit;
        }
    }
    for continent in &mut game.map.continents[..square_count] {
        if i16::from(*continent >> OWNER_SHIFT) == succession.loser {
            *continent = (*continent & LOW_NIBBLE) | winner_owner;
        }
    }
}

fn square_count(game: &Game) -> usize {
    let size = game.map_size;
    if size.width <= 0 || size.height <= 0 {
        return 0;
    }
    let square_count = size.width as usize * size.height as usize;
    let plane_bytes = game.map.sites.len().min(game.map.continents.len());
    assert!(
        square_count <= plane_bytes,
        "{ROUTINE} walks {square_count} squares of map planes that hold {plane_bytes}"
    );
    square_count
}

/// The loser's units on the map become the winner's, losing every flag but the owner; the
/// rest of its units are removed.
fn hand_over_units(game: &mut Game, succession: Succession) {
    for unit_index in (0..game.header.unit_count()).rev() {
        let unit = game.units.records[unit_index as usize];
        if unit.owner_nation() != succession.loser as u8 {
            continue;
        }
        let (x, y) = (i16::from(unit.x()), i16::from(unit.y()));
        if !on_map(game.map_size, x, y) {
            delete_unit(game, unit_index);
            continue;
        }
        game.units.records[unit_index as usize].set_owner_and_flags(succession.winner as u8);
        owner_set(game, x, y, succession.winner);
    }
}

/// The loser's colonies become the winner's, and lose their liberty bells.
fn hand_over_colonies(game: &mut Game, succession: Succession) {
    for colony in (0..game.header.colony_count()).rev() {
        set_colony(game, colony);
        let record = &mut game.colonies[game.current.colony_record];
        if record.nation() != succession.loser as u8 {
            continue;
        }
        record.set_nation(succession.winner as u8);
        record.set_bells(0);
        let (x, y) = (i16::from(record.x()), i16::from(record.y()));
        owner_set(game, x, y, succession.winner);
    }
}

/// The loser's missions become the winner's, keeping what the high nibble says of them.
fn hand_over_missions(game: &mut Game, succession: Succession) {
    for settlement in 0..game.header.settlement_count() {
        set_village(game, settlement);
        let record = &mut game.settlements[game.current.settlement_record];
        let mission = record.mission() as u8;
        if i16::from(mission & MISSION_NATION_MASK) != succession.loser {
            continue;
        }
        record.set_mission(((mission & !MISSION_NATION_MASK) | succession.winner as u8) as i8);
    }
}

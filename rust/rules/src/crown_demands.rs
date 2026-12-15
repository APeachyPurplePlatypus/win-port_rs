//! The crown's occasional changes of a power's tax, each given a reason: a victory, a royal
//! wedding, a war or an act of Parliament.

use crate::arithmetic::{max_ptr_1048_efef, min_int_1048_db44};
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::message_arguments::{popup_say, set_name_slot_1048_de36};
use crate::nation::{
    is_played_by_a_person, leader_name, Nation, EUROPEAN_NATION_COUNT, LAST_TAX_CHANGE_OFFSET,
    TAX_OFFSET,
};
use crate::popup_text::PopupFonts;
use crate::random::rand_range;
use crate::record::{field_position, table_byte, write_table_i16};
use crate::screen_titles::word_of;
use crate::tax_raising::raise_taxes;
use crate::text::terminated_text;
use crate::text_reader::text_search;
use crate::treasury::check_gold;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "europe_new_taxes";

const FIRST_TURN_OF_DEMANDS: i16 = 30;
/// The turns between demands early in the game.
const LONGEST_PERIOD: i16 = 18;
/// The period is this much shorter after each of the years below.
const PERIOD_SHORTENING: i16 = 3;
const YEARS_THAT_SHORTEN_THE_PERIOD: [i16; 3] = [1600, 1700, 1750];
/// At this level of difficulty a person is asked as often as the computer; each level
/// above it shortens the period by two turns, each level below lengthens it.
const LEVEL_OF_THE_COMPUTERS_PERIOD: i16 = 2;
const TURNS_PER_LEVEL: i16 = 2;
/// Above this tax the crown asks for no more.
const HIGHEST_TAX_RAISED: i16 = 85;

const HIGHEST_ROLL: i16 = 1000;
const SCORE_LOST_PER_POINT_OF_TAX: i16 = 5;
const GOLD_PER_POINT: i32 = 100;
const TURNS_PER_POINT: i16 = 30;
const POINTS_PER_PERCENT_OF_REBELS: i16 = 10;

/// The highest score of each reason, the stamp act taking every score above them.
const HIGHEST_VICTORY_SCORE: i16 = 99;
const HIGHEST_WEDDING_SCORE: i16 = 649;
const HIGHEST_WAR_SCORE: i16 = 949;
const HIGHEST_NAVAL_ACT_SCORE: i16 = 1099;
/// After this many weddings the king marries no more.
const LAST_WEDDING: i8 = 30;
const FIRST_WEDDING: i16 = 1;

const VICTORY_CUTS: (i16, i16) = (2, 5);
const WEDDING_RAISE: i16 = 1;
const WAR_RAISE: i16 = 2;
const NAVAL_ACT_RAISES: (i16, i16) = (3, 4);
const STAMP_ACT_RAISES: (i16, i16) = (5, 8);
const COUNTRIES_AT_WAR: (i16, i16) = (1, 8);

const VICTORY_TEXT: &[u8] = b"KINGVICTORY";
const WEDDING_TEXT: &[u8] = b"KINGWIFE";
const WAR_TEXT: &[u8] = b"KINGWAR";
const NAVAL_ACT_TEXT: &[u8] = b"KINGNAVACT";
const STAMP_ACT_TEXT: &[u8] = b"KINGSTAMPACT";
const COUNTRY_NAMES: &[u8] = b"COUNTRIES";
const ORDINAL_NUMBERS: &[u8] = b"ORDINAL";

const DIFFICULTY_SLOT: i16 = 0;
const LEADER_SLOT: i16 = 1;
const REASON_SLOT: i16 = 2;

const NO_DEMAND: i16 = 0;
const DEMAND_MADE: i16 = 1;

/// A change of tax and the text that gives its reason.
struct Demand {
    text: &'static [u8],
    change: i16,
}

/// The original's `europe_new_taxes`: every so many turns, the period shortening as the
/// years pass and with the level of difficulty for a person, changes the current power's
/// tax for a reason chosen by a score, and gives 1; gives 0 where no change is made. A
/// power with no colony, a game before its thirtieth turn and a tax above 85 are left be.
///
/// The score is a roll of 1 to 1000, less five for each point of tax, more for the power's
/// colonists, its gold, the turns played and the rebels among its colonists. The lowest
/// scores bring a victory and a cut, the highest an act of Parliament and the largest raise.
pub fn europe_new_taxes(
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
) -> i16 {
    let nation = current_power(game);
    if !is_demand_due(game, nation) {
        return NO_DEMAND;
    }
    let score = demand_score(game, nation);
    name_the_level_and_the_leader(game);
    let Some(demand) = choose_demand(game, host, score, nation) else {
        return NO_DEMAND;
    };
    let position = field_position::<Nation>(game.current.nation, LAST_TAX_CHANGE_OFFSET);
    write_table_i16(&mut game.nations, position, demand.change, ROUTINE);
    raise_taxes(
        game,
        host,
        controls,
        report,
        demand.text,
        demand.change,
        fonts,
    );
    DEMAND_MADE
}

/// The current power, as an index into the tables kept for the four European powers.
///
/// Panics for any other nation: the original would read beyond those tables, and no game
/// has been shown to ask it to.
fn current_power(game: &Game) -> usize {
    let nation = game.current.nation;
    usize::try_from(nation)
        .ok()
        .filter(|power| *power < usize::from(EUROPEAN_NATION_COUNT))
        .unwrap_or_else(|| panic!("{ROUTINE} reads the colony count of nation {nation}"))
}

fn is_demand_due(game: &Game, nation: usize) -> bool {
    let turn = game.header.turn_counter();
    game.standings.colony_counts[nation] != 0
        && turn >= FIRST_TURN_OF_DEMANDS
        && turn.wrapping_rem(demand_period(game)) == 0
        && i16::from(current_tax(game)) <= HIGHEST_TAX_RAISED
}

/// The turns between demands.
///
/// Panics where the level of difficulty brings the period to nought: the original would
/// stop at a division by nought, and the game's levels never do.
fn demand_period(game: &Game) -> i16 {
    let year = game.header.year();
    let years_passed = YEARS_THAT_SHORTEN_THE_PERIOD
        .iter()
        .filter(|shortening_year| year > **shortening_year)
        .count() as i16;
    let period = LONGEST_PERIOD - years_passed * PERIOD_SHORTENING;
    let levels_above_the_computers =
        if is_played_by_a_person(&game.nation_texts, game.current.nation, ROUTINE) {
            i16::from(game.header.difficulty()).wrapping_sub(LEVEL_OF_THE_COMPUTERS_PERIOD)
        } else {
            0
        };
    let period = period.wrapping_sub(levels_above_the_computers.wrapping_mul(TURNS_PER_LEVEL));
    assert!(
        period != 0,
        "{ROUTINE} divides the turn by a period of nought at level {}",
        game.header.difficulty()
    );
    period
}

fn current_tax(game: &Game) -> i8 {
    let position = field_position::<Nation>(game.current.nation, TAX_OFFSET);
    table_byte(&game.nations, position, ROUTINE) as i8
}

fn demand_score(game: &mut Game, nation: usize) -> i16 {
    let roll = rand_range(&mut game.random, 1, HIGHEST_ROLL);
    let tax = i16::from(current_tax(game));
    let gold_points = (check_gold(&game.nations, game.current.nation) / GOLD_PER_POINT) as i16;
    roll.wrapping_sub(tax.wrapping_mul(SCORE_LOST_PER_POINT_OF_TAX))
        .wrapping_add(i16::from(game.standings.populations[nation]))
        .wrapping_add(gold_points)
        .wrapping_add(game.header.turn_counter() / TURNS_PER_POINT)
        .wrapping_add(
            game.header
                .rebel_sentiment()
                .wrapping_mul(POINTS_PER_PERCENT_OF_REBELS),
        )
}

fn name_the_level_and_the_leader(game: &mut Game) {
    let difficulty = i16::from(game.header.difficulty());
    let difficulty_word = word_of(&game.difficulty_words, difficulty, ROUTINE);
    popup_say(game, DIFFICULTY_SLOT, difficulty_word);
    let leader = leader_name(&game.nation_texts, game.current.nation, ROUTINE);
    set_name_slot_1048_de36(&mut game.message_arguments, LEADER_SLOT, &leader);
}

/// The demand the score brings, with its reason named for the message; none where a
/// victory would cut a tax that is already nought.
fn choose_demand(
    game: &mut Game,
    host: &mut impl Resources,
    score: i16,
    nation: usize,
) -> Option<Demand> {
    if score <= HIGHEST_VICTORY_SCORE {
        return celebrate_a_victory(game, host);
    }
    if score <= HIGHEST_WEDDING_SCORE && game.header.kings_marriages() < LAST_WEDDING {
        return Some(celebrate_a_wedding(game, host));
    }
    if score <= HIGHEST_WAR_SCORE {
        return Some(go_to_war(game, host));
    }
    if score <= HIGHEST_NAVAL_ACT_SCORE {
        let (fewest, most) = NAVAL_ACT_RAISES;
        let change = rand_range(&mut game.random, fewest, most);
        return Some(Demand {
            text: NAVAL_ACT_TEXT,
            change,
        });
    }
    let (fewest, most) = STAMP_ACT_RAISES;
    let change = rand_range(&mut game.random, fewest, most);
    let country = terminated_text(game.nation_texts[nation].country(), 0, ROUTINE).to_vec();
    set_name_slot_1048_de36(&mut game.message_arguments, REASON_SLOT, &country);
    Some(Demand {
        text: STAMP_ACT_TEXT,
        change,
    })
}

/// A cut for the victory over the country the king last went to war with, no larger than
/// the tax.
fn celebrate_a_victory(game: &mut Game, host: &mut impl Resources) -> Option<Demand> {
    let (fewest, most) = VICTORY_CUTS;
    let cut = rand_range(&mut game.random, fewest, most);
    let cut = min_int_1048_db44(cut, i16::from(current_tax(game)));
    if cut <= 0 {
        return None;
    }
    let enemy = i16::from(game.header.kings_enemy());
    name_a_line_of(game, host, COUNTRY_NAMES, enemy);
    Some(Demand {
        text: VICTORY_TEXT,
        change: cut.wrapping_neg(),
    })
}

/// A raise for the king's next wedding, named by its ordinal number. However few weddings
/// the count holds, the next is at least the first.
fn celebrate_a_wedding(game: &mut Game, host: &mut impl Resources) -> Demand {
    let next_wedding = i16::from(game.header.kings_marriages()) + 1;
    let wedding = *max_ptr_1048_efef(&FIRST_WEDDING, &next_wedding);
    game.header.set_kings_marriages(wedding as i8);
    name_a_line_of(game, host, ORDINAL_NUMBERS, wedding);
    Demand {
        text: WEDDING_TEXT,
        change: WEDDING_RAISE,
    }
}

/// A raise for a war with a country other than the one the king last fought.
fn go_to_war(game: &mut Game, host: &mut impl Resources) -> Demand {
    let last_enemy = i16::from(game.header.kings_enemy());
    let (first, last) = COUNTRIES_AT_WAR;
    let enemy = loop {
        let country = rand_range(&mut game.random, first, last);
        if country != last_enemy {
            break country;
        }
    };
    game.header.set_kings_enemy(enemy as i8);
    name_a_line_of(game, host, COUNTRY_NAMES, enemy);
    Demand {
        text: WAR_TEXT,
        change: WAR_RAISE,
    }
}

/// Names the reason after line `number` of a text, counted from 1. Below 1 no line is read
/// and the reason is whatever line was read last.
fn name_a_line_of(game: &mut Game, host: &mut impl Resources, text: &[u8], number: i16) {
    text_search(
        &mut game.text_reader,
        host,
        Some(text),
        number.wrapping_sub(1),
    );
    let line = terminated_text(&game.text_reader.line, 0, ROUTINE).to_vec();
    set_name_slot_1048_de36(&mut game.message_arguments, REASON_SLOT, &line);
}

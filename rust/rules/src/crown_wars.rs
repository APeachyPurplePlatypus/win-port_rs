//! The crown's declaration of war on a European power at peace with a person's power, with
//! a gift of gold and soldiers for it.

use crate::arithmetic::min_int_1048_db44;
use crate::control_chain::Controls;
use crate::diplomacy::{get_treaty, treaty_off, treaty_on};
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::message_arguments::{popup_say, set_name_slot_1048_de36, set_text_arg_i_1048_db6a};
use crate::nation::{
    has_father, is_played_by_a_person, leader_name, Nation, EUROPEAN_NATION_COUNT, FLAGS_OFFSET,
    GOLD_OFFSET, INDEPENDENT_FLAG,
};
use crate::nation_words::get_adjective;
use crate::popup_text::PopupFonts;
use crate::random::{rand_range, random_activate};
use crate::record::{field_position, table_byte, table_i32, write_table_i32};
use crate::screen_titles::word_of;
use crate::text_dialogs::popk;
use crate::unit::{Specialty, UnitKind};
use crate::unit_creation::create_unit;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "europe_new_wars";

/// A power with Benjamin Franklin is never drawn into the crown's wars.
const BENJAMIN_FRANKLIN: i16 = 19;
/// The crown starts no war before the level of difficulty, raised by two, times the turn
/// reaches this.
const FIRST_WAR_MEASURE: i16 = 800;
const LEVELS_ADDED_TO_THE_MEASURE: i16 = 2;

const PEACE_TERM: i16 = 0x40;
/// A treaty term whose meaning is not established.
const DEALINGS_TERM: i16 = 0x20;
const WAR_TERM: i16 = 0x10;

/// The chance of war is a roll from nought to this, less a share for each power at peace,
/// that must not pass the level of difficulty.
const HIGHEST_ROLL_WITHOUT_PEACE: i16 = 80;
const ROLL_LOST_PER_POWER_AT_PEACE: i16 = 20;
const HIGHEST_POWER_DRAWN: i16 = 3;

const GIFT_GOLD_PER_LEVEL: i16 = 100;
const LEAST_GIFT_GOLD: i16 = 100;
/// The enemy's lead in strength adds this much gold for each point.
const GOLD_PER_POINT_OF_LEAD: i16 = 25;
/// And a soldier for each this many points, shifted out.
const POINTS_OF_LEAD_PER_SOLDIER_SHIFT: u32 = 3;
/// The gift is no more than this many soldiers less the level of difficulty.
const MOST_SOLDIERS_AT_THE_EASIEST: i16 = 6;
/// Nor more than this many levels, less the level of difficulty, of the gold below.
const LEVELS_ABOVE_THE_HARDEST: i16 = 5;
const MOST_GOLD_PER_LEVEL: i16 = 500;

/// Units the crown gives a power are made at a square this far before the power's number,
/// off the map, where the game keeps units in Europe.
const EUROPE_SQUARE_BEFORE_THE_POWER: i16 = 20;

const DIFFICULTY_SLOT: i16 = 0;
const LEADER_SLOT: i16 = 1;
const ENEMY_SLOT: i16 = 2;
const GOLD_ARGUMENT: i16 = 0;
const SOLDIERS_ARGUMENT: i16 = 1;
const WAR_TEXT: &[u8] = b"KINGNEWWAR";

/// How the current power stands with the other powers the crown might fight.
struct Relations {
    at_peace: i16,
    dealing_without_peace: i16,
}

/// The original's `europe_new_wars`: now and then, late enough in the game and the more
/// often the harder the level, the crown of a person's power without Benjamin Franklin
/// declares war on a power it is at peace with, gives the power gold and veteran soldiers
/// in Europe for it, and says so. The time is read through the host to restart the random
/// numbers; `clock` is handed on to `create_unit`.
#[allow(clippy::too_many_arguments)]
pub fn europe_new_wars(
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
    fonts: PopupFonts,
) {
    let nation = game.current.nation;
    if !is_war_possible(game, nation) {
        return;
    }
    let relations = relations_with_the_others(game, nation);
    // BUG(1995) B117: any power dealt with without peace ends the routine, so the strengths
    // the original weighs for such powers never count.
    if relations.at_peace == 0 || relations.dealing_without_peace != 0 {
        return;
    }
    random_activate(&mut game.random, host);
    let highest_roll = HIGHEST_ROLL_WITHOUT_PEACE.wrapping_sub(
        relations
            .at_peace
            .wrapping_mul(ROLL_LOST_PER_POWER_AT_PEACE),
    );
    let roll = rand_range(&mut game.random, 0, highest_roll);
    let difficulty = i16::from(game.header.difficulty());
    if difficulty < roll {
        return;
    }
    let enemy = draw_enemy(game, nation);
    let (gold, soldiers) = gift(game, nation, enemy);
    announce_the_war(
        game, host, controls, report, nation, enemy, gold, soldiers, fonts,
    );
    pay_gold(game, nation, gold);
    give_soldiers(game, host, clock, controls, report, nation, soldiers, fonts);
    treaty_off(
        &mut game.nations,
        &mut game.tribes,
        nation,
        enemy,
        PEACE_TERM,
    );
    treaty_on(&mut game.nations, &mut game.tribes, nation, enemy, WAR_TERM);
    let turn = game.header.turn_counter();
    game.header.set_war_started(enemy, turn);
}

fn is_war_possible(game: &Game, nation: i16) -> bool {
    let measure = i16::from(game.header.difficulty())
        .wrapping_add(LEVELS_ADDED_TO_THE_MEASURE)
        .wrapping_mul(game.header.turn_counter());
    is_played_by_a_person(&game.nation_texts, nation, ROUTINE)
        && !has_father(&game.nations, nation, BENJAMIN_FRANKLIN)
        && measure >= FIRST_WAR_MEASURE
}

/// Counts the other powers, the mother country and independent powers apart, that the
/// current power is at peace with and that it deals with without peace.
fn relations_with_the_others(game: &Game, nation: i16) -> Relations {
    let mut relations = Relations {
        at_peace: 0,
        dealing_without_peace: 0,
    };
    for other in 0..i16::from(EUROPEAN_NATION_COUNT) {
        if other == nation || other == game.header.mother_country() || is_independent(game, other) {
            continue;
        }
        let treaty = get_treaty(&game.nations, &game.tribes, nation, other);
        if treaty & PEACE_TERM != 0 {
            relations.at_peace += 1;
        }
        if treaty & (DEALINGS_TERM | PEACE_TERM) == DEALINGS_TERM {
            relations.dealing_without_peace += 1;
        }
    }
    relations
}

fn is_independent(game: &Game, nation: i16) -> bool {
    let position = field_position::<Nation>(nation, FLAGS_OFFSET);
    table_byte(&game.nations, position, ROUTINE) & INDEPENDENT_FLAG != 0
}

/// A power drawn at random from those the current power is at peace with, independent
/// powers apart. The mother country may be drawn.
fn draw_enemy(game: &mut Game, nation: i16) -> i16 {
    loop {
        let other = rand_range(&mut game.random, 0, HIGHEST_POWER_DRAWN);
        let is_at_peace = get_treaty(&game.nations, &game.tribes, nation, other) & PEACE_TERM != 0;
        if other != nation && is_at_peace && !is_independent(game, other) {
            return other;
        }
    }
}

/// The gold and the soldiers the crown gives: more of both where the enemy is the
/// stronger, each no more than the level allows.
fn gift(game: &Game, nation: i16, enemy: i16) -> (i16, i16) {
    let difficulty = i16::from(game.header.difficulty());
    let mut soldiers = 1;
    let mut gold = difficulty
        .wrapping_mul(GIFT_GOLD_PER_LEVEL)
        .wrapping_add(LEAST_GIFT_GOLD);
    let enemy_strength = strength(game, enemy);
    let own_strength = strength(game, nation);
    if enemy_strength > own_strength {
        let lead = enemy_strength - own_strength;
        soldiers += lead >> POINTS_OF_LEAD_PER_SOLDIER_SHIFT;
        gold = gold.wrapping_add(lead * GOLD_PER_POINT_OF_LEAD);
    }
    let soldiers = min_int_1048_db44(
        soldiers,
        MOST_SOLDIERS_AT_THE_EASIEST.wrapping_sub(difficulty),
    );
    let most_gold = LEVELS_ABOVE_THE_HARDEST
        .wrapping_sub(difficulty)
        .wrapping_mul(MOST_GOLD_PER_LEVEL);
    (min_int_1048_db44(gold, most_gold), soldiers)
}

/// The attack strength of a power's land units in the field.
fn strength(game: &Game, nation: i16) -> i16 {
    i16::from(game.standings.field_attack_strengths[nation as usize])
}

#[allow(clippy::too_many_arguments)]
fn announce_the_war(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    nation: i16,
    enemy: i16,
    gold: i16,
    soldiers: i16,
    fonts: PopupFonts,
) {
    let difficulty = i16::from(game.header.difficulty());
    let difficulty_word = word_of(&game.difficulty_words, difficulty, ROUTINE);
    popup_say(game, DIFFICULTY_SLOT, difficulty_word);
    let leader = leader_name(&game.nation_texts, nation, ROUTINE);
    set_name_slot_1048_de36(&mut game.message_arguments, LEADER_SLOT, &leader);
    let enemy_adjective = get_adjective(game, enemy);
    popup_say(game, ENEMY_SLOT, enemy_adjective);
    set_text_arg_i_1048_db6a(&mut game.message_arguments, GOLD_ARGUMENT, gold);
    set_text_arg_i_1048_db6a(&mut game.message_arguments, SOLDIERS_ARGUMENT, soldiers);
    popk(game, host, controls, report, WAR_TEXT, fonts);
}

/// Adds the gift to the current power's gold, with no limit to what it may hold.
fn pay_gold(game: &mut Game, nation: i16, gold: i16) {
    let position = field_position::<Nation>(nation, GOLD_OFFSET);
    let treasury = table_i32(&game.nations, position, ROUTINE);
    let paid = treasury.wrapping_add(i32::from(gold));
    write_table_i32(&mut game.nations, position, paid, ROUTINE);
}

/// Makes the soldiers as veterans in Europe, as many as there is room for.
#[allow(clippy::too_many_arguments)]
fn give_soldiers(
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
    nation: i16,
    soldiers: i16,
    fonts: PopupFonts,
) {
    let europe = nation.wrapping_sub(EUROPE_SQUARE_BEFORE_THE_POWER);
    let kind = i16::from(UnitKind::SOLDIERS.0);
    for _ in 0..soldiers {
        let unit = create_unit(
            game, host, clock, controls, report, kind, nation, europe, europe, fonts,
        );
        if unit < 0 {
            return;
        }
        game.units.records[unit as usize].set_specialty(Specialty::SOLDIER);
    }
}

//! The skill a native village teaches, and a colonist's visit to learn it.

use crate::colonist::{
    self, Specialty as SpecialtyRecord, COLONIST_FROM_DOCKS, CONVERT, CRIMINAL, DISTILLER,
    FUR_TRADER, INDENTURED_SERVANT, SCOUT, TOBACCONIST, WEAVER,
};
use crate::control_chain::Controls;
use crate::diplomacy::get_treaty;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_planes::terrain_is_ocean;
use crate::message_arguments::popup_say;
use crate::music::set_mood;
use crate::nation::is_played_by_a_person;
use crate::nation_words::get_name;
use crate::native_trade::indian_supply_and_demand;
use crate::popup_text::PopupFonts;
use crate::random::{rand_range, random_activate, random_reseed};
use crate::record::{field_position, table_i16};
use crate::text_dialogs::{popi, show_text_dialog_1030_ec0a};
use crate::tribe::{piss_factor, pissed};
use crate::tribe_alarm::piss_off;
use crate::unit::Specialty;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "tribe_live";

/// The experts who make goods share the goods' numbers, so a weight for each goods is a
/// weight for each of these skills.
const SKILLS_WEIGHED: usize = 16;
const FARMER: i16 = 0;
const FUR_TRAPPER: i16 = 4;
const ORE_MINER: i16 = 6;
const SILVER_MINER: i16 = 7;
const FISHERMAN: i16 = 8;

const AGRARIAN: u8 = 1;
const ADVANCED: u8 = 2;
const CIVILIZED: u8 = 3;

/// The squares looked at for water: the first twenty steps of the ring of fields, the
/// first of which is the village's own square.
const WATER_STEPS_LOOKED_AT: usize = 20;
const FARMERS_BY_THE_WATER_ROLL: i16 = 20;
/// A fur trapper's village on a square whose column and row add up to a multiple of this
/// teaches scouting.
const SCOUTING_SQUARES: i16 = 3;

const MOOD_OF_THE_NATIVES: i16 = 5;
const MOOD_OF_THE_FIRST_TRIBE: i16 = 7;
const MOOD_OF_THE_SECOND_TRIBE: i16 = 6;
const NATIVE_MUSIC_CHANCES: i16 = 4;

/// A tribe's alarm felt above this keeps it from teaching, and makes it angrier.
const MOST_ALARM_FOR_TEACHING: i16 = 1;
const ALARM_ADDED_BY_ASKING: i16 = 3;
const TREATY_STATE_MASK: i16 = 0x60;
/// The treaty state under which an angry tribe sends a colonist away without a word.
const TREATY_STATE_UNTOLD: i16 = 0x20;
const SLOWNESS_ROLL: i16 = 1000;
const SLOWNESS_BASE: i16 = 100;
const SLOWNESS_PER_DIFFICULTY: i16 = 200;
const STAYING_TO_LEARN: i16 = 1;

const TRIBE_SLOT: i16 = 0;
const SKILL_SLOT: i16 = 1;
const STAY_TEXT: &[u8] = b"LEARNSTAY";
const CONVERT_TEXT: &[u8] = b"TEACHCONVERT";
const ANSWER_TEXT_START: &[u8] = b"LEARN";

/// How the visit ends, named by the end of the text that tells of it.
#[derive(Clone, Copy)]
enum Outcome {
    Mad,
    Criminal,
    Master,
    Already,
    Slow,
    Later,
    Done,
}

impl Outcome {
    fn text_end(self) -> &'static [u8] {
        match self {
            Outcome::Mad => b"MAD",
            Outcome::Criminal => b"CRIMINAL",
            Outcome::Master => b"MASTER",
            Outcome::Already => b"ALREADY",
            Outcome::Slow => b"SLOW",
            Outcome::Later => b"LATER",
            Outcome::Done => b"DONE",
        }
    }
}

/// The original's `tribe_live`: the skill the current village teaches, and, unless
/// `only_finds_skill`, the visit of the unit to learn it for `nation`.
///
/// The skill is drawn afresh from the village's square and the game's seed, weighted by
/// what the village sells once the tribe's level has taken some skills away: so it is the
/// same at every visit. A fur trapper's village on some squares teaches scouting, and a
/// farmers' village by the water may teach fishing.
///
/// At a visit, an alarmed tribe sends the colonist away angrier; a criminal, a convert and
/// a specialist cannot learn; a village that has taught once teaches no more unless it is
/// the capital; and a tribe a little alarmed may be slow to teach. A person is asked
/// whether the colonist stays to learn, and told how the visit ended. The unit then takes
/// the skill and the village is marked as having taught.
///
/// Panics where the weights the skill is drawn from run past the sixteen skills.
#[allow(clippy::too_many_arguments)]
pub fn tribe_live(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit_index: i16,
    nation: i16,
    tribe_nation: i16,
    only_finds_skill: bool,
    fonts: PopupFonts,
) -> i16 {
    let is_person = is_played_by_a_person(&game.nation_texts, nation, ROUTINE);
    if is_person {
        play_native_music_now_and_then(game);
    }
    let skill = draw_skill(game, host);
    if only_finds_skill {
        return skill;
    }
    let visit = Visit {
        unit_index,
        nation,
        tribe_nation,
        is_person,
        skill,
    };
    let Some(outcome) = visit_village(game, host, controls, report, &visit, fonts) else {
        return skill;
    };
    if is_person {
        let text = [ANSWER_TEXT_START, outcome.text_end()].concat();
        let tribe = game.current.tribe_requested;
        popi(game, host, controls, report, &text, tribe, fonts);
    }
    skill
}

/// Who visits the village, for whom, and what it teaches.
struct Visit {
    unit_index: i16,
    nation: i16,
    tribe_nation: i16,
    is_person: bool,
    skill: i16,
}

fn play_native_music_now_and_then(game: &mut Game) {
    if rand_range(&mut game.random, 0, NATIVE_MUSIC_CHANCES - 1) != 0 {
        return;
    }
    set_mood(game, MOOD_OF_THE_NATIVES);
    match game.current.tribe_requested {
        0 => set_mood(game, MOOD_OF_THE_FIRST_TRIBE),
        1 => set_mood(game, MOOD_OF_THE_SECOND_TRIBE),
        _ => {}
    }
}

/// The skill the village teaches, drawn from a generator seeded with its square, after
/// which the generator is restarted from the clock.
fn draw_skill(game: &mut Game, clock: &mut dyn TickClock) -> i16 {
    indian_supply_and_demand(game);
    random_activate(&mut game.random, clock);
    let village = game.settlements[game.current.settlement_record];
    let x = i32::from(village.x());
    let y = i32::from(village.y());
    let seed = x.wrapping_add(game.seed_base).wrapping_add(y << 8);
    random_reseed(&mut game.random, seed);
    let weights = skill_weights(game);
    let mut skill = weighted_skill(game, &weights);
    let (x, y) = (x as i16, y as i16);
    if skill == FUR_TRAPPER && x.wrapping_add(y) % SCOUTING_SQUARES == 0 {
        skill = SCOUT;
    }
    if skill == FARMER {
        let water = water_around(game, x, y);
        if rand_range(&mut game.random, 1, FARMERS_BY_THE_WATER_ROLL) < water {
            skill = FISHERMAN;
        }
    }
    random_activate(&mut game.random, clock);
    skill
}

/// What the village sells of each goods, less what its tribe is too simple to teach:
/// never fishing, and the more refined skills only from higher levels.
fn skill_weights(game: &mut Game) -> [i16; SKILLS_WEIGHED] {
    let level = game.tribes[game.current.tribe_record].level();
    let weights = &mut game.village_prices.asked;
    let weight = |skill: i16| skill as usize;
    weights[weight(FISHERMAN)] = 0;
    if level < AGRARIAN {
        weights[weight(FUR_TRADER)] = 0;
        weights[weight(ORE_MINER)] = 0;
        weights[weight(FARMER)] >>= 1;
    }
    if level < ADVANCED {
        weights[weight(WEAVER)] = 0;
        weights[weight(TOBACCONIST)] = 0;
        weights[weight(SILVER_MINER)] = 0;
        let farmers = weights[weight(FARMER)];
        weights[weight(FARMER)] = farmers.wrapping_sub(farmers >> 2);
    }
    if level < CIVILIZED {
        weights[weight(DISTILLER)] = 0;
    }
    if level == CIVILIZED {
        let silver = weights[weight(SILVER_MINER)];
        weights[weight(SILVER_MINER)] = silver.wrapping_add(silver >> 1);
    }
    *weights
}

fn weighted_skill(game: &mut Game, weights: &[i16; SKILLS_WEIGHED]) -> i16 {
    let total = weights
        .iter()
        .fold(0i16, |total, weight| total.wrapping_add(*weight));
    let mut roll = rand_range(&mut game.random, 1, total);
    let mut skill = 0;
    loop {
        let weight = *weights.get(skill).unwrap_or_else(|| {
            panic!("{ROUTINE} draws skill {skill}, past the {SKILLS_WEIGHED} it weighs")
        });
        roll = roll.wrapping_sub(weight);
        if roll <= 0 {
            return skill as i16;
        }
        skill += 1;
    }
}

fn water_around(game: &Game, x: i16, y: i16) -> i16 {
    let steps = &game.steps;
    let column_steps = &steps.field_column_steps[..WATER_STEPS_LOOKED_AT];
    let row_steps = &steps.field_row_steps[..WATER_STEPS_LOOKED_AT];
    column_steps
        .iter()
        .zip(row_steps)
        .filter(|(column_step, row_step)| {
            let column = x.wrapping_add(i16::from(**column_step));
            let row = y.wrapping_add(i16::from(**row_step));
            terrain_is_ocean(game, column, row)
        })
        .count() as i16
}

/// Runs the visit and gives how it ended, or none where nothing is to be said of it.
fn visit_village(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    visit: &Visit,
    fonts: PopupFonts,
) -> Option<Outcome> {
    let unit = &game.units.records[visit.unit_index as usize];
    let specialty = i16::from(unit.specialty().0);
    let tribe = game.current.tribe_requested;
    let tribe_name = get_name(game, visit.tribe_nation);
    popup_say(game, TRIBE_SLOT, tribe_name);
    popup_say(game, SKILL_SLOT, specialty_name(game, visit.skill));
    if alarm_felt(game, visit.nation) > MOST_ALARM_FOR_TEACHING {
        let (nation, tribe_nation) = (visit.nation, visit.tribe_nation);
        piss_off(
            game,
            host,
            controls,
            report,
            tribe,
            nation,
            ALARM_ADDED_BY_ASKING,
            fonts,
        );
        let treaty = get_treaty(&game.nations, &game.tribes, nation, tribe_nation);
        if treaty & TREATY_STATE_MASK == TREATY_STATE_UNTOLD {
            return None;
        }
        return Some(Outcome::Mad);
    }
    match specialty {
        CRIMINAL => return Some(Outcome::Criminal),
        CONVERT => {
            show_text_dialog_1030_ec0a(game, host, controls, report, CONVERT_TEXT, fonts);
            return None;
        }
        COLONIST_FROM_DOCKS | INDENTURED_SERVANT => {}
        _ => {
            popup_say(game, SKILL_SLOT, specialty_name(game, specialty));
            return Some(Outcome::Master);
        }
    }
    let village = &game.settlements[game.current.settlement_record];
    if village.has_taught() && !village.is_capital() {
        return Some(Outcome::Already);
    }
    random_activate(&mut game.random, host);
    if is_slow_to_teach(game, visit.nation) {
        return Some(Outcome::Slow);
    }
    if visit.is_person
        && popi(game, host, controls, report, STAY_TEXT, tribe, fonts) != STAYING_TO_LEARN
    {
        return Some(Outcome::Later);
    }
    let unit = &mut game.units.records[visit.unit_index as usize];
    unit.set_specialty(Specialty(visit.skill as i8));
    game.settlements[game.current.settlement_record].note_taught();
    Some(Outcome::Done)
}

fn alarm_felt(game: &Game, nation: i16) -> i16 {
    piss_factor(pissed(&game.tribes, game.current.tribe_requested, nation))
}

/// A tribe a little alarmed is slow to teach on a roll that grows with the difficulty.
fn is_slow_to_teach(game: &mut Game, nation: i16) -> bool {
    if alarm_felt(game, nation) <= 0 {
        return false;
    }
    let difficulty = i16::from(game.header.difficulty());
    let chance = difficulty
        .wrapping_mul(SLOWNESS_PER_DIFFICULTY)
        .wrapping_add(SLOWNESS_BASE);
    rand_range(&mut game.random, 1, SLOWNESS_ROLL) < chance
}

/// The name of a speciality, read from its record as the original reads it, without
/// turning the docks' second number for a colonist into the usual one.
fn specialty_name(game: &Game, specialty: i16) -> i16 {
    let position = field_position::<SpecialtyRecord>(specialty, colonist::NAME_OFFSET);
    table_i16(&game.specialties, position, ROUTINE)
}

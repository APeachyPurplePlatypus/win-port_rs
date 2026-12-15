//! A scout speaking with the chief of a native settlement.

use crate::arithmetic::sort_16x16;
use crate::colonist::{Specialty as SpecialtyRecord, SCOUT};
use crate::control_chain::Controls;
use crate::data_words::SettlementLevel;
use crate::exploration::explore_area;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::map_redraw::{draw_map, set_center};
use crate::message_arguments::{popup_say, set_text_arg_i_1030_eb46};
use crate::nation::{has_father, is_played_by_a_person, Nation, GOLD_OFFSET};
use crate::nation_words::get_adjective;
use crate::popup_text::PopupFonts;
use crate::random::rand_range;
use crate::record::{field_position, table_i16, write_table_i32};
use crate::sound::sound_play;
use crate::text_dialogs::{popi, popm};
use crate::treasury::check_gold;
use crate::tribe::pissed;
use crate::unit::Specialty;
use crate::unit_removal::delete_unit;
use crate::village_teaching::tribe_live;
use crate::village_trade::tribe_trade;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "tribe_camp";

/// From this alarm on the tribe kills the scout.
const ALARM_OF_CERTAIN_DEATH: i16 = 0x4b;
/// From this alarm on the scout dies where a quarter of the alarm reaches the roll.
const ALARM_OF_DANGER: i16 = 0x19;
const HIGHEST_ROLL: i16 = 100;
const HIGHER_ROLL_OF_A_SEASONED_SCOUT: i16 = 40;
const ARAWAKS: i16 = 2;
/// The Arawaks kill one scout in this many less the difficulty, half as often a seasoned one.
const ARAWAK_ODDS_ABOVE_DIFFICULTY: i16 = 8;
const FRANCISCO_DE_CORONADO: i16 = 6;
const SOUND_OF_ARROWS: u16 = 0x55;

/// How many goods the village's wants are ranked among.
const GOODS_RANKED: usize = 16;
const SKILL_ONLY: bool = true;
/// `tribe_trade` for no power only works out the village's prices.
const NO_POWER: i16 = -1;

const FIRST_SPEECH: i16 = 1;
const LAST_SPEECH: i16 = 3;
const GIFT_DICE_ABOVE_DIFFICULTY: i16 = 10;
const GIFT_DICE_MULTIPLIER: i16 = 4;
const LARGEST_GIFT_MULTIPLE: i16 = 6;
const RADIUS_TOLD_OF: i16 = 6;
const SEASONED_FIGURE: i16 = 3;

const EXPERT_NAME_OFFSET: usize = 2;
const SETTLEMENT_WORD_OFFSET: usize = 2;

/// How a power's scout is met in the village.
enum Welcome {
    Attack,
    Audience { roll: i16 },
}

/// What the chief does for a scout that is heard.
enum Speech {
    Guides,
    TellsOfTheLands,
    Gives,
    Nothing,
}

/// The original's `tribe_camp`: a power's scout, `unit_index`, speaks with the chief of the
/// current settlement, of the tribe whose nation number is `tribe_nation`. The angrier the
/// tribe, the likelier the scout is killed, which a scout of a power with Francisco de
/// Coronado escapes; the Arawaks kill now and then whatever their anger. A person's scout
/// that lives first hears the skill taught there and the three goods the village wants most.
/// Once per settlement, where the roll beat the anger, the chief makes the scout seasoned,
/// tells of the lands around, or gives gold; otherwise the chief is bored. Gives whether the
/// scout was killed.
#[allow(clippy::too_many_arguments)]
pub fn tribe_camp(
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
    unit_index: i16,
    nation: i16,
    tribe_nation: i16,
    fonts: PopupFonts,
) -> bool {
    let is_seasoned = game.units.records[unit_index as usize].specialty().0 == SCOUT as i8;
    let is_person = is_played_by_a_person(&game.nation_texts, nation, ROUTINE);
    let alarm = pissed(&game.tribes, game.current.tribe_requested, nation);
    let roll = match welcome(game, alarm, is_seasoned) {
        Welcome::Attack if has_father(&game.nations, nation, FRANCISCO_DE_CORONADO) => {
            show_boredom(game, host, controls, report, nation, fonts);
            return false;
        }
        Welcome::Attack => {
            let scout = Scout {
                unit_index,
                tribe_nation,
                is_person,
            };
            kill_the_scout(game, host, controls, report, scout, fonts);
            return true;
        }
        Welcome::Audience { roll } => roll,
    };
    if is_person {
        tell_the_village(
            game,
            host,
            controls,
            report,
            unit_index,
            nation,
            tribe_nation,
            fonts,
        );
    }
    popup_say(game, 0, get_adjective(game, tribe_nation));
    let settlement = &mut game.settlements[game.current.settlement_record];
    if roll <= alarm || settlement.has_chief_spoken() {
        show_boredom(game, host, controls, report, nation, fonts);
        return false;
    }
    settlement.note_chief_spoke();
    match speech(game, is_seasoned) {
        Speech::Guides => {
            season_the_scout(game, host, controls, report, unit_index, is_person, fonts);
        }
        Speech::TellsOfTheLands => {
            let scout = Scout {
                unit_index,
                tribe_nation,
                is_person,
            };
            tell_of_the_lands(game, host, clock, controls, report, scout, fonts);
        }
        Speech::Gives => give_gold(game, host, controls, report, nation, is_person, fonts),
        Speech::Nothing => show_boredom(game, host, controls, report, nation, fonts),
    }
    false
}

/// The scout, the tribe's nation number and whether a person plays the scout's power.
#[derive(Clone, Copy)]
struct Scout {
    unit_index: i16,
    tribe_nation: i16,
    is_person: bool,
}

/// Whether the tribe attacks the scout, or, if not, the roll the scout made.
fn welcome(game: &mut Game, alarm: i16, is_seasoned: bool) -> Welcome {
    if alarm >= ALARM_OF_CERTAIN_DEATH {
        return Welcome::Attack;
    }
    let highest_roll = HIGHEST_ROLL
        .wrapping_add(i16::from(is_seasoned).wrapping_mul(HIGHER_ROLL_OF_A_SEASONED_SCOUT));
    let roll = rand_range(&mut game.random, 0, highest_roll);
    if alarm >= ALARM_OF_DANGER && alarm >> 2 >= roll {
        return Welcome::Attack;
    }
    if game.current.tribe_requested == ARAWAKS {
        let difficulty = i16::from(game.header.difficulty());
        let odds = ARAWAK_ODDS_ABOVE_DIFFICULTY.wrapping_sub(difficulty) << u8::from(is_seasoned);
        if rand_range(&mut game.random, 0, odds) == 0 {
            return Welcome::Attack;
        }
    }
    Welcome::Audience { roll }
}

fn speech(game: &mut Game, is_seasoned: bool) -> Speech {
    match rand_range(&mut game.random, FIRST_SPEECH, LAST_SPEECH) {
        1 if !is_seasoned => Speech::Guides,
        1 | 2 => Speech::TellsOfTheLands,
        3 => Speech::Gives,
        _ => Speech::Nothing,
    }
}

/// Tells a person the expert the village teaches and the three goods it pays most for, but
/// for the goods it last sold and bought.
#[allow(clippy::too_many_arguments)]
fn tell_the_village(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit_index: i16,
    nation: i16,
    tribe_nation: i16,
    fonts: PopupFonts,
) {
    let skill = tribe_live(
        game,
        host,
        controls,
        report,
        unit_index,
        nation,
        tribe_nation,
        SKILL_ONLY,
        fonts,
    );
    let settlement = game.current.settlement_requested;
    tribe_trade(
        game,
        host,
        controls,
        report,
        unit_index,
        settlement,
        NO_POWER,
        tribe_nation,
        fonts,
    );
    let wanted = goods_by_price_paid(game);
    let expert = table_i16(
        &game.specialties,
        field_position::<SpecialtyRecord>(skill, EXPERT_NAME_OFFSET),
        ROUTINE,
    );
    popup_say(game, 0, expert);
    for (slot, goods) in (1..).zip(wanted.iter().rev().take(3)) {
        let goods_word = game.goods_name_words[*goods as usize];
        popup_say(game, slot, goods_word);
    }
    let tribe = game.current.tribe_requested;
    popi(game, host, controls, report, b"CHIEFHOWDY", tribe, fonts);
}

/// The goods in the order of what the village pays for them, lowest first, the goods it
/// last sold and bought counted as worth nothing. The prices are left sorted.
fn goods_by_price_paid(game: &mut Game) -> [i16; GOODS_RANKED] {
    let settlement = game.settlements[game.current.settlement_record];
    for goods in [settlement.sold_goods(), settlement.bought_goods()] {
        if goods >= 0 {
            *paid_price_mut(game, goods) = 0;
        }
    }
    let mut goods: [i16; GOODS_RANKED] = std::array::from_fn(|goods| goods as i16);
    sort_16x16(
        GOODS_RANKED as i16,
        &mut goods,
        &mut game.village_prices.paid,
    );
    goods
}

fn paid_price_mut(game: &mut Game, goods: i8) -> &mut i16 {
    let prices = &mut game.village_prices.paid;
    let count = prices.len();
    prices
        .get_mut(goods as usize)
        .unwrap_or_else(|| panic!("{ROUTINE} clears the price of goods {goods} of {count}"))
}

/// The chief makes the scout seasoned.
fn season_the_scout(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit_index: i16,
    is_person: bool,
    fonts: PopupFonts,
) {
    popup_say(game, 1, settlement_word(game, ROUTINE));
    game.units.records[unit_index as usize].set_specialty(Specialty(SCOUT as i8));
    if !is_person {
        return;
    }
    let tribe = game.current.tribe_requested;
    popi(game, host, controls, report, b"CHIEFGUIDES", tribe, fonts);
    draw_map(game, host, controls, report, true, fonts);
    popm(
        game,
        host,
        controls,
        report,
        b"WELLSEASONED",
        SEASONED_FIGURE,
        fonts,
    );
}

/// The chief tells of the lands around the village, which the scout's power explores.
fn tell_of_the_lands(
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
    scout: Scout,
    fonts: PopupFonts,
) {
    if scout.is_person {
        let record = game.units.records[scout.unit_index as usize];
        let (x, y) = (i16::from(record.x()), i16::from(record.y()));
        set_center(game, host, controls, report, x, y, false, fonts);
        let tribe = game.current.tribe_requested;
        popi(game, host, controls, report, b"CHIEFAREA", tribe, fonts);
    }
    explore_area(
        game,
        host,
        clock,
        controls,
        report,
        scout.unit_index,
        RADIUS_TOLD_OF,
        fonts,
    );
    if scout.is_person {
        draw_map(game, host, controls, report, false, fonts);
    }
}

/// The chief gives the power gold, more on easier levels and from more advanced tribes.
fn give_gold(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    nation: i16,
    is_person: bool,
    fonts: PopupFonts,
) {
    popup_say(game, 1, get_adjective(game, nation));
    let gift = gift(game);
    set_text_arg_i_1030_eb46(&mut game.message_arguments, 0, gift);
    if is_person {
        let tribe = game.current.tribe_requested;
        popi(game, host, controls, report, b"CHIEFGIFT", tribe, fonts);
    }
    let gold = check_gold(&game.nations, nation).wrapping_add(i32::from(gift));
    let position = field_position::<Nation>(nation, GOLD_OFFSET);
    write_table_i32(&mut game.nations, position, gold, ROUTINE);
}

fn gift(game: &mut Game) -> i16 {
    let difficulty = i16::from(game.header.difficulty());
    let highest_die = GIFT_DICE_ABOVE_DIFFICULTY.wrapping_sub(difficulty);
    let mut dice = 0i16;
    for _ in 0..3 {
        dice = dice.wrapping_add(rand_range(&mut game.random, 1, highest_die));
    }
    let multiple = rand_range(&mut game.random, 1, LARGEST_GIFT_MULTIPLE);
    let gift = dice
        .wrapping_mul(GIFT_DICE_MULTIPLIER)
        .wrapping_mul(multiple);
    let level = i16::from(game.tribes[game.current.tribe_record].level());
    level.wrapping_add(1).wrapping_mul(gift)
}

fn kill_the_scout(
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
    scout: Scout,
    fonts: PopupFonts,
) {
    popup_say(game, 0, get_adjective(game, scout.tribe_nation));
    if scout.is_person {
        sound_play(game, host, SOUND_OF_ARROWS);
        let tribe = game.current.tribe_requested;
        popi(game, host, controls, report, b"CHIEFKILL", tribe, fonts);
    }
    delete_unit(game, scout.unit_index);
}

/// The chief is bored with the power's scout.
fn show_boredom(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    nation: i16,
    fonts: PopupFonts,
) {
    popup_say(game, 1, get_adjective(game, nation));
    if is_played_by_a_person(&game.nation_texts, nation, ROUTINE) {
        let tribe = game.current.tribe_requested;
        popi(game, host, controls, report, b"CHIEFBORED", tribe, fonts);
    }
}

/// The word for one settlement of the current tribe's level, read as `reader`.
pub(crate) fn settlement_word(game: &Game, reader: &str) -> i16 {
    let level = i16::from(game.tribes[game.current.tribe_record].level());
    settlement_word_of_level(game, level, reader)
}

/// The word for one settlement of a level, read as `reader`.
pub(crate) fn settlement_word_of_level(game: &Game, level: i16, reader: &str) -> i16 {
    table_i16(
        &game.data_tables.settlement_levels,
        field_position::<SettlementLevel>(level, SETTLEMENT_WORD_OFFSET),
        reader,
    )
}

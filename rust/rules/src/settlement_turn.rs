//! One native settlement's turn: its growth, the braves it trains, and how its tribe's calm
//! towards each European power turns into alarm.

use crate::arithmetic::max_int_1030_ead6;
use crate::control_chain::Controls;
use crate::current::set_village;
use crate::diplomacy::{get_treaty, DEALINGS_TERM};
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::nation::{has_father, EUROPEAN_NATION_COUNT};
use crate::popup_text::PopupFonts;
use crate::random::rand_range;
use crate::record::{field_position, table_byte, table_byte_mut, table_i16, write_table_i16};
use crate::settlement::{self, Settlement};
use crate::tribe::{piss_factor, pissed, Tribe};
use crate::tribe_alarm::piss_off;
use crate::unit_creation::create_unit;
use crate::village::base_defenders;
use crate::village_threat::village_anger;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "indian_village";
/// The growth at which a settlement grows by one or trains a brave.
const GROWTH_TO_GROW: i16 = 0x14;
/// The flag of a settlement that has lost one of its units, and trains a brave to replace it.
const LOST_A_UNIT_FLAG: u8 = 0x01;
const BRAVES: u8 = 19;
const ARMED: u8 = 1;
const MOUNTED: u8 = 2;
const HORSES_FOR_A_MOUNT: i16 = 0x32;
/// Where a tribe keeps its calm towards each European power, a signed byte each.
const CALM_OFFSET: usize = 0x36;
/// Calm is turned into a change of alarm eight points at a time.
const CALM_PER_ALARM: i16 = 8;
const CALMED: i16 = -1;
const ALARMED: i16 = 1;
/// The rolls a tribe in contact with a power makes to calm down: one more than the square of
/// its mood, each on a roll from 0 to twelve less the square.
const CALMING_ROLL_HIGHEST: i16 = 12;
const MISSION_NATION_MASK: i16 = 0x0f;
const EXPERT_MISSION_FLAG: i8 = 0x10;
const MISSION_CALM: i16 = 1;
const EXPERT_MISSION_CALM: i16 = 4;
const SEPULVEDA: i16 = 23;
const LAS_CASAS: i16 = 24;
/// A mission's calm takes three times as much from the settlement's anger at its power.
const ANGER_PER_MISSION_CALM: i16 = 3;
/// A share of the tribe's alarm at the threatening power is added to the settlement's anger.
const ALARM_SHARE_OF_ANGER: i16 = 5;
const NO_ANGER: i16 = 0;

/// How a settlement grows this turn.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Growth {
    Not,
    InSize,
    ByABrave,
}

/// The original's `indian_village`: one native settlement's turn. It grows towards its size
/// or towards a brave to replace a lost unit; its tribe calms down towards each power it is
/// in contact with, unless independence has been declared; a mission calms the tribe and
/// the settlement towards the mission's power, and the power that most threatens the
/// settlement alarms them; and every eight points of calm either way change the tribe's
/// alarm by one.
#[allow(clippy::too_many_arguments)]
pub fn indian_village(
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
    settlement: i16,
    fonts: PopupFonts,
) {
    set_village(game, settlement);
    let growth = growth_of(game, settlement);
    if growth != Growth::Not && has_grown(game) {
        match growth {
            Growth::InSize => grow_in_size(game),
            _ => train_a_brave(game, host, clock, controls, report, settlement, fonts),
        }
    }
    if !game.header.is_independence_declared() {
        calm_towards_powers_in_contact(game);
    }
    let threat = village_anger(
        game,
        host,
        controls,
        report,
        game.current.settlement_requested,
        fonts,
    );
    let mission_power = mission_power(game);
    if mission_power >= 0 || threat.power >= 0 {
        let capital_shift = i16::from(current_settlement(game).is_capital());
        if mission_power >= 0 {
            calm_by_the_mission(game, mission_power, capital_shift);
        }
        if threat.power >= 0 {
            alarm_by_the_threat(
                game,
                threat.power,
                threat.strength,
                mission_power,
                capital_shift,
            );
        }
        if mission_power >= 0 {
            while calm(game, mission_power) >= CALM_PER_ALARM {
                add_calm(game, mission_power, -CALM_PER_ALARM);
                change_alarm(game, host, controls, report, mission_power, CALMED, fonts);
            }
        }
        if threat.power >= 0 {
            while calm(game, threat.power) <= -CALM_PER_ALARM {
                add_calm(game, threat.power, CALM_PER_ALARM);
                change_alarm(game, host, controls, report, threat.power, ALARMED, fonts);
            }
        }
    }
    for power in 0..i16::from(EUROPEAN_NATION_COUNT) {
        while calm(game, power) >= CALM_PER_ALARM {
            add_calm(game, power, -CALM_PER_ALARM);
            change_alarm(game, host, controls, report, power, CALMED, fonts);
        }
    }
}

fn current_settlement(game: &Game) -> &Settlement {
    &game.settlements[game.current.settlement_record]
}

fn current_settlement_mut(game: &mut Game) -> &mut Settlement {
    &mut game.settlements[game.current.settlement_record]
}

fn current_tribe_mut(game: &mut Game) -> &mut Tribe {
    &mut game.tribes[game.current.tribe_record]
}

/// A settlement with fewer people than it defends with grows in size; one that has lost a
/// unit trains a brave instead.
fn growth_of(game: &Game, settlement: i16) -> Growth {
    let defenders = base_defenders(game, settlement) as u8;
    let record = current_settlement(game);
    if record.0[settlement::FLAGS_OFFSET] & LOST_A_UNIT_FLAG != 0 {
        Growth::ByABrave
    } else if defenders > record.size() {
        Growth::InSize
    } else {
        Growth::Not
    }
}

/// Adds the settlement's size to its growth, and says whether the growth has reached the
/// mark, starting it again from nought if it has.
fn has_grown(game: &mut Game) -> bool {
    let record = current_settlement_mut(game);
    let growth = record.0[settlement::GROWTH_OFFSET].wrapping_add(record.size());
    record.0[settlement::GROWTH_OFFSET] = growth;
    if i16::from(growth as i8) < GROWTH_TO_GROW {
        return false;
    }
    record.0[settlement::GROWTH_OFFSET] = 0;
    true
}

fn grow_in_size(game: &mut Game) {
    let record = current_settlement_mut(game);
    record.0[settlement::SIZE_OFFSET] = record.size().wrapping_add(1);
}

/// Trains a brave, armed if the tribe has muskets, of which it then uses one up on a roll
/// against the level of difficulty, and mounted if it has enough horses, which it uses up.
/// The brave belongs to the settlement, which no longer counts a unit lost.
#[allow(clippy::too_many_arguments)]
fn train_a_brave(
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
    settlement: i16,
    fonts: PopupFonts,
) {
    let mut kind = BRAVES;
    if i16::from(current_tribe_mut(game).muskets()) > 0 {
        let difficulty = i16::from(game.header.difficulty());
        if rand_range(&mut game.random, 0, difficulty) == 0 {
            let tribe = current_tribe_mut(game);
            tribe.set_muskets(tribe.muskets().wrapping_sub(1));
        }
        kind += ARMED;
    }
    let tribe = current_tribe_mut(game);
    if tribe.horses() >= HORSES_FOR_A_MOUNT {
        tribe.set_horses(tribe.horses().wrapping_sub(HORSES_FOR_A_MOUNT));
        kind += MOUNTED;
    }
    let record = *current_settlement(game);
    let unit = create_unit(
        game,
        host,
        clock,
        controls,
        report,
        i16::from(kind),
        i16::from(record.owner()),
        i16::from(record.x()),
        i16::from(record.y()),
        fonts,
    );
    if unit >= 0 {
        game.units.records[unit as usize].set_home(settlement as i8);
        current_settlement_mut(game).0[settlement::FLAGS_OFFSET] &= !LOST_A_UNIT_FLAG;
    }
}

/// Towards each power it is in contact with, the tribe rolls to calm down: the angrier it
/// is, the more rolls it makes and the likelier each is.
fn calm_towards_powers_in_contact(game: &mut Game) {
    for power in 0..i16::from(EUROPEAN_NATION_COUNT) {
        let treaty = get_treaty(
            &game.nations,
            &game.tribes,
            power,
            game.current.tribe_nation,
        );
        if treaty & DEALINGS_TERM == 0 {
            continue;
        }
        let mood = piss_factor(pissed(&game.tribes, game.current.tribe_requested, power));
        let mood_squared = mood.wrapping_mul(mood);
        let mut calming = 0;
        for _ in 0..=mood_squared {
            let highest = CALMING_ROLL_HIGHEST.wrapping_sub(mood_squared);
            if rand_range(&mut game.random, 0, highest) == 0 {
                calming += 1;
            }
        }
        add_calm(game, power, calming);
    }
}

/// The power whose missionary lives in the current settlement, or -1.
fn mission_power(game: &Game) -> i16 {
    let mission = i16::from(current_settlement(game).mission());
    if mission < 0 {
        return mission;
    }
    mission & MISSION_NATION_MASK
}

/// A mission calms the tribe towards its power, four times as much for an expert and twice
/// as much in the capital, doubled by Las Casas and halved by Sepulveda, and takes three
/// times as much from the settlement's anger at the power.
fn calm_by_the_mission(game: &mut Game, power: i16, capital_shift: i16) {
    let is_expert = current_settlement(game).mission() & EXPERT_MISSION_FLAG != 0;
    let mut calming = if is_expert {
        EXPERT_MISSION_CALM
    } else {
        MISSION_CALM
    } << capital_shift;
    if has_father(&game.nations, power, LAS_CASAS) {
        calming <<= 1;
    }
    if has_father(&game.nations, power, SEPULVEDA) {
        calming >>= 1;
    }
    add_calm(game, power, calming);
    let anger =
        settlement_anger(game, power).wrapping_sub(calming.wrapping_mul(ANGER_PER_MISSION_CALM));
    set_settlement_anger(game, power, anger);
    let anger = max_int_1030_ead6(NO_ANGER, settlement_anger(game, power));
    set_settlement_anger(game, power, anger);
}

/// The power threatening the settlement takes the threat's strength from the tribe's calm,
/// twice as much in the capital, and adds it to the settlement's anger, halved when it is
/// also the mission's power, with a fifth of the tribe's alarm at it.
fn alarm_by_the_threat(
    game: &mut Game,
    power: i16,
    strength: i16,
    mission_power: i16,
    capital_shift: i16,
) {
    let mut alarming = strength << capital_shift;
    add_calm(game, power, alarming.wrapping_neg());
    if power == mission_power {
        alarming >>= 1;
    }
    let alarm = pissed(&game.tribes, game.current.tribe_requested, power);
    alarming = alarming.wrapping_add(alarm / ALARM_SHARE_OF_ANGER);
    let anger = settlement_anger(game, power).wrapping_add(alarming);
    set_settlement_anger(game, power, anger);
}

fn calm_position(game: &Game, power: i16) -> i32 {
    field_position::<Tribe>(game.current.tribe_record as i16, CALM_OFFSET) + i32::from(power)
}

fn calm(game: &Game, power: i16) -> i16 {
    i16::from(table_byte(&game.tribes, calm_position(game, power), ROUTINE) as i8)
}

fn add_calm(game: &mut Game, power: i16, change: i16) {
    let position = calm_position(game, power);
    let calm = table_byte_mut(&mut game.tribes, position, ROUTINE);
    *calm = (i16::from(*calm as i8).wrapping_add(change)) as u8;
}

fn settlement_anger_position(game: &Game, power: i16) -> i32 {
    let settlement = game.current.settlement_record as i16;
    field_position::<Settlement>(settlement, settlement::ANGER_OFFSET)
        + i32::from(power) * settlement::ANGER_ENTRY_BYTES
}

fn settlement_anger(game: &Game, power: i16) -> i16 {
    table_i16(
        &game.settlements,
        settlement_anger_position(game, power),
        ROUTINE,
    )
}

fn set_settlement_anger(game: &mut Game, power: i16, anger: i16) {
    let position = settlement_anger_position(game, power);
    write_table_i16(&mut game.settlements, position, anger, ROUTINE);
}

fn change_alarm(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    power: i16,
    change: i16,
    fonts: PopupFonts,
) {
    let tribe = game.current.tribe_requested;
    piss_off(game, host, controls, report, tribe, power, change, fonts);
}

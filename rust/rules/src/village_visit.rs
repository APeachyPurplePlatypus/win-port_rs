//! A power's unit entering a native settlement: what it may do there and the doing of it.

use crate::control_chain::Controls;
use crate::current::set_village;
use crate::diplomacy::{get_treaty, treaty_on, PEACE_TERM};
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::map_redraw::draw_map;
use crate::message_arguments::popup_say;
use crate::music::force_mood;
use crate::nation::{is_played_by_a_person, EUROPEAN_NATION_COUNT};
use crate::nation_words::{get_adjective, get_name};
use crate::nearest::find_village;
use crate::popup::Popup;
use crate::popup_closing::popup_dtor;
use crate::popup_lists::popup_item;
use crate::popup_making::popup_ctor;
use crate::popup_running::popup_run_thunk_1030_ebe7;
use crate::popup_text::PopupFonts;
use crate::random::rand_range;
use crate::record::{field_position, table_i16};
use crate::settlement::{self, Settlement};
use crate::text::strings;
use crate::text_dialogs::{popi, show_plain_dialog_1030_ebb7, show_text_dialog_1030_ec0a};
use crate::treasury::check_gold;
use crate::tribe::pissed;
use crate::unit::UnitKind;
use crate::unit_facts::{is_ship, job_of_unit};
use crate::unit_turn::end_unit_turn;
use crate::unit_type::{unit_type_byte, ATTACK_OFFSET};
use crate::village_chief::{settlement_word, tribe_camp};
use crate::village_extortion::tribe_extortion;
use crate::village_incitement::tribe_incite;
use crate::village_missions::{tribe_heresy, tribe_mission};
use crate::village_teaching::tribe_live;
use crate::village_trade::tribe_trade;
use crate::wagon_encounters::tribe_hostile;
use crate::window_classes::ReportWindowParts;
use crate::woodcut_showing::woodcut;

const ROUTINE: &str = "tribe_village";
const POPUP_BYTES: u16 = 0x800;
const PLAIN_DIALOG: i16 = 0;
const ENTERING_A_NATIVE_SETTLEMENT: i16 = 7;
/// The original's buffers for the greeting's name and for an item's line.
const LINE_BYTES: usize = 0x50;

/// The treaty term of a tribe that has met the power.
const HAS_MET: i16 = 0x20;
/// The treaty term of a power that has chosen to attack the tribe.
const AT_ARMS: i16 = 4;

/// From this alarm on the tribe is at war with the power.
const ALARM_OF_WAR: i16 = 0x4b;
/// From this alarm on the tribe greets the power badly, and its music turns.
const ALARM_OF_ILL_WILL: i16 = 0x32;
/// From this alarm on the tribe greets the power warily.
const ALARM_OF_WARINESS: i16 = 0x19;
/// From this anger on the settlement turns the power's ships away.
const ANGER_AT_SHIPS: i16 = 0x40;
/// From this anger on the settlement greets the power warily.
const ANGER_OF_WARINESS: i16 = 0x80;

/// The tribes numbered so, counted from nought, have music of their own.
const FIRST_TRIBE: i16 = 0;
const SECOND_TRIBE: i16 = 1;
/// The Arawaks greet a power savagely where others greet it happily.
const ARAWAKS: i16 = 2;
const FIRST_TRIBE_MOOD: i16 = 7;
const SECOND_TRIBE_MOOD: i16 = 6;
const NATIVE_MOOD: i16 = 5;

const GREETING_START: &[u8] = b"VILLAGE";
const GREETING_AT_WAR: &[u8] = b"WAR";
const GREETING_OF_ILL_WILL: &[u8] = b"BAD";
const GREETING_OF_WARINESS: &[u8] = b"MEDIUM";
const GREETING_OF_SAVAGES: &[u8] = b"SAVAGE";
const GREETING_OF_GOOD_WILL: &[u8] = b"HAPPY";
const SHIPS_UNKNOWN: &[u8] = b"DONTKNOWSHIPS";
const ANGRY_AT_SHIPS: &[u8] = b"MADATSHIPS";

/// The computer incites the tribe where it has this much gold, and four times in five.
const GOLD_TO_INCITE: i32 = 1500;
const INCITING_ROLLS: i16 = 4;
/// A missionary's mission byte: below nought for none, otherwise its power in the low bits.
const MISSION_NATION_MASK: i8 = 0x0f;
const ARMED_AT_LEAST: u8 = 2;
/// The job of a unit kind that may not live among the natives.
const JOB_THAT_MAY_NOT_LEARN: i16 = 0x1b;
const INDENTURED_SERVANT: i8 = 25;
const FREE_COLONIST: i8 = 0x1c;

/// What the original's menu numbers each thing a unit may do in a settlement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Trade = 1,
    EnterHostile = 2,
    EstablishMission = 3,
    DenounceHeresy = 4,
    LiveAmongTheNatives = 5,
    SpeakWithTheChief = 6,
    Incite = 7,
    DemandTribute = 8,
    Attack = 9,
    Cancel = 10,
}

impl Action {
    const ALL: [Action; 10] = [
        Action::Trade,
        Action::EnterHostile,
        Action::EstablishMission,
        Action::DenounceHeresy,
        Action::LiveAmongTheNatives,
        Action::SpeakWithTheChief,
        Action::Incite,
        Action::DemandTribute,
        Action::Attack,
        Action::Cancel,
    ];

    fn numbered(number: i16) -> Option<Action> {
        Action::ALL
            .into_iter()
            .find(|action| *action as i16 == number)
    }

    fn word(self, game: &Game) -> i16 {
        game.data_words.actions[self as usize - 1]
    }
}

/// How a visit ends, as the original numbers it for `move_unit`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VillageVisit {
    /// The unit attacks the settlement.
    Attacks = 0,
    /// The unit has acted, or done nothing, and its turn is over.
    EndsTurn = 1,
    /// The unit has acted and keeps its turn, or is gone.
    KeepsTurn = 2,
}

/// The visiting unit and the two sides of the meeting.
#[derive(Clone, Copy)]
struct Visit {
    unit_index: i16,
    village: i16,
    nation: i16,
    tribe_nation: i16,
    /// The tribe's alarm at the power.
    alarm: i16,
    kind: UnitKind,
}

/// The original's `tribe_village`: the unit `unit_index` enters the native settlement at
/// `x`, `y`. A ship is turned away by a tribe that has not met the power, or that is angry
/// at it. A person is greeted as the tribe's alarm says and chooses from what the unit can
/// do: trade, speak with the chief, set up or denounce a mission, incite, live among the
/// natives, demand tribute or attack. The computer's unit does what its kind does. Then the
/// map is drawn again, and the unit's turn ends unless it acted in a way that keeps it, or
/// is gone.
#[allow(clippy::too_many_arguments)]
pub fn tribe_village(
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
    x: i16,
    y: i16,
    fonts: PopupFonts,
) -> VillageVisit {
    let mut popup = Popup::default();
    popup_ctor(
        host,
        &mut popup,
        POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    let units_before = game.header.unit_count();
    let village = find_village(game, x, y);
    set_village(game, village);
    let unit = &game.units.records[unit_index as usize];
    let nation = i16::from(unit.owner_nation());
    let kind = unit.kind();
    let tribe_nation = i16::from(game.settlements[game.current.settlement_record].owner());
    let tribe = tribe_nation.wrapping_sub(i16::from(EUROPEAN_NATION_COUNT));
    let visit = Visit {
        unit_index,
        village,
        nation,
        tribe_nation,
        alarm: pissed(&game.tribes, tribe, nation),
        kind,
    };
    let is_person = is_a_person(game, nation);
    if is_person && game.background_music_on == 0 {
        play_the_tribes_music(game, host, clock);
    }
    let action = if is_ship(kind) && is_turned_away(game, host, controls, report, visit, fonts) {
        None
    } else if is_person {
        action_chosen(
            game, host, clock, controls, report, &mut popup, visit, fonts,
        )
    } else {
        action_of_the_computer(game, visit)
    };
    let outcome = match action {
        Some(action) => act(game, host, clock, controls, report, visit, action, fonts),
        None => VillageVisit::EndsTurn,
    };
    draw_map(game, host, controls, report, true, fonts);
    let outcome = if game.header.unit_count() != units_before {
        VillageVisit::KeepsTurn
    } else {
        if outcome == VillageVisit::EndsTurn {
            end_unit_turn(game, unit_index);
        }
        outcome
    };
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
    outcome
}

fn is_a_person(game: &Game, nation: i16) -> bool {
    nation < i16::from(EUROPEAN_NATION_COUNT)
        && is_played_by_a_person(&game.nation_texts, nation, ROUTINE)
}

/// The settlement's anger at the power, read where the original reads it whatever the power.
fn settlement_anger(game: &Game, nation: i16) -> i16 {
    let settlement = game.current.settlement_record as i16;
    let position = field_position::<Settlement>(settlement, settlement::ANGER_OFFSET)
        + i32::from(nation) * settlement::ANGER_ENTRY_BYTES;
    table_i16(&game.settlements, position, ROUTINE)
}

fn play_the_tribes_music(
    game: &mut Game,
    host: &mut (impl CdPlayer + SoundPlayer),
    clock: &mut dyn TickClock,
) {
    let mood = match game.current.tribe_requested {
        FIRST_TRIBE => FIRST_TRIBE_MOOD,
        SECOND_TRIBE => SECOND_TRIBE_MOOD,
        _ => NATIVE_MOOD,
    };
    force_mood(game, host, clock, mood);
}

/// Whether the tribe turns a ship away: one it has not met, or one it is angry at.
fn is_turned_away(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    visit: Visit,
    fonts: PopupFonts,
) -> bool {
    if treaty(game, visit.nation, visit.tribe_nation) & HAS_MET == 0 {
        show_text_dialog_1030_ec0a(game, host, controls, report, SHIPS_UNKNOWN, fonts);
        return true;
    }
    let is_angry =
        visit.alarm >= ALARM_OF_WAR || settlement_anger(game, visit.nation) >= ANGER_AT_SHIPS;
    if !is_angry {
        return false;
    }
    popup_say(game, 0, get_adjective(game, visit.tribe_nation));
    let tribe = game.current.tribe_requested;
    popi(game, host, controls, report, ANGRY_AT_SHIPS, tribe, fonts);
    true
}

fn treaty(game: &Game, nation: i16, other_nation: i16) -> i16 {
    get_treaty(&game.nations, &game.tribes, nation, other_nation)
}

fn attack_of(game: &Game, kind: UnitKind) -> u8 {
    unit_type_byte(&game.unit_types, kind, ATTACK_OFFSET, ROUTINE)
}

fn mission(game: &Game) -> i8 {
    game.settlements[game.current.settlement_record].mission()
}

/// What the computer's unit does: what its kind is for, if it may.
fn action_of_the_computer(game: &mut Game, visit: Visit) -> Option<Action> {
    match visit.kind {
        UnitKind::MISSIONARIES => missionary_action_of_the_computer(game, visit),
        UnitKind::WAGON_TRAIN => Some(Action::Trade),
        UnitKind::SOLDIERS | UnitKind::DRAGOONS | UnitKind::ARTILLERY => Some(Action::Attack),
        UnitKind::SCOUTS => Some(Action::SpeakWithTheChief),
        _ => may_learn_from_the_computer(game, visit).then_some(Action::LiveAmongTheNatives),
    }
}

fn missionary_action_of_the_computer(game: &mut Game, visit: Visit) -> Option<Action> {
    if will_incite(game, visit) {
        return Some(Action::Incite);
    }
    let mission = mission(game);
    if mission < 0 {
        return Some(Action::EstablishMission);
    }
    let is_another_powers = i16::from(mission & MISSION_NATION_MASK) != visit.nation;
    is_another_powers.then_some(Action::DenounceHeresy)
}

/// Whether the computer turns the tribe on the player: where the tribe is at peace with the
/// player and has met them, the player ranks higher, and the power has the gold.
fn will_incite(game: &mut Game, visit: Visit) -> bool {
    let player = game.header.player_nation();
    pissed(&game.tribes, game.current.tribe_requested, player) < ALARM_OF_WAR
        && treaty(game, player, visit.tribe_nation) & HAS_MET != 0
        && rank(game, visit.nation) < rank(game, player)
        && check_gold(&game.nations, visit.nation) >= GOLD_TO_INCITE
        && (rand_range(&mut game.random, 0, INCITING_ROLLS) != 0 || mission(game) >= 0)
}

fn rank(game: &Game, nation: i16) -> u16 {
    *game
        .standings
        .ranks
        .get(nation as usize)
        .unwrap_or_else(|| panic!("{ROUTINE} reads the rank of nation {nation}"))
}

fn may_learn_from_the_computer(game: &Game, visit: Visit) -> bool {
    let specialty = game.units.records[visit.unit_index as usize].specialty().0;
    job_of_unit(game, visit.unit_index) >= 0
        && (specialty == FREE_COLONIST || specialty == INDENTURED_SERVANT)
        && visit.alarm < ALARM_OF_WAR
}

/// What a person chooses after the greeting, from the menu of what the unit can do.
#[allow(clippy::too_many_arguments)]
fn action_chosen(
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
    popup: &mut Popup,
    visit: Visit,
    fonts: PopupFonts,
) -> Option<Action> {
    woodcut(game, host, clock, controls, ENTERING_A_NATIVE_SETTLEMENT);
    popup_say(game, 0, settlement_word(game, ROUTINE));
    popup_say(game, 1, get_name(game, visit.tribe_nation));
    let greeting = greeting(game, visit);
    if visit.alarm >= ALARM_OF_ILL_WILL {
        play_the_tribes_music(game, host, clock);
    }
    show_plain_dialog_1030_ebb7(
        game,
        host,
        controls,
        report,
        popup,
        &greeting,
        PLAIN_DIALOG,
        fonts,
    );
    for (action, line) in menu(game, visit) {
        let font = popup.font;
        popup_item(host, popup, &font, &line, action as i16);
    }
    let answer = popup_run_thunk_1030_ebe7(game, host, controls, popup, report);
    Action::numbered(answer.wrapping_sub(1))
}

/// The name of the greeting's text, which says how the tribe feels about the power.
fn greeting(game: &Game, visit: Visit) -> Vec<u8> {
    let feeling = if visit.alarm >= ALARM_OF_WAR {
        GREETING_AT_WAR
    } else if visit.alarm >= ALARM_OF_ILL_WILL {
        GREETING_OF_ILL_WILL
    } else if visit.alarm >= ALARM_OF_WARINESS
        || settlement_anger(game, visit.nation) >= ANGER_OF_WARINESS
    {
        GREETING_OF_WARINESS
    } else if game.current.tribe_requested == ARAWAKS {
        GREETING_OF_SAVAGES
    } else {
        GREETING_OF_GOOD_WILL
    };
    [GREETING_START, feeling].concat()
}

/// The menu's items in the original's order, each with its line.
fn menu(game: &Game, visit: Visit) -> Vec<(Action, Vec<u8>)> {
    let is_ship = is_ship(visit.kind);
    let attack = attack_of(game, visit.kind);
    let mut actions = Vec::new();
    if visit.kind == UnitKind::WAGON_TRAIN || is_ship {
        actions.push(if visit.alarm < ALARM_OF_WAR {
            Action::Trade
        } else {
            Action::EnterHostile
        });
    }
    if visit.kind == UnitKind::SCOUTS {
        actions.push(Action::SpeakWithTheChief);
    }
    let is_attack_offered = !is_ship && attack >= ARMED_AT_LEAST;
    if is_attack_offered {
        actions.push(Action::Attack);
    }
    let is_at_peace = treaty(game, visit.nation, visit.tribe_nation) & PEACE_TERM != 0;
    if is_at_peace && visit.kind == UnitKind::MISSIONARIES {
        let mission = mission(game);
        if mission < 0 {
            actions.push(Action::EstablishMission);
        } else if i16::from(mission & MISSION_NATION_MASK) != visit.nation {
            actions.push(Action::DenounceHeresy);
        }
        actions.push(Action::Incite);
    } else if is_at_peace {
        let job = job_of_unit(game, visit.unit_index);
        let may_learn = job >= 0
            && attack < ARMED_AT_LEAST
            && visit.kind != UnitKind::SCOUTS
            && job != JOB_THAT_MAY_NOT_LEARN;
        if may_learn {
            actions.push(Action::LiveAmongTheNatives);
        }
        if attack != 0 && !is_ship {
            actions.push(Action::DemandTribute);
        }
    }
    if !is_attack_offered && attack != 0 && !is_ship {
        actions.push(Action::Attack);
    }
    actions.push(Action::Cancel);
    actions
        .into_iter()
        .map(|action| (action, menu_line(game, action)))
        .collect()
}

fn menu_line(game: &Game, action: Action) -> Vec<u8> {
    let line = strings(&game.text_pool, action.word(game));
    if action != Action::DenounceHeresy {
        return line.to_vec();
    }
    assert_fits_a_line(line);
    let mission_nation = i16::from(mission(game) & MISSION_NATION_MASK);
    let name = strings(&game.text_pool, get_name(game, mission_nation));
    let formatted = formatted_with_a_name(line, name);
    assert_fits_a_line(&formatted);
    formatted
}

/// Panics where the original's line buffer would overflow.
fn assert_fits_a_line(line: &[u8]) {
    assert!(
        line.len() < LINE_BYTES,
        "{ROUTINE} writes a line of {} bytes into a buffer of {LINE_BYTES}",
        line.len()
    );
}

/// The line with its one string conversion, near (`%s`) or far (`%Fs`), given the name.
/// Panics for any other conversion, which the game's own text does not use.
fn formatted_with_a_name(line: &[u8], name: &[u8]) -> Vec<u8> {
    const CONVERSIONS: [&[u8]; 2] = [b"%Fs", b"%s"];
    let mut formatted = Vec::new();
    let mut rest = line;
    let mut is_name_given = false;
    while let Some(start) = rest.iter().position(|&byte| byte == b'%') {
        formatted.extend_from_slice(&rest[..start]);
        let conversion = CONVERSIONS
            .into_iter()
            .find(|conversion| rest[start..].starts_with(conversion))
            .filter(|_| !is_name_given)
            .unwrap_or_else(|| {
                panic!(
                    "{ROUTINE} formats a menu line with a conversion it is not given: {:?}",
                    String::from_utf8_lossy(line)
                )
            });
        formatted.extend_from_slice(name);
        is_name_given = true;
        rest = &rest[start + conversion.len()..];
    }
    formatted.extend_from_slice(rest);
    formatted
}

/// Does what was chosen, and says how the visit ends.
#[allow(clippy::too_many_arguments)]
fn act(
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
    visit: Visit,
    action: Action,
    fonts: PopupFonts,
) -> VillageVisit {
    let Visit {
        unit_index,
        village,
        nation,
        tribe_nation,
        ..
    } = visit;
    match action {
        Action::Trade => {
            tribe_trade(
                game,
                host,
                controls,
                report,
                unit_index,
                village,
                nation,
                tribe_nation,
                fonts,
            );
        }
        Action::EnterHostile => {
            let is_destroyed = tribe_hostile(
                game,
                host,
                controls,
                report,
                unit_index,
                village,
                nation,
                tribe_nation,
                fonts,
            );
            if is_destroyed {
                return VillageVisit::KeepsTurn;
            }
        }
        Action::EstablishMission => {
            tribe_mission(
                game,
                host,
                controls,
                report,
                unit_index,
                nation,
                tribe_nation,
                fonts,
            );
            return VillageVisit::KeepsTurn;
        }
        Action::DenounceHeresy => {
            let tribe_nation = tribe_nation as u8;
            tribe_heresy(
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
        Action::Incite => {
            tribe_incite(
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
        Action::SpeakWithTheChief => {
            let is_killed = tribe_camp(
                game,
                host,
                clock,
                controls,
                report,
                unit_index,
                nation,
                tribe_nation,
                fonts,
            );
            if is_killed {
                return VillageVisit::KeepsTurn;
            }
        }
        Action::LiveAmongTheNatives => {
            let only_finds_skill = false;
            tribe_live(
                game,
                host,
                controls,
                report,
                unit_index,
                nation,
                tribe_nation,
                only_finds_skill,
                fonts,
            );
        }
        Action::DemandTribute => {
            tribe_extortion(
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
        Action::Attack => {
            treaty_on(
                &mut game.nations,
                &mut game.tribes,
                nation,
                tribe_nation,
                AT_ARMS,
            );
            return VillageVisit::Attacks;
        }
        Action::Cancel => {}
    }
    VillageVisit::EndsTurn
}

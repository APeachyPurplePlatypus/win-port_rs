//! A tribe's raiding party reaching a colony: whether it gets in, what it takes or burns,
//! what the colony's owner is told, and how the tribe's alarm changes.

use std::cell::RefCell;

use crate::arithmetic::{
    max_int_1020_a887, min_int_1020_a8ad, min_long_1020_a997, min_ptr_1020_b325,
};
use crate::battle_losses::special_kill;
use crate::building::{self, Building};
use crate::colony::{self, Colony};
use crate::colony_facts::{
    base_building, building_level, get_production_class, has_building, job_of_building,
    set_building, ProductionClass,
};
use crate::colony_people::get_job;
use crate::control_chain::Controls;
use crate::current::{set_colony, set_tribe};
use crate::diplomacy::get_treaty;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::job_setting::set_job;
use crate::map_searches::top_unit_in_square;
use crate::message_arguments::{popup_say, set_name_slot_1020_a94a};
use crate::music::{force_music, set_mood};
use crate::nation::{is_played_by_a_person, Nation, EUROPEAN_NATION_COUNT, GOLD_OFFSET};
use crate::nation_words::{get_adjective, get_name};
use crate::popup_text::PopupFonts;
use crate::random::{rand_range, random_activate};
use crate::record::{field_position, table_byte, table_i16, write_table_i16, write_table_i32};
use crate::settlement::{self, Settlement};
use crate::shared_host::SharedHost;
use crate::sound::sound_play;
use crate::text::terminated_text;
use crate::text_dialogs::popm;
use crate::tribe::Tribe;
use crate::tribe_alarm::piss_off;
use crate::unit::UnitKind;
use crate::unit_chain::{any_ship_in_stack, next_unit};
use crate::unit_facts::is_ship;
use crate::unit_type::{unit_type_byte, NAME_OFFSET as KIND_NAME_OFFSET};
use crate::window_classes::ReportWindowParts;
use crate::window_system::mswait_ticks_1020_a9c5;

const ROUTINE: &str = "resolve_raid";

const TRIBE_NAME_SLOT: i16 = 0;
const COLONY_NAME_SLOT: i16 = 1;
const LOSS_SLOT: i16 = 2;
const POWER_SLOT: i16 = 3;
const GOLD_NUMBER: usize = 0;

const STOCKADE: i16 = 0;
const FORT: i16 = 1;
const FORTRESS: i16 = 2;
const WAREHOUSE: i16 = 15;
const WAREHOUSE_EXPANSION: i16 = 16;
const CAPITOL: i16 = 30;
const CAPITOL_EXPANSION: i16 = 31;
/// Each level of stockade adds this much to a colony's defence against a raid.
const DEFENCE_OF_A_STOCKADE_LEVEL: i16 = 3;
const LEAST_DEFENCE: i16 = 1;
/// A person's colony is raided as if the raiders rolled this much more for each level of
/// difficulty past the middle one.
const MIDDLE_DIFFICULTY: i16 = 2;
const EXPLORER_DIFFICULTY: i16 = 1;
/// On the two easiest levels, no building is burnt and no ship sunk in this many turns for
/// each level below the middle one.
const GENTLE_TURNS_PER_LEVEL: i16 = 0x28;
const RAID_ROLL_TOP: i16 = 0xc;
const OUTCOME_ROLL_TOP: i16 = 8;
const BURNING_ROLL_BONUS: i16 = 2;
const COMPUTERS_BURNING_DIFFICULTY: i16 = 1;

const MOST_DRAWS: i16 = 100;
const LAST_GOODS: i16 = 0xf;
const HORSES: i16 = 8;
const MUSKETS: i16 = 15;
/// A tribe with no horses takes them first, half the time, from a colony with more.
const HORSES_WORTH_TAKING: i16 = 0x34;
const LEAST_STORES_TAKEN: i16 = 10;
const MUSKETS_ROLL_TOP: i16 = 0xc8;
const HORSES_GAINED: i16 = 0x19;
const MUSKETS_FOR_A_SECOND_ARM: i16 = 0x32;

const LAST_BUILDING: i16 = 0x29;
/// Buildings a raid never burns: defences, the town hall's line, docks' line and others.
const BUILDINGS_NEVER_BURNT: [i16; 9] = [0x23, 0x27, 0x15, 0x18, 0x1b, 0, 1, 2, 0x20];
/// A building whose line starts here is never burnt.
const UNBURNT_LINE: i16 = 9;
const NO_LESSER_BUILDING: i8 = 0;
const CARPENTER_JOB: i16 = 0xd;

const LEAST_GOLD_TAKEN: i16 = 0x32;
const GOLD_TAKEN_ABOVE_THE_SHARE: i32 = 10;
const MOST_GOLD_DRAWN: i32 = 0x7fff;

const RAID_FIGURE: i16 = 3;
const RESULT_FIGURE: i16 = 5;
const QUIET_MOOD: i16 = 2;
const RAID_TUNE: i16 = 0x32;
const SOUND_OF_STORES_TAKEN: u16 = 0x4f;
const SOUND_OF_BURNING: u16 = 0x53;
const SOUND_OF_AN_EXPLOSION: u16 = 0x4b;
const SOUND_OF_BOARDING: u16 = 0x4d;
const SOUND_OF_GOLD_TAKEN: u16 = 0x4e;
/// The number the original plays for a raid that takes nothing, which names no sound.
const SOUND_OF_NOTHING_TAKEN: u16 = 0x5b;
const TICKS_BETWEEN_SHIP_SOUNDS: i16 = 0xf;

const ALARM_FOR_STORES: i16 = -4;
const ALARM_FOR_A_BUILDING: i16 = -0xc;
const ALARM_FOR_A_SHIP: i16 = -0x10;
const ALARM_FOR_GOLD: i16 = -8;
/// A tribe whose treaty with the power has this bit is not alarmed by its own raids.
const TREATY_WITHOUT_ALARM: i16 = 2;

/// What a raid takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Raid {
    Nothing,
    Stores { goods: i16 },
    Burning { building: i16 },
    Ship { unit: i16 },
    Gold { amount: i32 },
}

/// The original's `resolve_raid`: a raiding party of a tribe (`native`, a nation number)
/// from a settlement reaches a colony. Unless `force` is set, it gets in only by beating the
/// colony's stockade. It then takes stores, burns a building, sinks a ship in port or takes
/// gold, as the dice and the colony's defences allow. The owner is told; the tribe grows
/// more alarmed, and the settlement's anger at the colony's power is spent. The raid reads
/// the time through the host, as the popups it shows do; `clock` is handed on to `set_job`.
#[allow(clippy::too_many_arguments)]
pub fn resolve_raid(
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
    report: &ReportWindowParts,
    native: i16,
    colony: i16,
    settlement: i16,
    force: i16,
    fonts: PopupFonts,
) {
    let tribe = native.wrapping_sub(i16::from(EUROPEAN_NATION_COUNT));
    set_tribe(game, tribe);
    set_colony(game, colony);
    let nation = i16::from(current_colony(game).nation());
    let tribe_name = get_name(game, native);
    popup_say(game, TRIBE_NAME_SLOT, tribe_name);
    let colony_name =
        terminated_text(&current_colony(game).0, colony::NAME_OFFSET, ROUTINE).to_vec();
    set_name_slot_1020_a94a(&mut game.message_arguments, COLONY_NAME_SLOT, &colony_name);
    let is_for_a_person = is_played_by_a_person(&game.nation_texts, nation, ROUTINE);
    let raid = if gets_in(game, host, is_for_a_person) || force != 0 {
        choose_raid(game, host, controls, report, nation, is_for_a_person, fonts)
    } else {
        Raid::Nothing
    };
    let power_adjective = get_adjective(game, nation);
    popup_say(game, POWER_SLOT, power_adjective);
    if !is_for_a_person && raid != Raid::Nothing {
        popm(
            game,
            host,
            controls,
            report,
            b"RAIDWREAK",
            RAID_FIGURE,
            fonts,
        );
    }
    if is_for_a_person {
        if raid == Raid::Nothing {
            set_mood(game, QUIET_MOOD);
        } else {
            play_the_raid_tune(game, host);
        }
    }
    let raid_alarm = match raid {
        Raid::Nothing => {
            if is_for_a_person {
                sound_play(game, host, SOUND_OF_NOTHING_TAKEN);
                popm(
                    game,
                    host,
                    controls,
                    report,
                    b"RAIDNOTHING",
                    RESULT_FIGURE,
                    fonts,
                );
            }
            None
        }
        Raid::Stores { goods } => {
            take_stores(game, host, controls, report, goods, is_for_a_person, fonts)
        }
        Raid::Burning { building } => {
            burn(
                game,
                host,
                clock,
                controls,
                report,
                building,
                is_for_a_person,
                fonts,
            );
            Some(ALARM_FOR_A_BUILDING)
        }
        Raid::Ship { unit } => {
            sink(game, host, controls, report, unit, is_for_a_person, fonts);
            Some(ALARM_FOR_A_SHIP)
        }
        Raid::Gold { amount } => {
            take_gold(
                game,
                host,
                controls,
                report,
                nation,
                amount,
                is_for_a_person,
                fonts,
            );
            Some(ALARM_FOR_GOLD)
        }
    };
    if let Some(alarm) = raid_alarm {
        alarm_the_tribe(game, host, controls, report, tribe, nation, alarm, fonts);
    }
    spend_the_settlements_anger(game, settlement, nation);
}

fn play_the_raid_tune(game: &mut Game, host: &mut (impl CdPlayer + SoundPlayer + TickClock)) {
    let shared = RefCell::new(host);
    force_music(
        game,
        &mut SharedHost(&shared),
        &mut SharedHost(&shared),
        RAID_TUNE,
    );
}

fn gets_in(game: &mut Game, host: &mut dyn TickClock, is_for_a_person: bool) -> bool {
    let stockade_levels = building_level(game, STOCKADE);
    let defence =
        LEAST_DEFENCE.wrapping_add(stockade_levels.wrapping_mul(DEFENCE_OF_A_STOCKADE_LEVEL));
    random_activate(&mut game.random, host);
    let mut roll = rand_range(&mut game.random, 0, RAID_ROLL_TOP).wrapping_sub(1);
    if is_for_a_person {
        roll = roll.wrapping_add(difficulty(game) - MIDDLE_DIFFICULTY);
    }
    roll >= defence
}

#[allow(clippy::too_many_arguments)]
fn choose_raid(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &ReportWindowParts,
    nation: i16,
    is_for_a_person: bool,
    fonts: PopupFonts,
) -> Raid {
    match raid_kind(game, is_for_a_person) {
        RaidKind::Stores => choose_stores(game),
        RaidKind::Burning => choose_building(game),
        RaidKind::Ship => choose_ship(game, host, controls, report, fonts),
        RaidKind::Gold => choose_gold(game, nation),
        RaidKind::Nothing => Raid::Nothing,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RaidKind {
    Nothing,
    Stores,
    Burning,
    Ship,
    Gold,
}

fn raid_kind(game: &mut Game, is_for_a_person: bool) -> RaidKind {
    let mut kind = match rand_range(&mut game.random, 1, 4) {
        1 => RaidKind::Stores,
        2 => RaidKind::Burning,
        3 => RaidKind::Ship,
        _ => RaidKind::Gold,
    };
    let difficulty = difficulty(game);
    let gentle_turns = (MIDDLE_DIFFICULTY - difficulty).wrapping_mul(GENTLE_TURNS_PER_LEVEL);
    let is_gentle = gentle_turns > game.header.turn_counter() && difficulty <= EXPLORER_DIFFICULTY;
    if is_gentle && (kind == RaidKind::Burning || kind == RaidKind::Ship) {
        kind = RaidKind::Nothing;
    }
    if kind == RaidKind::Burning {
        let burning_difficulty = if is_for_a_person {
            difficulty
        } else {
            COMPUTERS_BURNING_DIFFICULTY
        };
        if rand_range(&mut game.random, 0, OUTCOME_ROLL_TOP)
            > burning_difficulty + BURNING_ROLL_BONUS
        {
            kind = RaidKind::Stores;
        }
        if has_building(game, FORT) != 0 {
            kind = RaidKind::Stores;
        }
    }
    if kind == RaidKind::Gold && has_building(game, STOCKADE) != 0 {
        kind = RaidKind::Stores;
    }
    if kind == RaidKind::Ship && has_building(game, FORTRESS) != 0 {
        kind = RaidKind::Nothing;
    }
    if kind == RaidKind::Stores
        && has_building(game, STOCKADE) != 0
        && rand_range(&mut game.random, 0, OUTCOME_ROLL_TOP) > difficulty
    {
        kind = RaidKind::Nothing;
    }
    kind
}

fn choose_stores(game: &mut Game) -> Raid {
    let mut draws: i16 = 0;
    let mut goods;
    loop {
        draws += 1;
        goods = rand_range(&mut game.random, 0, LAST_GOODS);
        let has_no_horses = current_tribe(game).horse_herds() == 0;
        if has_no_horses
            && draws == 1
            && stock(game, goods) > HORSES_WORTH_TAKING
            && rand_range(&mut game.random, 0, 1) == 0
        {
            goods = HORSES;
        }
        if goods == MUSKETS {
            // BUG(1995) B115: the draw meant to keep raiders off muskets decides nothing.
            let _ = rand_range(&mut game.random, 0, MUSKETS_ROLL_TOP);
        }
        if draws >= MOST_DRAWS || stock(game, goods) >= LEAST_STORES_TAKEN {
            break;
        }
    }
    if draws >= MOST_DRAWS {
        return Raid::Nothing;
    }
    Raid::Stores { goods }
}

fn choose_building(game: &mut Game) -> Raid {
    let item = i16::from(current_colony(game).construction_item() as i8);
    let is_building_built = get_production_class(item).class == ProductionClass::Building;
    let mut draws: i16 = 0;
    let mut building;
    let mut may_burn;
    loop {
        draws += 1;
        building = rand_range(&mut game.random, 0, LAST_BUILDING);
        may_burn = may_be_burnt(game, building, is_building_built, item);
        let is_drawn_again = has_building(game, building) == 0 || !may_burn;
        if draws >= MOST_DRAWS || !is_drawn_again {
            break;
        }
    }
    if draws >= MOST_DRAWS || !may_burn {
        return Raid::Nothing;
    }
    Raid::Burning {
        building: highest_level_built(game, building),
    }
}

fn may_be_burnt(game: &Game, building: i16, is_building_built: bool, item: i16) -> bool {
    let line = base_building(game, building);
    let is_line_being_built = is_building_built && line == base_building(game, item);
    line != UNBURNT_LINE && !is_line_being_built && !BUILDINGS_NEVER_BURNT.contains(&building)
}

fn highest_level_built(game: &Game, building: i16) -> i16 {
    let mut highest = building;
    loop {
        let greater = building_byte(game, highest, building::GREATER_BUILDING_OFFSET) as i8;
        let greater = i16::from(greater);
        if greater < 0 || has_building(game, greater) == 0 {
            return highest;
        }
        highest = greater;
    }
}

fn choose_ship(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &ReportWindowParts,
    fonts: PopupFonts,
) -> Raid {
    let colony = current_colony(game);
    let (x, y) = (i16::from(colony.x()), i16::from(colony.y()));
    let mut unit = top_unit_in_square(game, host, controls, report, x, y, fonts);
    if !any_ship_in_stack(&game.units, unit) {
        return Raid::Nothing;
    }
    while !is_ship(unit_kind(game, unit)) {
        unit = next_unit(&game.units, unit);
    }
    Raid::Ship { unit }
}

fn choose_gold(game: &mut Game, nation: i16) -> Raid {
    let treasury = gold(game, nation);
    let population = i32::from(current_colony(game).population());
    let power_population = i32::from(power_population(game, nation));
    let share = population
        .wrapping_mul(treasury)
        .wrapping_div(power_population + 1)
        .wrapping_add(GOLD_TAKEN_ABOVE_THE_SHARE);
    let most = min_long_1020_a997(share, MOST_GOLD_DRAWN);
    let amount = i32::from(rand_range(&mut game.random, LEAST_GOLD_TAKEN, most as i16));
    if treasury < amount || amount < i32::from(LEAST_GOLD_TAKEN) {
        return Raid::Nothing;
    }
    Raid::Gold { amount }
}

#[allow(clippy::too_many_arguments)]
fn take_stores(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &ReportWindowParts,
    goods: i16,
    is_for_a_person: bool,
    fonts: PopupFonts,
) -> Option<i16> {
    let stock_before = stock(game, goods);
    if stock_before == 0 {
        return None;
    }
    let goods_name = game.goods_name_words[goods as usize];
    popup_say(game, LOSS_SLOT, goods_name);
    let half = stock_before >> 1;
    let least = *min_ptr_1020_b325(&LEAST_STORES_TAKEN, &half);
    let amount = rand_range(&mut game.random, least, half);
    let amount = max_int_1020_a887(1, min_int_1020_a8ad(amount, stock_before));
    set_stock(game, goods, stock_before.wrapping_sub(amount));
    if is_for_a_person {
        sound_play(game, host, SOUND_OF_STORES_TAKEN);
        popm(
            game,
            host,
            controls,
            report,
            b"RAIDSTORES",
            RESULT_FIGURE,
            fonts,
        );
    }
    let tribe = current_tribe_mut(game);
    if goods == HORSES {
        tribe.set_horse_herds(tribe.horse_herds().wrapping_add(1));
        tribe.set_horses(tribe.horses().wrapping_add(HORSES_GAINED));
    }
    if goods == MUSKETS {
        tribe.set_muskets(tribe.muskets().wrapping_add(1));
        if amount >= MUSKETS_FOR_A_SECOND_ARM {
            tribe.set_muskets(tribe.muskets().wrapping_add(1));
        }
    }
    Some(ALARM_FOR_STORES)
}

#[allow(clippy::too_many_arguments)]
fn burn(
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
    report: &ReportWindowParts,
    building: i16,
    is_for_a_person: bool,
    fonts: PopupFonts,
) {
    say_building(game, building);
    match building {
        WAREHOUSE => {
            let warehouses = take_one_level(game, colony::WAREHOUSE_LEVEL_OFFSET);
            if warehouses == 0 {
                set_building(game, WAREHOUSE, false);
            } else {
                say_building(game, WAREHOUSE_EXPANSION);
            }
        }
        CAPITOL => {
            let capitols = take_one_level(game, colony::CAPITOL_LEVEL_OFFSET);
            if capitols == 0 {
                set_building(game, CAPITOL, false);
            }
            say_building(game, CAPITOL_EXPANSION);
        }
        _ => {
            let lesser = building_byte(game, building, building::LESSER_BUILDING_OFFSET) as i8;
            if lesser < NO_LESSER_BUILDING {
                send_workers_to_carpentry(game, host, clock, controls, report, building, fonts);
            }
            set_building(game, building, false);
        }
    }
    if is_for_a_person {
        sound_play(game, host, SOUND_OF_BURNING);
        popm(
            game,
            host,
            controls,
            report,
            b"RAIDBURN",
            RESULT_FIGURE,
            fonts,
        );
    }
}

fn take_one_level(game: &mut Game, level_offset: usize) -> u8 {
    let level = &mut current_colony_mut(game).0[level_offset];
    *level = level.wrapping_sub(1);
    *level
}

fn send_workers_to_carpentry(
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
    report: &ReportWindowParts,
    building: i16,
    fonts: PopupFonts,
) {
    let job = job_of_building(&game.job_of_building, building);
    if job < 0 {
        return;
    }
    let mut person = 0;
    while person < i16::from(current_colony(game).population()) {
        if get_job(game, person) == job {
            set_job(
                game,
                host,
                clock,
                controls,
                report,
                person,
                CARPENTER_JOB,
                fonts,
            );
        }
        person += 1;
    }
}

fn sink(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &ReportWindowParts,
    unit: i16,
    is_for_a_person: bool,
    fonts: PopupFonts,
) {
    let kind = unit_kind(game, unit);
    let kind_name = i16::from_le_bytes([
        unit_type_byte(&game.unit_types, kind, KIND_NAME_OFFSET, ROUTINE),
        unit_type_byte(&game.unit_types, kind, KIND_NAME_OFFSET + 1, ROUTINE),
    ]);
    popup_say(game, LOSS_SLOT, kind_name);
    if is_for_a_person {
        sound_play(game, host, SOUND_OF_AN_EXPLOSION);
        mswait_ticks_1020_a9c5(host, TICKS_BETWEEN_SHIP_SOUNDS);
        sound_play(game, host, SOUND_OF_BOARDING);
        popm(
            game,
            host,
            controls,
            report,
            b"RAIDSHIP",
            RESULT_FIGURE,
            fonts,
        );
    }
    let record = &game.units.records[unit as usize];
    let (x, y) = (i16::from(record.x()), i16::from(record.y()));
    special_kill(game, host, controls, report, unit, -1, true, x, y, fonts);
}

#[allow(clippy::too_many_arguments)]
fn take_gold(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &ReportWindowParts,
    nation: i16,
    amount: i32,
    is_for_a_person: bool,
    fonts: PopupFonts,
) {
    game.message_arguments.numbers[GOLD_NUMBER] = amount;
    let left = gold(game, nation).wrapping_sub(amount);
    let position = field_position::<Nation>(nation, GOLD_OFFSET);
    write_table_i32(&mut game.nations, position, left, ROUTINE);
    if is_for_a_person {
        sound_play(game, host, SOUND_OF_GOLD_TAKEN);
        popm(
            game,
            host,
            controls,
            report,
            b"RAIDGOLD",
            RESULT_FIGURE,
            fonts,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn alarm_the_tribe(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &ReportWindowParts,
    tribe: i16,
    nation: i16,
    alarm: i16,
    fonts: PopupFonts,
) {
    let treaty = get_treaty(
        &game.nations,
        &game.tribes,
        game.current.tribe_nation,
        nation,
    );
    if treaty & TREATY_WITHOUT_ALARM == 0 {
        piss_off(game, host, controls, report, tribe, nation, alarm, fonts);
    }
}

fn spend_the_settlements_anger(game: &mut Game, settlement: i16, nation: i16) {
    let position = field_position::<Settlement>(settlement, settlement::ANGER_OFFSET)
        + i32::from(nation) * settlement::ANGER_ENTRY_BYTES;
    write_table_i16(&mut game.settlements, position, 0, ROUTINE);
}

fn say_building(game: &mut Game, building: i16) {
    let position = field_position::<Building>(building, building::NAME_OFFSET);
    let name = table_i16(&game.buildings, position, ROUTINE);
    popup_say(game, LOSS_SLOT, name);
}

fn building_byte(game: &Game, building: i16, field_offset: usize) -> u8 {
    let position = field_position::<Building>(building, field_offset);
    table_byte(&game.buildings, position, ROUTINE)
}

fn difficulty(game: &Game) -> i16 {
    i16::from(game.header.difficulty())
}

fn unit_kind(game: &Game, unit: i16) -> UnitKind {
    let record = usize::try_from(unit)
        .ok()
        .and_then(|record| game.units.records.get(record))
        .unwrap_or_else(|| panic!("{ROUTINE} reads unit {unit}, outside the unit table"));
    record.kind()
}

fn gold(game: &Game, nation: i16) -> i32 {
    let position = field_position::<Nation>(nation, GOLD_OFFSET);
    let low = table_i16(&game.nations, position, ROUTINE) as u16;
    let high = table_i16(&game.nations, position + 2, ROUTINE);
    (i32::from(high) << 16) | i32::from(low)
}

fn power_population(game: &Game, nation: i16) -> u8 {
    *game
        .standings
        .populations
        .get(nation as usize)
        .unwrap_or_else(|| panic!("{ROUTINE} reads the population of nation {nation}"))
}

fn current_colony(game: &Game) -> &Colony {
    &game.colonies[game.current.colony_record]
}

fn current_colony_mut(game: &mut Game) -> &mut Colony {
    &mut game.colonies[game.current.colony_record]
}

fn current_tribe(game: &Game) -> &Tribe {
    &game.tribes[game.current.tribe_record]
}

fn current_tribe_mut(game: &mut Game) -> &mut Tribe {
    &mut game.tribes[game.current.tribe_record]
}

fn stock(game: &Game, goods: i16) -> i16 {
    let at = stock_position(goods);
    let record = &current_colony(game).0;
    i16::from_le_bytes([record[at], record[at + 1]])
}

fn set_stock(game: &mut Game, goods: i16, stock: i16) {
    let at = stock_position(goods);
    current_colony_mut(game).0[at..at + 2].copy_from_slice(&stock.to_le_bytes());
}

fn stock_position(goods: i16) -> usize {
    colony::STOCK_OFFSET + goods as usize * 2
}

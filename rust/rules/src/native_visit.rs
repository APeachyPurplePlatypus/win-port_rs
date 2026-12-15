//! A native unit calling on a European colony or wagon train: the tribe's first meeting
//! with the power, and after it the village's begging, its gifts and its demands.

use crate::allied_landing::{LandingHost, LandingWindows};
use crate::arithmetic::{max_int_1030_ead6, max_ptr_1030_f4a6, min_int_1030_eb20, sort_16x16};
use crate::cargo::{get_cargo, get_cargo_amount, unload_cargo};
use crate::colony::NAME_OFFSET;
use crate::colony_facts::get_warehouse;
use crate::control_chain::Controls;
use crate::current::{set_colony, set_tribe, set_village};
use crate::data_words::SettlementLevel;
use crate::diplomacy::{get_treaty, treaty_on};
use crate::game::Game;
use crate::host::TickClock;
use crate::map_icon_slide::map_win_slide_icon;
use crate::map_planes::is_village;
use crate::map_redraw::{draw_map_region, force_map, set_center};
use crate::map_searches::{find_colony, top_unit_in_square};
use crate::message_arguments::{
    popup_say, set_name_slot, set_text_arg_b_1030_eb6a, set_text_arg_i_1030_eb46,
};
use crate::music::{force_mood, set_mood};
use crate::nation::{is_played_by_a_person, EUROPEAN_NATION_COUNT};
use crate::nation_words::{get_adjective, get_name};
use crate::native_trade::indian_supply_and_demand;
use crate::random::rand_range;
use crate::record::{field_position, table_i16, write_table_i16};
use crate::settlement::{self, Settlement};
use crate::stack::stack_check;
use crate::text::terminated_text;
use crate::text_dialogs::popi;
use crate::tribe::{pissed, set_anger};
use crate::tribe_alarm::piss_off;
use crate::tribe_peace::indian_make_peace;
use crate::unit::{Specialty, UnitKind};
use crate::unit_creation::create_unit;
use crate::unit_facts::{is_armed, is_horse};
use crate::unit_turn::end_unit_turn;
use crate::woodcut_showing::woodcut;

const ROUTINE: &str = "negotiate_tribe";

/// The term a power and a tribe hold once they have met.
const MET_TERM: i16 = 0x20;
/// The most alarm a tribe keeps at a power it meets for the first time.
const ALARM_ON_MEETING: i16 = 0x14;
const ALARM_OF_A_SHUNNING: i16 = 100;
/// From this alarm on the tribe is hostile and makes no call.
const ALARM_OF_HOSTILITY: i16 = 0x4b;
/// From this alarm on a generous tribe gives nothing and is content instead.
const ALARM_THAT_HOLDS_BACK_GIFTS: i16 = 0x32;
/// Alarm above this is spent on every gift's calming before it counts towards generosity.
const ALARM_FORGIVEN: i16 = 0x19;
const ALARM_WEIGHT_AGAINST_GIFTS: u32 = 2;
const HIGHEST_GIFT_ROLL: i16 = 0x148;
/// From this anger on a village is angry, and its anger past this is set against a roll.
const ANGER_OF_A_GRUDGE: i16 = 0x80;
const HIGHEST_GRUDGE_ROLL: i16 = 0x80;
/// A calming never leaves the tribe's alarm above this.
const ALARM_KEPT_AFTER_CALMING: i16 = 0x46;
const CALMING_STEP: i16 = 5;

const MOOD_DEMANDED: i16 = 1;
const MOOD_CONTENT: i16 = 2;
const MOOD_FORGOTTEN: i16 = 0;

const SHUNNED: i16 = 2;
const GIVEN: i16 = 2;
const HANDED_OVER: i16 = 1;

const FIRST_GREAT_TRIBE: i16 = 0;
const SECOND_GREAT_TRIBE: i16 = 1;
const GREAT_TRIBES: i16 = 2;
const TUNE_OF_THE_FIRST_GREAT_TRIBE: i16 = 7;
const TUNE_OF_THE_SECOND_GREAT_TRIBE: i16 = 6;
const TUNE_OF_THE_NATIVES: i16 = 5;
/// Until this turn the tune of a meeting with a lesser tribe waits for the one playing.
const TURN_OF_PLAIN_MEETINGS: i16 = 0x14;
const WOODCUT_OF_THE_FIRST_GREAT_TRIBE: i16 = 5;
const WOODCUT_OF_THE_SECOND_GREAT_TRIBE: i16 = 4;
const WOODCUT_OF_THE_NATIVES: i16 = 3;
/// The tune of the natives is queued on one roll in nine as their unit arrives.
const HIGHEST_TUNE_ROLL: i16 = 8;

/// A unit condition flag: the unit does not call on anyone.
const KEEPS_TO_ITSELF_FLAG: u8 = 8;
const DIRECTION_REVERSED: i16 = 4;

const FOOD: usize = 0;
const SILVER: usize = 7;
const HORSES: usize = 8;
const MUSKETS: usize = 15;
const GOODS_KIND_COUNT: usize = 16;
/// The resource values whose bytes the original reads as the name of goods -1.
const WORD_BEFORE_GOODS_NAMES: usize = 12;
/// Stands for the high byte of a drag rectangle's bottom edge, small on a screen of 480 rows.
const VALUE_BEFORE_THE_GOODS_VALUES: i16 = 0;
const SPAIN: i16 = 2;
/// A village begs when its colony has this much food, for half of it.
const FOOD_WORTH_BEGGING_FOR: i16 = 0x4b;
const HIGHEST_BEGGING_ROLL: i16 = 100;
const BEGGING_CALMS_BY: i16 = 5;
/// A gift of food fills a colony with no more than this up to `FOOD_WORTH_BEGGING_FOR`.
const FOOD_OF_A_HUNGRY_COLONY: i16 = 0x19;
const CAPITAL_FACTOR: i16 = 2;

const MISSION_POWER_MASK: i8 = 0x0f;
const MISSION_EXPERT_FLAG: i8 = 0x10;
const CONVERSION_CHANCE_ABOVE_LEVEL: i16 = 2;
const HIGHEST_CONVERSION_ROLL: i16 = 0xf;
const CONVERT: Specialty = Specialty(0x1b);

/// Goods the colony has within this much of its warehouse are given last.
const ROOM_KEPT_FOR_GIFTS: i16 = 10;
const LAST_PLACE_FOR_GIFTS: i16 = 1;
const HIGHEST_GIFT_PLACE_ROLL: i16 = 3;
const LEVEL_THAT_GIVES_SILVER: u8 = 2;
const GIFT_ABOVE_PRICE: i16 = 5;
const GIFT_VALUE_SCALE: i16 = 100;
const LARGEST_GIFT: i16 = 100;
const SMALLEST_GIFT: i16 = 5;
const SMALLEST_GIFT_IN_ROOM: i16 = 2;

const MOST_OF_A_STOCK_DEMANDED: i16 = 100;
const HERDS_THAT_SATE_THE_WANT_OF_HORSES: i16 = 10;
const LEVELS_THAT_RAISE_THE_WANT_OF_MUSKETS: i16 = 4;
const LOWEST_MUSKET_WANT_ROLL: i16 = 1;
const HIGHEST_MUSKET_WANT_ROLL: i16 = 4;
const PERCENT: i16 = 100;
const CALMING_PER_VALUE: i16 = 4;
const ANGER_OF_A_REFUSAL: i16 = 0x80;
/// Units the computer's colony counts before giving in to a demand.
const DEFENDERS_TALLY: i16 = 0xa;
const HORSES_OF_A_HERD: i16 = 0x32;
const HORSE_KINDS_ABOVE: u8 = 2;

const SLIDE_FLAGS: i16 = 0xc0;
const REGION_DRAWN: i16 = 2;

const SETTLEMENTS_WORD_OFFSET: usize = 4;
const FIRST_NAME: i16 = 0;
const SECOND_NAME: i16 = 1;
const THIRD_NAME: i16 = 2;
const FOURTH_NAME: i16 = 3;
const FIRST_NUMBER: i16 = 0;
const SECOND_NUMBER: i16 = 1;

/// Who calls on whom: the unit that moved, the native unit, the European colony and wagon
/// train it calls on where there are any, and the step it takes between their squares.
struct Call {
    mover: i16,
    native: i16,
    colony: i16,
    wagon: i16,
    from: (i16, i16),
    to: (i16, i16),
}

/// How the village feels towards the power when its unit calls.
struct Feeling {
    is_generous: bool,
    gives_a_gift: bool,
}

/// The original's `negotiate_tribe`: a unit of the tribe whose nation number is
/// `tribe_nation` steps in `direction` towards a unit of `nation`, or that unit towards it.
/// A tribe that has never met the power meets it: a person playing the power is offered
/// peace. Otherwise, unless the village of the native unit is hostile or bears a grudge,
/// it begs the colony for food, gives it a convert, food or goods, or demands the goods it
/// values most of the colony, or the cargo of the wagon train. Gives whether anything came
/// of the visit; then a native unit's turn is over.
#[allow(clippy::too_many_arguments)]
pub fn negotiate_tribe(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    nation: i16,
    tribe_nation: i16,
    unit_index: i16,
    direction: i16,
) -> bool {
    set_tribe(
        game,
        tribe_nation.wrapping_sub(i16::from(EUROPEAN_NATION_COUNT)),
    );
    let tribe = game.current.tribe_requested;
    let tension = pissed(&game.tribes, tribe, nation);
    let treaty = get_treaty(&game.nations, &game.tribes, nation, tribe_nation);
    let has_acted = if treaty & MET_TERM == 0 {
        meet_the_power(
            game,
            host,
            clock,
            controls,
            windows,
            nation,
            tribe_nation,
            unit_index,
        );
        true
    } else {
        call_on_the_power(
            game,
            host,
            clock,
            controls,
            windows,
            nation,
            tribe_nation,
            unit_index,
            direction,
            tension,
        )
    };
    let is_native = game.units.records[unit_index as usize].owner_nation() >= EUROPEAN_NATION_COUNT;
    if has_acted && is_native {
        end_unit_turn(game, unit_index);
    }
    has_acted
}

/// The tribe meets the power: they count as met, the tribe's alarm at it is cut down, and
/// a person playing the power hears the tribe's tune, sees the woodcut and is offered peace.
/// Peace refused alarms the tribe; either way the tribe is content with the power.
#[allow(clippy::too_many_arguments)]
fn meet_the_power(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    nation: i16,
    tribe_nation: i16,
    unit_index: i16,
) {
    let (report, fonts) = (&mut *windows.report, windows.fonts);
    treaty_on(
        &mut game.nations,
        &mut game.tribes,
        nation,
        tribe_nation,
        MET_TERM,
    );
    let tribe = game.current.tribe_requested;
    let alarm = min_int_1030_eb20(pissed(&game.tribes, tribe, nation), ALARM_ON_MEETING);
    set_anger(&mut game.tribes, tribe, nation, alarm, ROUTINE);
    popup_say(game, FIRST_NAME, get_adjective(game, tribe_nation));
    popup_say(game, SECOND_NAME, settlements_word(game));
    let settlement_count = game.tribe_settlement_counts[tribe as usize];
    set_text_arg_b_1030_eb6a(&mut game.message_arguments, FIRST_NUMBER, settlement_count);
    let answer = if is_played_by_a_person(&game.nation_texts, nation, ROUTINE) {
        let tune = tribe_tune(tribe);
        let is_played_at_once = game.header.turn_counter() >= TURN_OF_PLAIN_MEETINGS
            || game.background_music_on == 0
            || tribe < GREAT_TRIBES;
        if is_played_at_once {
            force_mood(game, host, clock, tune);
        } else {
            set_mood(game, tune);
        }
        let unit = game.units.records[unit_index as usize];
        force_map(
            game,
            host,
            controls,
            report,
            i16::from(unit.x()),
            i16::from(unit.y()),
            fonts,
        );
        woodcut(game, host, clock, controls, tribe_woodcut(tribe));
        popi(game, host, controls, report, b"INDIANWELCOME", tribe, fonts)
    } else {
        HANDED_OVER
    };
    if answer == SHUNNED {
        piss_off(
            game,
            host,
            controls,
            report,
            tribe,
            nation,
            ALARM_OF_A_SHUNNING,
            fonts,
        );
        popup_say(game, FIRST_NAME, get_name(game, tribe_nation));
        popi(game, host, controls, report, b"INDIANSHUN", tribe, fonts);
    } else {
        indian_make_peace(game, host, controls, report, nation, tribe_nation, fonts);
    }
    set_tribe_mood(game, nation, MOOD_CONTENT);
}

/// A call after the meeting: the native unit's village begs, gives or demands, as it feels.
/// Gives whether anything came of it.
#[allow(clippy::too_many_arguments)]
fn call_on_the_power(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    nation: i16,
    tribe_nation: i16,
    unit_index: i16,
    direction: i16,
    tension: i16,
) -> bool {
    let Some(call) = find_the_call(game, host, controls, windows, unit_index, direction) else {
        return false;
    };
    let home = game.units.records[call.native as usize].home();
    if home < 0 {
        return false;
    }
    set_village(game, i16::from(home));
    let Some(feeling) = feeling_of_the_village(game, nation, tension) else {
        return false;
    };
    if is_played_by_a_person(&game.nation_texts, nation, ROUTINE) && call.colony >= 0 {
        show_the_arrival(game, host, controls, windows, &call);
    }
    indian_supply_and_demand(game);

    let mut gives_a_gift = feeling.gives_a_gift;
    let mut has_begged = false;
    let mut has_acted = false;
    let hunger = game.village_prices.paid[FOOD].wrapping_sub(game.village_prices.asked[FOOD]);
    if hunger > 0 && call.colony >= 0 {
        match beg_for_food(
            game,
            host,
            controls,
            windows,
            nation,
            tribe_nation,
            &call,
            &feeling,
            hunger,
        ) {
            Begging::NotDone => {}
            Begging::Given => {
                has_acted = true;
                has_begged = true;
                let highest_roll = difficulty(game);
                if !gives_a_gift && rand_range(&mut game.random, 0, highest_roll) != 0 {
                    return true;
                }
                gives_a_gift = true;
                set_tribe_mood(game, nation, MOOD_CONTENT);
            }
            Begging::Refused => {
                has_acted = true;
                if gives_a_gift {
                    return true;
                }
            }
        }
    }
    if gives_a_gift {
        let has_given = give_a_gift(
            game,
            host,
            clock,
            controls,
            windows,
            nation,
            tribe_nation,
            &call,
            has_begged,
        );
        return has_given || has_acted;
    }
    let has_demanded = make_a_demand(
        game,
        host,
        clock,
        controls,
        windows,
        nation,
        tribe_nation,
        call,
    );
    has_demanded || has_acted
}

/// Who calls on whom. A European unit's call goes on only when the top unit where it steps
/// is a wagon train: the unit is taken as the wagon train, and the unit where it steps as
/// the caller, stepping back. A native unit calls on the colony and the wagon train where it
/// steps. A unit that keeps to itself, or stands in a native settlement, calls on nobody.
fn find_the_call(
    game: &mut Game,
    host: &mut impl LandingHost,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    unit_index: i16,
    direction: i16,
) -> Option<Call> {
    let (report, fonts) = (&mut *windows.report, windows.fonts);
    let unit = game.units.records[unit_index as usize];
    let from = (i16::from(unit.x()), i16::from(unit.y()));
    let to = step(game, from, direction);
    if unit.condition_flags() & KEEPS_TO_ITSELF_FLAG != 0 {
        return None;
    }
    if is_village(game, from.0, from.1) >= 0 {
        return None;
    }
    let top = top_unit_in_square(game, host, controls, report, to.0, to.1, fonts);
    let is_wagon_on_top =
        top >= 0 && game.units.records[top as usize].kind() == UnitKind::WAGON_TRAIN;
    let mut call = if unit.owner_nation() < EUROPEAN_NATION_COUNT {
        // The original reads the kind of the record before the unit table when the square
        // is empty; either way the call goes no further.
        if !is_wagon_on_top {
            return None;
        }
        Call {
            mover: unit_index,
            native: top,
            colony: -1,
            wagon: unit_index,
            from,
            to,
        }
    } else {
        Call {
            mover: unit_index,
            native: unit_index,
            colony: find_colony(game, host, controls, report, to.0, to.1, fonts),
            wagon: if is_wagon_on_top { top } else { -1 },
            from,
            to,
        }
    };
    let caller_direction = if call.native == unit_index {
        direction
    } else {
        direction ^ DIRECTION_REVERSED
    };
    let caller = game.units.records[call.native as usize];
    call.from = (i16::from(caller.x()), i16::from(caller.y()));
    call.to = step(game, call.from, caller_direction);
    Some(call)
}

/// How the village feels, or `None` when it makes no call: hostile, or angry and its grudge
/// beats a roll. An angry village, or a tribe that made a demand last time, is angry. A
/// village whose alarm and anger fall short of a roll is generous, and a generous village
/// gives a gift unless it is angry or the alarm holds it back, which leaves the tribe
/// content instead.
fn feeling_of_the_village(game: &mut Game, nation: i16, tension: i16) -> Option<Feeling> {
    let anger = village_anger(game, nation);
    let is_angry = anger >= ANGER_OF_A_GRUDGE || tribe_mood(game, nation) == MOOD_DEMANDED;
    if tension >= ALARM_OF_HOSTILITY {
        return None;
    }
    if is_angry {
        let roll = rand_range(&mut game.random, 1, HIGHEST_GRUDGE_ROLL);
        if anger.wrapping_sub(ANGER_OF_A_GRUDGE) > roll {
            return None;
        }
    }
    let roll = rand_range(&mut game.random, 1, HIGHEST_GIFT_ROLL);
    let alarm_past_forgiven = tension.wrapping_sub(ALARM_FORGIVEN);
    let alarm_counted = *max_ptr_1030_f4a6(&alarm_past_forgiven, &0);
    let reluctance = (alarm_counted << ALARM_WEIGHT_AGAINST_GIFTS).wrapping_add(anger);
    let is_generous = reluctance <= roll;
    let mut gives_a_gift = is_generous && !is_angry;
    if gives_a_gift && tension >= ALARM_THAT_HOLDS_BACK_GIFTS {
        gives_a_gift = false;
        set_tribe_mood(game, nation, MOOD_CONTENT);
    }
    Some(Feeling {
        is_generous,
        gives_a_gift,
    })
}

/// A person playing the power sees the native unit come to the colony, and now and then
/// the natives' tune is queued.
fn show_the_arrival(
    game: &mut Game,
    host: &mut impl LandingHost,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    call: &Call,
) {
    slide_the_mover(game, host, controls, windows, call);
    if rand_range(&mut game.random, 0, HIGHEST_TUNE_ROLL) == 0 {
        let tune = tribe_tune(game.current.tribe_requested);
        set_mood(game, tune);
    }
}

/// The unit that moved slides along the native unit's step, which the map is centred on.
fn slide_the_mover(
    game: &mut Game,
    host: &mut impl LandingHost,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    call: &Call,
) {
    let (report, fonts) = (&mut *windows.report, windows.fonts);
    set_center(
        game, host, controls, report, call.to.0, call.to.1, false, fonts,
    );
    map_win_slide_icon(
        game,
        host,
        controls,
        report,
        windows.mini_map,
        call.mover,
        SLIDE_FLAGS,
        call.from,
        call.to,
        fonts,
    );
    draw_map_region(
        game,
        host,
        controls,
        report,
        windows.mini_map,
        call.to.0,
        call.to.1,
        REGION_DRAWN,
        REGION_DRAWN,
        true,
        fonts,
    );
}

enum Begging {
    NotDone,
    Given,
    Refused,
}

/// A hungry village begs a colony with food enough for half of it, on a roll under its
/// hunger. Given, the food calms the village and the tribe; refused, the village's anger
/// grows by half and the tribe's alarm rises, less for a generous village.
#[allow(clippy::too_many_arguments)]
fn beg_for_food(
    game: &mut Game,
    host: &mut impl LandingHost,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    nation: i16,
    tribe_nation: i16,
    call: &Call,
    feeling: &Feeling,
    hunger: i16,
) -> Begging {
    let fonts = windows.fonts;
    set_colony(game, call.colony);
    let colony_record = game.current.colony_record;
    let food = game.colonies[colony_record].stock(FOOD);
    if food < FOOD_WORTH_BEGGING_FOR {
        return Begging::NotDone;
    }
    let begged = food >> 1;
    if rand_range(&mut game.random, 1, HIGHEST_BEGGING_ROLL) > hunger {
        return Begging::NotDone;
    }
    let tribe = game.current.tribe_requested;
    popup_say(game, FIRST_NAME, get_adjective(game, tribe_nation));
    let colony_name = current_colony_name(game);
    set_name_slot(&mut game.message_arguments, SECOND_NAME, &colony_name);
    set_text_arg_i_1030_eb46(&mut game.message_arguments, FIRST_NUMBER, begged);
    set_text_arg_i_1030_eb46(&mut game.message_arguments, SECOND_NUMBER, food);
    let answer = if is_played_by_a_person(&game.nation_texts, nation, ROUTINE) {
        show_the_caller(game, host, controls, windows, call);
        popi(
            game,
            host,
            controls,
            windows.report,
            b"INDIANBEGFOOD",
            tribe,
            fonts,
        )
    } else if nation == SPAIN {
        HANDED_OVER
    } else {
        GIVEN
    };
    let is_capital = game.settlements[game.current.settlement_record].is_capital();
    if answer == GIVEN {
        game.colonies[colony_record].set_stock(FOOD, food.wrapping_sub(begged));
        set_village_anger(game, nation, 0);
        let mut calming = -BEGGING_CALMS_BY;
        if is_capital {
            calming = calming.wrapping_mul(CAPITAL_FACTOR);
        }
        let calming = calming_down_to_kept_alarm(game, nation, calming);
        piss_off(
            game,
            host,
            controls,
            windows.report,
            tribe,
            nation,
            calming,
            fonts,
        );
        return Begging::Given;
    }
    let anger = village_anger(game, nation);
    set_village_anger(game, nation, anger.wrapping_add(anger >> 1));
    let mut alarm_rise = (difficulty(game).wrapping_add(1) >> 1).wrapping_add(1);
    if is_capital {
        alarm_rise = alarm_rise.wrapping_mul(CAPITAL_FACTOR);
    }
    if feeling.is_generous {
        alarm_rise >>= 1;
    }
    // BUG(1995) B132: the alarm raised is the tribe's at its own nation number, not at the
    // power that refused.
    piss_off(
        game,
        host,
        controls,
        windows.report,
        tribe,
        tribe_nation,
        alarm_rise,
        fonts,
    );
    if tribe_mood(game, nation) == MOOD_CONTENT {
        set_tribe_mood(game, nation, MOOD_FORGOTTEN);
    }
    Begging::Refused
}

/// A calming made larger, step by step, until it leaves the tribe's alarm at the power no
/// higher than the most kept after a calming.
fn calming_down_to_kept_alarm(game: &Game, nation: i16, calming: i16) -> i16 {
    let tribe = game.current.tribe_requested;
    let mut calming = calming;
    while pissed(&game.tribes, tribe, nation).wrapping_add(calming) > ALARM_KEPT_AFTER_CALMING {
        calming = calming.wrapping_sub(CALMING_STEP);
    }
    calming
}

/// The village gives the colony a gift: a convert where the power's missionary lives there
/// and a roll falls under the tribe's level, food to a hungry colony the village has not
/// begged of, or else goods it has plenty of. Gives whether a gift was given.
#[allow(clippy::too_many_arguments)]
fn give_a_gift(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    nation: i16,
    tribe_nation: i16,
    call: &Call,
    has_begged: bool,
) -> bool {
    if call.colony < 0 {
        return false;
    }
    set_tribe_mood(game, nation, MOOD_CONTENT);
    set_colony(game, call.colony);
    let room = get_warehouse(game);
    set_village_anger(game, nation, 0);
    popup_say(game, FIRST_NAME, get_adjective(game, tribe_nation));
    if is_converting(game, nation) {
        return give_a_convert(game, host, clock, controls, windows, nation);
    }
    let colony_record = game.current.colony_record;
    let food = game.colonies[colony_record].stock(FOOD);
    let prices = &game.village_prices;
    let has_food_to_spare = prices.asked[FOOD] > prices.paid[FOOD];
    if has_food_to_spare && !has_begged && food <= FOOD_OF_A_HUNGRY_COLONY {
        give_food(game, host, controls, windows, nation, call, food);
        return true;
    }
    give_goods(game, host, controls, windows, nation, call, room);
    true
}

/// Whether the village, where the power's missionary lives, converts one of its people:
/// on a roll under the tribe's level and two, doubled for an expert missionary.
fn is_converting(game: &mut Game, nation: i16) -> bool {
    let mission = game.settlements[game.current.settlement_record].mission();
    if i16::from(mission & MISSION_POWER_MASK) != nation {
        return false;
    }
    let level = i16::from(game.tribes[game.current.tribe_record].level());
    let mut chance = level.wrapping_add(CONVERSION_CHANCE_ABOVE_LEVEL);
    if mission & MISSION_EXPERT_FLAG != 0 {
        chance = chance.wrapping_mul(2);
    }
    rand_range(&mut game.random, 0, HIGHEST_CONVERSION_ROLL) < chance
}

/// A convert joins the colony, told to a person playing the power. Gives whether the unit
/// was made.
fn give_a_convert(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    nation: i16,
) -> bool {
    let (report, fonts) = (&mut *windows.report, windows.fonts);
    if is_played_by_a_person(&game.nation_texts, nation, ROUTINE) {
        let colony_name = current_colony_name(game);
        set_name_slot(&mut game.message_arguments, FIRST_NAME, &colony_name);
        let tribe = game.current.tribe_requested;
        popi(
            game,
            host,
            controls,
            report,
            b"INDIANSCONVERT",
            tribe,
            fonts,
        );
    }
    let colony = game.colonies[game.current.colony_record];
    let convert = create_unit(
        game,
        host,
        clock,
        controls,
        report,
        i16::from(UnitKind::COLONISTS.0),
        i16::from(colony.nation()),
        i16::from(colony.x()),
        i16::from(colony.y()),
        fonts,
    );
    if convert < 0 {
        return false;
    }
    game.units.records[convert as usize].set_specialty(CONVERT);
    true
}

/// A hungry colony is filled up with food to what the village would beg for.
fn give_food(
    game: &mut Game,
    host: &mut impl LandingHost,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    nation: i16,
    call: &Call,
    food: i16,
) {
    let given = FOOD_WORTH_BEGGING_FOR.wrapping_sub(food);
    set_text_arg_i_1030_eb46(&mut game.message_arguments, FIRST_NUMBER, given);
    let colony_record = game.current.colony_record;
    game.colonies[colony_record].set_stock(FOOD, food.wrapping_add(given));
    if is_played_by_a_person(&game.nation_texts, nation, ROUTINE) {
        show_the_caller(game, host, controls, windows, call);
        let tribe = game.current.tribe_requested;
        popi(
            game,
            host,
            controls,
            windows.report,
            b"INDIANGIVEFOOD",
            tribe,
            windows.fonts,
        );
    }
}

/// The village gives one of the three goods it asks most for, never food nor, below the
/// second level, silver; goods the colony has nearly room for no more of come last. The
/// amount follows the price, kept small for goods the colony's power values, and is held
/// to the room left.
#[allow(clippy::too_many_arguments)]
fn give_goods(
    game: &mut Game,
    host: &mut impl LandingHost,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    nation: i16,
    call: &Call,
    room: i16,
) {
    let colony_record = game.current.colony_record;
    let colony = game.colonies[colony_record];
    let mut goods_order: [i16; GOODS_KIND_COUNT] = std::array::from_fn(|goods| goods as i16);
    let prices = &mut game.village_prices.asked;
    prices[FOOD] = 0;
    for (goods, price) in prices.iter_mut().enumerate() {
        if colony.stock(goods) > room.wrapping_sub(ROOM_KEPT_FOR_GIFTS) {
            *price = LAST_PLACE_FOR_GIFTS;
        }
    }
    sort_16x16(GOODS_KIND_COUNT as i16, &mut goods_order, prices);
    let level = game.tribes[game.current.tribe_record].level();
    let mut place = rand_range(&mut game.random, 1, HIGHEST_GIFT_PLACE_ROLL) as usize;
    let goods = loop {
        let goods = goods_order[GOODS_KIND_COUNT - place] as usize;
        let is_withheld = goods == FOOD || (goods == SILVER && level < LEVEL_THAT_GIVES_SILVER);
        if !is_withheld {
            break goods;
        }
        place += 1;
    };
    let value = i16::from(game.goods_values[usize::from(colony.nation())][goods]);
    let mut amount =
        game.village_prices.asked[GOODS_KIND_COUNT - place].wrapping_add(GIFT_ABOVE_PRICE);
    amount = min_int_1030_eb20(amount, GIFT_VALUE_SCALE / value.wrapping_add(1));
    amount = min_int_1030_eb20(amount, LARGEST_GIFT);
    amount = max_int_1030_ead6(amount, SMALLEST_GIFT);
    amount = min_int_1030_eb20(amount, room.wrapping_sub(colony.stock(goods)));
    amount = max_int_1030_ead6(SMALLEST_GIFT_IN_ROOM, amount);
    let colony_name = current_colony_name(game);
    set_name_slot(&mut game.message_arguments, SECOND_NAME, &colony_name);
    set_text_arg_i_1030_eb46(&mut game.message_arguments, FIRST_NUMBER, amount);
    popup_say(game, THIRD_NAME, game.goods_name_words[goods]);
    let stock = game.colonies[colony_record].stock(goods);
    game.colonies[colony_record].set_stock(goods, stock.wrapping_add(amount));
    if is_played_by_a_person(&game.nation_texts, nation, ROUTINE) {
        show_the_caller(game, host, controls, windows, call);
        let tribe = game.current.tribe_requested;
        popi(
            game,
            host,
            controls,
            windows.report,
            b"INDIANGIVESTUFF",
            tribe,
            windows.fonts,
        );
    }
}

/// With no gift the village demands: nothing of a tribe content with the power, or with
/// nobody to demand of, which only comments; otherwise the goods of the colony it values
/// most, and if the colony has none of them, the wagon train's first cargo. Gives whether a
/// demand was made.
#[allow(clippy::too_many_arguments)]
fn make_a_demand(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    nation: i16,
    tribe_nation: i16,
    mut call: Call,
) -> bool {
    loop {
        let has_none_to_ask = call.colony < 0 && call.wagon < 0;
        if tribe_mood(game, nation) == MOOD_CONTENT || has_none_to_ask {
            comment(game, host, controls, windows, nation, tribe_nation);
            return false;
        }
        if call.colony >= 0 {
            set_colony(game, call.colony);
            match most_valued_goods(game, nation) {
                Some(demand) => {
                    demand_of_the_colony(
                        game,
                        host,
                        clock,
                        controls,
                        windows,
                        nation,
                        tribe_nation,
                        &call,
                        demand,
                    );
                    return true;
                }
                None => {
                    call.colony = -1;
                    continue;
                }
            }
        }
        demand_of_the_wagon_train(
            game,
            host,
            clock,
            controls,
            windows,
            nation,
            tribe_nation,
            &call,
        );
        return true;
    }
}

/// A tribe with nothing to demand comments to a person playing the power, and the village
/// forgets its anger.
fn comment(
    game: &mut Game,
    host: &mut impl LandingHost,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    nation: i16,
    tribe_nation: i16,
) {
    if is_played_by_a_person(&game.nation_texts, nation, ROUTINE) {
        popup_say(game, FIRST_NAME, get_adjective(game, tribe_nation));
        popup_say(game, SECOND_NAME, get_name(game, nation));
        let tribe = game.current.tribe_requested;
        popi(
            game,
            host,
            controls,
            windows.report,
            b"INDIANCOMMENT",
            tribe,
            windows.fonts,
        );
    }
    set_village_anger(game, nation, 0);
}

/// What the village demands of a colony: the goods, how much, and what it is worth to the
/// power.
struct Demand {
    goods: usize,
    amount: i16,
    worth: i16,
}

/// The colony's goods the village values most: each kind's value to the power times the
/// stock, up to a hundred; horses valued more the fewer herds the tribe has, muskets more
/// on a roll, at higher difficulty and at the tribe's lower levels. `None` when nothing is
/// worth anything.
fn most_valued_goods(game: &mut Game, nation: i16) -> Option<Demand> {
    let colony = game.colonies[game.current.colony_record];
    let tribe = game.tribes[game.current.tribe_record];
    let mut most_valued: Option<Demand> = None;
    for goods in 0..GOODS_KIND_COUNT {
        let stock_asked = min_int_1030_eb20(MOST_OF_A_STOCK_DEMANDED, colony.stock(goods));
        let mut value = i16::from(game.goods_values[nation as usize][goods]);
        if goods == HORSES {
            let herds_lacking =
                HERDS_THAT_SATE_THE_WANT_OF_HORSES.wrapping_sub(i16::from(tribe.horse_herds()));
            value = value.wrapping_add(herds_lacking);
        }
        if goods == MUSKETS {
            let roll = rand_range(
                &mut game.random,
                LOWEST_MUSKET_WANT_ROLL,
                HIGHEST_MUSKET_WANT_ROLL,
            );
            let lowness =
                LEVELS_THAT_RAISE_THE_WANT_OF_MUSKETS.wrapping_sub(i16::from(tribe.level()));
            value = value.wrapping_add(roll.wrapping_add(difficulty(game).wrapping_add(lowness)));
        }
        let worth = value.wrapping_mul(stock_asked);
        let best_worth = most_valued.as_ref().map_or(0, |demand| demand.worth);
        if worth > best_worth {
            most_valued = Some(Demand {
                goods,
                amount: stock_asked,
                worth,
            });
        }
    }
    most_valued
}

/// The village demands the goods of the colony, halved on one roll in two more than the
/// difficulty. A person playing the power is asked; the computer gives anything but
/// muskets unless the colony has defenders. Given, the goods calm the tribe by their worth,
/// and muskets or horses arm or mount the native unit, or go to the tribe; refused, the
/// village's anger grows.
#[allow(clippy::too_many_arguments)]
fn demand_of_the_colony(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    nation: i16,
    tribe_nation: i16,
    call: &Call,
    demand: Demand,
) {
    let fonts = windows.fonts;
    let tribe = game.current.tribe_requested;
    set_tribe_mood(game, nation, MOOD_DEMANDED);
    let mut amount = demand.amount;
    let highest_roll = difficulty(game).wrapping_add(1);
    if rand_range(&mut game.random, 0, highest_roll) == 0 {
        amount >>= 1;
    }
    popup_say(game, FIRST_NAME, get_adjective(game, nation));
    popup_say(game, SECOND_NAME, get_adjective(game, tribe_nation));
    popup_say(game, THIRD_NAME, game.goods_name_words[demand.goods]);
    let colony_name = current_colony_name(game);
    set_name_slot(&mut game.message_arguments, FOURTH_NAME, &colony_name);
    set_text_arg_i_1030_eb46(&mut game.message_arguments, FIRST_NUMBER, amount);
    let answer = if is_played_by_a_person(&game.nation_texts, nation, ROUTINE) {
        force_mood(game, host, clock, tribe_tune(tribe));
        show_the_caller(game, host, controls, windows, call);
        popi(
            game,
            host,
            controls,
            windows.report,
            b"INDIANCITY",
            tribe,
            fonts,
        )
    } else {
        let mut answer = GIVEN;
        if demand.goods == MUSKETS {
            answer = HANDED_OVER;
        }
        let top = top_unit_in_square(
            game,
            host,
            controls,
            windows.report,
            call.to.0,
            call.to.1,
            fonts,
        );
        if stack_check(game, top, DEFENDERS_TALLY) != 0 {
            answer = HANDED_OVER;
        }
        answer
    };
    if answer != GIVEN {
        add_village_anger(game, nation, ANGER_OF_A_REFUSAL);
        return;
    }
    set_village_anger(game, nation, 0);
    let calming = 0i16.wrapping_sub(demand.worth.wrapping_mul(CALMING_PER_VALUE) / PERCENT);
    let calming = calming_down_to_kept_alarm(game, nation, calming);
    piss_off(
        game,
        host,
        controls,
        windows.report,
        tribe,
        nation,
        calming,
        fonts,
    );
    let colony_record = game.current.colony_record;
    let stock = game.colonies[colony_record].stock(demand.goods);
    game.colonies[colony_record].set_stock(demand.goods, stock.wrapping_sub(amount));
    match demand.goods {
        MUSKETS => arm_the_caller(game, call.native),
        HORSES => mount_the_caller(game, call.native),
        _ => {}
    }
}

fn arm_the_caller(game: &mut Game, native: i16) {
    if is_armed(game, native) {
        let tribe = &mut game.tribes[game.current.tribe_record];
        tribe.set_muskets(tribe.muskets().wrapping_add(1));
        return;
    }
    let unit = &mut game.units.records[native as usize];
    unit.set_kind(UnitKind(unit.kind().0.wrapping_add(1)));
}

fn mount_the_caller(game: &mut Game, native: i16) {
    if is_horse(game, native) {
        let tribe = &mut game.tribes[game.current.tribe_record];
        tribe.set_horses(tribe.horses().wrapping_add(HORSES_OF_A_HERD));
    } else {
        let unit = &mut game.units.records[native as usize];
        unit.set_kind(UnitKind(unit.kind().0.wrapping_add(HORSE_KINDS_ABOVE)));
    }
    let tribe = &mut game.tribes[game.current.tribe_record];
    tribe.set_horse_herds(tribe.horse_herds().wrapping_add(1));
}

/// The village demands the wagon train's first cargo. A person playing the power is asked
/// when there is any; the computer always hands it over. Handed over, the cargo calms the
/// tribe by its worth and is unloaded; refused, the village's anger grows.
#[allow(clippy::too_many_arguments)]
fn demand_of_the_wagon_train(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    nation: i16,
    tribe_nation: i16,
    call: &Call,
) {
    let fonts = windows.fonts;
    let tribe = game.current.tribe_requested;
    set_tribe_mood(game, nation, MOOD_DEMANDED);
    let goods = get_cargo(&game.units, call.wagon, 0);
    let amount = get_cargo_amount(&game.units, call.wagon, 0);
    popup_say(game, FIRST_NAME, get_adjective(game, nation));
    popup_say(game, SECOND_NAME, get_adjective(game, tribe_nation));
    popup_say(game, THIRD_NAME, wagon_goods_name_word(game, goods));
    set_text_arg_i_1030_eb46(&mut game.message_arguments, FIRST_NUMBER, amount);
    let is_asked = is_played_by_a_person(&game.nation_texts, nation, ROUTINE) && amount != 0;
    let answer = if is_asked {
        force_mood(game, host, clock, tribe_tune(tribe));
        slide_the_mover(game, host, controls, windows, call);
        show_the_caller(game, host, controls, windows, call);
        popi(
            game,
            host,
            controls,
            windows.report,
            b"INDIANWAGONS",
            tribe,
            fonts,
        )
    } else {
        HANDED_OVER
    };
    if answer != HANDED_OVER {
        add_village_anger(game, nation, ANGER_OF_A_REFUSAL);
        return;
    }
    set_village_anger(game, nation, 0);
    let value = wagon_goods_value(game, nation, goods);
    let calming =
        0i16.wrapping_sub(value.wrapping_mul(amount).wrapping_mul(CALMING_PER_VALUE) / PERCENT);
    piss_off(
        game,
        host,
        controls,
        windows.report,
        tribe,
        nation,
        calming,
        fonts,
    );
    unload_cargo(game, call.wagon, 0);
}

/// The word naming the goods a wagon train carries first. An emptied wagon train carries
/// goods -1, whose word is read before the names of goods.
fn wagon_goods_name_word(game: &Game, goods: i16) -> i16 {
    if let Ok(goods) = usize::try_from(goods) {
        return game.goods_name_words[goods];
    }
    // BUG(1995) B133: the word before the names of goods is the last two resource values.
    let [low, high] = [WORD_BEFORE_GOODS_NAMES, WORD_BEFORE_GOODS_NAMES + 1]
        .map(|resource| game.data_tables.resource_values[resource]);
    i16::from_le_bytes([low, high])
}

/// What `nation` values the goods a wagon train carries first at. Goods -1 is read as the
/// last goods of the power before; for the first power, before the table, a fixed value.
fn wagon_goods_value(game: &Game, nation: i16, goods: i16) -> i16 {
    let place = i32::from(nation) * GOODS_KIND_COUNT as i32 + i32::from(goods);
    let Ok(place) = usize::try_from(place) else {
        // BUG(1995) B133: the byte before the goods' values is a drag rectangle's, which
        // the port does not keep.
        return VALUE_BEFORE_THE_GOODS_VALUES;
    };
    let values = game.goods_values.as_flattened();
    let value = values.get(place).unwrap_or_else(|| {
        panic!("{ROUTINE} reads the value of goods {goods} to nation {nation}, past the table")
    });
    i16::from(*value)
}

/// The map is brought round to the native unit before a person playing the power is asked.
fn show_the_caller(
    game: &mut Game,
    host: &mut impl LandingHost,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    call: &Call,
) {
    let unit = game.units.records[call.native as usize];
    force_map(
        game,
        host,
        controls,
        windows.report,
        i16::from(unit.x()),
        i16::from(unit.y()),
        windows.fonts,
    );
}

fn step(game: &Game, from: (i16, i16), direction: i16) -> (i16, i16) {
    game.steps.neighbour(from.0, from.1, direction as usize)
}

/// The two great tribes have tunes of their own; the others share one.
fn tribe_tune(tribe: i16) -> i16 {
    match tribe {
        FIRST_GREAT_TRIBE => TUNE_OF_THE_FIRST_GREAT_TRIBE,
        SECOND_GREAT_TRIBE => TUNE_OF_THE_SECOND_GREAT_TRIBE,
        _ => TUNE_OF_THE_NATIVES,
    }
}

fn tribe_woodcut(tribe: i16) -> i16 {
    match tribe {
        FIRST_GREAT_TRIBE => WOODCUT_OF_THE_FIRST_GREAT_TRIBE,
        SECOND_GREAT_TRIBE => WOODCUT_OF_THE_SECOND_GREAT_TRIBE,
        _ => WOODCUT_OF_THE_NATIVES,
    }
}

/// The word for the settlements of the current tribe's level.
fn settlements_word(game: &Game) -> i16 {
    let level = i16::from(game.tribes[game.current.tribe_record].level());
    table_i16(
        &game.data_tables.settlement_levels,
        field_position::<SettlementLevel>(level, SETTLEMENTS_WORD_OFFSET),
        ROUTINE,
    )
}

fn difficulty(game: &Game) -> i16 {
    i16::from(game.header.difficulty())
}

fn tribe_mood(game: &Game, nation: i16) -> i16 {
    game.tribes[game.current.tribe_record].mood_toward(nation as usize)
}

fn set_tribe_mood(game: &mut Game, nation: i16, mood: i16) {
    game.tribes[game.current.tribe_record].set_mood_toward(nation as usize, mood);
}

fn village_anger_position(game: &Game, nation: i16) -> i32 {
    let settlement = game.current.settlement_record as i16;
    field_position::<Settlement>(settlement, settlement::ANGER_OFFSET)
        + i32::from(nation) * settlement::ANGER_ENTRY_BYTES
}

fn village_anger(game: &Game, nation: i16) -> i16 {
    table_i16(
        &game.settlements,
        village_anger_position(game, nation),
        ROUTINE,
    )
}

fn set_village_anger(game: &mut Game, nation: i16, anger: i16) {
    let position = village_anger_position(game, nation);
    write_table_i16(&mut game.settlements, position, anger, ROUTINE);
}

fn add_village_anger(game: &mut Game, nation: i16, added: i16) {
    let anger = village_anger(game, nation);
    set_village_anger(game, nation, anger.wrapping_add(added));
}

fn current_colony_name(game: &Game) -> Vec<u8> {
    let record = &game.colonies[game.current.colony_record];
    terminated_text(&record.0, NAME_OFFSET, ROUTINE).to_vec()
}

//! A unit demanding tribute from a native settlement.

use crate::arithmetic::{max_int_1030_ead6, min_int_1030_eb20, sort_16x16};
use crate::colony::{Colony, NAME_OFFSET, STOCK_OFFSET};
use crate::colony_facts::get_warehouse;
use crate::control_chain::Controls;
use crate::current::set_colony;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_planes::land_region_at;
use crate::message_arguments::{popup_say, set_name_slot, set_text_arg_i_1030_eb46};
use crate::nation::{has_father, is_played_by_a_person, leader_name};
use crate::nation_words::{get_adjective, get_name};
use crate::native_trade::indian_supply_and_demand;
use crate::nearest::find_close_colony;
use crate::popup_text::PopupFonts;
use crate::random::rand_range;
use crate::regions::REGION_COUNT;
use crate::text::terminated_text;
use crate::text_dialogs::popi;
use crate::tribe::pissed;
use crate::tribe_alarm::piss_off;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "tribe_extortion";
const SPAIN: i16 = 2;
const HERNAN_CORTES: i16 = 10;
const LAUGHED_AT: &[u8] = b"EXTORTLAUGH";
const REFUSED: &[u8] = b"EXTORTNO";
const TOO_POOR: &[u8] = b"EXTORTPOOR";
const PAID: &[u8] = b"EXTORTSTUFF";
/// From this alarm on the tribe laughs at any demand.
const ALARM_OF_SCORN: i16 = 75;
/// From this alarm on a tribe that is not cowed refuses.
const ALARM_OF_REFUSAL: i16 = 50;
const GOODS_KIND_COUNT: i16 = 16;
const MOST_VALUED: usize = 15;
const TRIBUTE_PER_PRICE: i16 = 3;
const TRIBUTE_BASE: i16 = 10;
const TRIBUTE_MOST: i16 = 100;
const TRIBUTE_LEAST: i16 = 10;
const STOCK_ENTRY_BYTES: usize = 2;

/// The original's `tribe_extortion`: a power's unit demands tribute of the current
/// settlement. The power's strength, in the whole and on the unit's body of land, is set
/// against the tribe's and its alarm, each with a random draw. A tribe that is angry enough,
/// or not cowed, laughs or refuses; a settlement that has paid before, or is not cowed,
/// is too poor; otherwise it gives its most valued goods to the power's nearest colony on
/// that land. A person playing the power is told, and the tribe's alarm rises, twice as much
/// when it paid and not at all when it was too poor.
#[allow(clippy::too_many_arguments)]
pub fn tribe_extortion(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit_index: i16,
    nation: i16,
    named: i16,
    fonts: PopupFonts,
) {
    let unit = game.units.records[unit_index as usize];
    let (x, y) = (i16::from(unit.x()), i16::from(unit.y()));
    let region = land_region_at(game, x, y);
    let tribe = game.current.tribe_requested;
    let alarm = pissed(&game.tribes, tribe, nation);
    let threat = threat_of(game, nation, region);
    let resistance = resistance_of(game, tribe, region, alarm);
    let is_told = is_played_by_a_person(&game.nation_texts, nation, ROUTINE);
    let mut alarm_rise = if is_told {
        i16::from(game.header.difficulty()) + 1
    } else {
        1
    };
    let threat_drawn = rand_range(&mut game.random, 0, threat);
    let mut is_cowed = threat_drawn > rand_range(&mut game.random, 0, resistance);
    let colony = find_close_colony(game, x, y, nation, region);
    if colony < 0 {
        is_cowed = false;
    }
    let settlement_record = game.current.settlement_record;
    if (!is_cowed && resistance >= threat) || alarm >= ALARM_OF_SCORN {
        if is_told {
            popup_say(game, 0, get_adjective(game, named));
            popi(game, host, controls, report, LAUGHED_AT, tribe, fonts);
        }
    } else if !is_cowed && alarm >= ALARM_OF_REFUSAL {
        if is_told {
            tell_of_the_refusal(game, host, controls, report, nation, named, fonts);
        }
    } else if game.settlements[settlement_record].has_paid_tribute() || !is_cowed {
        if is_told {
            popup_say(game, 0, difficulty_word(game));
            popup_say(game, 1, get_name(game, named));
            popi(game, host, controls, report, TOO_POOR, tribe, fonts);
        }
        alarm_rise = 0;
    } else {
        alarm_rise = alarm_rise.wrapping_mul(2);
        game.settlements[settlement_record].note_tribute_paid();
        let (goods, amount) = tribute_given(game, colony);
        popup_say(game, 0, difficulty_word(game));
        popup_say(game, 1, get_name(game, named));
        set_text_arg_i_1030_eb46(&mut game.message_arguments, 0, amount);
        popup_say(game, 2, game.goods_name_words[goods as usize]);
        let colony_record = game.current.colony_record;
        let name = terminated_text(&game.colonies[colony_record].0, NAME_OFFSET, ROUTINE).to_vec();
        set_name_slot(&mut game.message_arguments, 3, &name);
        if is_told {
            popi(game, host, controls, report, PAID, tribe, fonts);
        }
        let stock = stock_of(&game.colonies[colony_record], goods);
        set_stock(
            &mut game.colonies[colony_record],
            goods,
            stock.wrapping_add(amount),
        );
    }
    piss_off(
        game, host, controls, report, tribe, nation, alarm_rise, fonts,
    );
}

/// Half the power's whole strength and its strength on the body of land, raised by half
/// for Spain and by half again with Hernan Cortes.
fn threat_of(game: &Game, nation: i16, region: i16) -> i16 {
    let power = game.standings.military_powers[nation as usize] >> 1;
    let on_the_land = region_byte(game.regions.field_attacks.as_flattened(), nation, region);
    let mut threat = (power as i16).wrapping_add(i16::from(on_the_land));
    if nation == SPAIN {
        threat = threat.wrapping_add(threat >> 1);
    }
    if has_father(&game.nations, nation, HERNAN_CORTES) {
        threat = threat.wrapping_add(threat >> 1);
    }
    threat
}

/// Twice the tribe's strength on the body of land and half its whole strength, with half
/// its alarm.
fn resistance_of(game: &Game, tribe: i16, region: i16, alarm: i16) -> i16 {
    let on_the_land = region_byte(game.tribe_region_strengths.as_flattened(), tribe, region);
    let whole = game.tribe_strengths[tribe as usize] >> 1;
    let strength = i16::from(on_the_land).wrapping_add(i16::from(whole));
    strength.wrapping_mul(2).wrapping_add(alarm >> 1)
}

/// A byte of a table of sixteen bodies of land for each holder, read as the original reads
/// it: a body of land of -1 is the byte before the holder's row.
fn region_byte(table: &[u8], holder: i16, region: i16) -> u8 {
    let position = i32::from(holder) * REGION_COUNT as i32 + i32::from(region);
    usize::try_from(position)
        .ok()
        .and_then(|position| table.get(position).copied())
        .unwrap_or_else(|| {
            panic!("{ROUTINE} reads body of land {region} of holder {holder}, outside the table")
        })
}

fn tell_of_the_refusal(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    nation: i16,
    named: i16,
    fonts: PopupFonts,
) {
    popup_say(game, 0, difficulty_word(game));
    let leader = leader_name(&game.nation_texts, nation, ROUTINE);
    set_name_slot(&mut game.message_arguments, 1, &leader);
    popup_say(game, 2, get_name(game, named));
    let tribe = game.current.tribe_requested;
    popi(game, host, controls, report, REFUSED, tribe, fonts);
}

/// The goods the settlement values most and how much of it goes to the colony: three times
/// its price and ten, at most a hundred and at most the room left in the colony's
/// warehouse, but never less than ten. The settlement's prices are left sorted.
fn tribute_given(game: &mut Game, colony: i16) -> (i16, i16) {
    indian_supply_and_demand(game);
    let mut goods_by_price: [i16; GOODS_KIND_COUNT as usize] =
        std::array::from_fn(|goods| goods as i16);
    sort_16x16(
        GOODS_KIND_COUNT,
        &mut goods_by_price,
        &mut game.village_prices.asked,
    );
    set_colony(game, colony);
    let room = get_warehouse(game);
    let goods = goods_by_price[MOST_VALUED];
    let highest_price = game.village_prices.asked[MOST_VALUED];
    let stock = stock_of(&game.colonies[game.current.colony_record], goods);
    let mut amount = highest_price
        .wrapping_mul(TRIBUTE_PER_PRICE)
        .wrapping_add(TRIBUTE_BASE);
    amount = min_int_1030_eb20(amount, TRIBUTE_MOST);
    amount = min_int_1030_eb20(amount, room.wrapping_sub(stock));
    amount = max_int_1030_ead6(amount, TRIBUTE_LEAST);
    (goods, amount)
}

fn difficulty_word(game: &Game) -> i16 {
    let difficulty = game.header.difficulty();
    game.difficulty_words
        .get(usize::from(difficulty))
        .copied()
        .unwrap_or_else(|| {
            panic!("{ROUTINE} reads the word of difficulty {difficulty}, past the table")
        })
}

fn stock_position(goods: i16) -> usize {
    STOCK_OFFSET + goods as usize * STOCK_ENTRY_BYTES
}

fn stock_of(colony: &Colony, goods: i16) -> i16 {
    let at = stock_position(goods);
    i16::from_le_bytes([colony.0[at], colony.0[at + 1]])
}

fn set_stock(colony: &mut Colony, goods: i16, amount: i16) {
    let at = stock_position(goods);
    colony.0[at..at + STOCK_ENTRY_BYTES].copy_from_slice(&amount.to_le_bytes());
}

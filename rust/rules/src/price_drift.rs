//! How Europe's prices for the current power drift from turn to turn with what all the
//! powers sell.

use crate::arithmetic::{
    max_long_1048_dd87, max_ptr_1048_efef, min_char_ptr_1048_efbd, min_long_1048_ddb5,
};
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::market::{
    europe_bid_price, GoodsTrade, DRIFT_OFFSET, FALL_OFFSET, GOODS_KIND_COUNT, LEAST_PRICE_OFFSET,
    MOST_PRICE_OFFSET, RISE_OFFSET,
};
use crate::message_arguments::{popup_say, set_text_arg_i_1048_db6a};
use crate::nation::{
    is_played_by_a_person, Nation, EUROPEAN_NATION_COUNT, PRICES_OFFSET, PRICE_PRESSURE_OFFSET,
    SOLD_AMOUNT_OFFSET,
};
use crate::popup_text::PopupFonts;
use crate::record::{read_i16, read_i32, write_i16};
use crate::text_dialogs::popm;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "europe_adjust_prices";
const NATION_ENGLAND: i16 = 0;
const NATION_NETHERLANDS: i16 = 3;
const SUGAR: usize = 1;
const TOBACCO: usize = 2;
const COTTON: usize = 3;
const FURS: usize = 4;
const HORSES: usize = 8;
const RUM: usize = 9;
const CIGARS: usize = 10;
const CLOTH: usize = 11;
const COATS: usize = 12;
const TOOLS: usize = 14;
const MUSKETS: usize = 15;
const RAW_GOODS: std::ops::RangeInclusive<usize> = SUGAR..=FURS;
const MADE_GOODS: std::ops::RangeInclusive<usize> = RUM..=COATS;
/// England's turn wears the market's own sales down by a 128th of everything sold.
const BASE_SALES_WEAR_SHIFT: u32 = 7;
/// A goods' target price is three times its group's sales over its own.
const TARGET_SCALE: i32 = 3;
/// Rises, falls and the pull of made goods towards their target are counted in hundreds.
const PRESSURE_SCALE: i16 = 100;
/// Furs fetch one more before 1700, and another before 1600.
const FURS_DEARER_BEFORE: [i16; 2] = [1700, 1600];
/// A computer power's tools and muskets are capped lower at easier levels and early in the
/// game: two for each level below the hardest, and one for each hundred turns before 600.
const HARDEST_DIFFICULTY: i16 = 4;
const CAP_FALL_PER_EASIER_LEVEL: i16 = 2;
const CAP_FALLS_UNTIL_TURN: i16 = 600;
const TURNS_PER_CAP_FALL: i16 = 100;
/// A computer power pays for horses, tools and muskets at most three halves of a point for
/// each level below the hardest, and three.
const COMPUTER_PRICE_BASE: i16 = 3;
const PRICE_ANNOUNCED_FIGURE: i16 = 2;
const GOODS_SLOT: i16 = 0;
const POWER_SLOT: i16 = 1;
const BID_ARGUMENT: i16 = 0;

/// The original's `europe_adjust_prices`: moves the current power's prices in Europe. Every
/// goods' sales are the market's own and each power's; on England's turn the market's own
/// wear down. Made goods and raw goods each have a target, three times their group's sales
/// over their own, and their price's pressure is pulled towards it. With `reset` the made
/// goods' prices are set to their targets and nothing more is done. Otherwise every goods'
/// pressure gains its drift, and pressure past a rise or a fall moves the price by one,
/// which a person is told of; a computer power's tools and muskets are kept cheap. With
/// `only` a single goods is moved and keeps its drift.
#[allow(clippy::too_many_arguments)]
pub fn europe_adjust_prices(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    reset: i16,
    only: i16,
    fonts: PopupFonts,
) {
    let mut sold = sales_of_every_goods(game);
    if reset == 0 && game.current.nation == NATION_ENGLAND {
        wear_base_sales(game, &sold);
    }
    let made_total = max_long_1048_dd87(
        1,
        [RUM, CIGARS, CLOTH, COATS]
            .iter()
            .fold(0i32, |total, goods| total.wrapping_add(sold[*goods])),
    );
    for goods in MADE_GOODS {
        if !is_moved(goods, only) {
            continue;
        }
        sold[goods] = max_long_1048_dd87(1, sold[goods]);
        let target = made_total.wrapping_mul(TARGET_SCALE) / sold[goods];
        if reset != 0 {
            let least = i32::from(trade_byte(game, goods, LEAST_PRICE_OFFSET));
            let most = i32::from(trade_byte(game, goods, MOST_PRICE_OFFSET));
            let price = min_long_1048_ddb5(max_long_1048_dd87(target, least), most);
            set_price(game, goods, price as i8);
            continue;
        }
        let pull = pull_towards(game, goods, target).wrapping_mul(PRESSURE_SCALE);
        add_pressure(game, goods, pull);
    }
    if reset != 0 {
        return;
    }
    let raw_total = max_long_1048_dd87(
        1,
        (sold[FURS] >> 1).wrapping_add(
            sold[SUGAR]
                .wrapping_add(sold[TOBACCO])
                .wrapping_add(sold[COTTON]),
        ),
    );
    for goods in RAW_GOODS {
        if !is_moved(goods, only) {
            continue;
        }
        let own_sales = match goods {
            FURS => sold[goods] >> 1,
            _ => sold[goods],
        };
        let mut target = raw_total.wrapping_mul(TARGET_SCALE) / max_long_1048_dd87(1, own_sales);
        if goods == FURS {
            let years_dearer = FURS_DEARER_BEFORE
                .iter()
                .filter(|year| game.header.year() < **year)
                .count();
            target = target.wrapping_add(years_dearer as i32);
        }
        let pull = pull_towards(game, goods, target);
        add_pressure(game, goods, pull);
    }
    for goods in 0..GOODS_KIND_COUNT {
        if is_moved(goods, only) {
            drift_price(game, host, controls, report, goods, only, fonts);
        }
    }
}

/// Every goods is moved when `only` is negative.
fn is_moved(goods: usize, only: i16) -> bool {
    only < 0 || goods as i16 == only
}

/// The market's own sales of each goods and every power's, a power's purchases not counted.
fn sales_of_every_goods(game: &Game) -> [i32; GOODS_KIND_COUNT] {
    std::array::from_fn(|goods| {
        game.nations[..usize::from(EUROPEAN_NATION_COUNT)]
            .iter()
            .map(|nation| read_i32(&nation.0, SOLD_AMOUNT_OFFSET + 4 * goods))
            .fold(i32::from(game.header.base_sales(goods)), |total, sales| {
                total.wrapping_add(max_long_1048_dd87(0, sales))
            })
    })
}

fn wear_base_sales(game: &mut Game, sold: &[i32; GOODS_KIND_COUNT]) {
    for (goods, sales) in sold.iter().enumerate() {
        let worn = game
            .header
            .base_sales(goods)
            .wrapping_sub((sales >> BASE_SALES_WEAR_SHIFT) as i16);
        game.header.set_base_sales(goods, worn);
    }
}

/// Half the goods' rise and fall, signed to pull the price towards the target. The price
/// and the target are compared in sixteen bits.
fn pull_towards(game: &Game, goods: usize, target: i32) -> i16 {
    let difference = i16::from(price(game, goods)).wrapping_sub(target as i16);
    let half_step = (i16::from(trade_byte(game, goods, FALL_OFFSET))
        + i16::from(trade_byte(game, goods, RISE_OFFSET)))
        / 2;
    difference.signum().wrapping_mul(half_step)
}

#[allow(clippy::too_many_arguments)]
fn drift_price(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    goods: usize,
    only: i16,
    fonts: PopupFonts,
) {
    let nation = game.current.nation;
    let is_a_persons = is_played_by_a_person(&game.nation_texts, nation, ROUTINE);
    let rise = i16::from(trade_byte(game, goods, RISE_OFFSET));
    let fall = i16::from(trade_byte(game, goods, FALL_OFFSET));
    let mut cap = trade_byte(game, goods, MOST_PRICE_OFFSET);
    if goods >= TOOLS && !is_a_persons {
        cap = lowered_cap(game, cap);
        if only < 0 && price(game, goods) > cap {
            add_pressure(game, goods, fall.wrapping_mul(PRESSURE_SCALE));
        }
    }
    let mut drift = i16::from(trade_byte(game, goods, DRIFT_OFFSET));
    if nation == NATION_NETHERLANDS && game.header.turn_counter() & 1 != 0 {
        drift = drift.wrapping_mul(2);
    }
    add_pressure(game, goods, drift);
    let rise_pressure = 0i16.wrapping_sub(rise.wrapping_mul(PRESSURE_SCALE));
    if pressure(game, goods) <= rise_pressure {
        add_pressure(game, goods, 0i16.wrapping_sub(rise_pressure));
        if price(game, goods) < cap {
            set_price(game, goods, price(game, goods).wrapping_add(1));
            if is_a_persons {
                announce_price(game, host, controls, report, goods, b"PRICEUP", fonts);
            }
        }
    }
    let fall_pressure = fall.wrapping_mul(PRESSURE_SCALE);
    if pressure(game, goods) >= fall_pressure {
        add_pressure(game, goods, 0i16.wrapping_sub(fall_pressure));
        if trade_byte(game, goods, LEAST_PRICE_OFFSET) < price(game, goods) {
            set_price(game, goods, price(game, goods).wrapping_sub(1));
            if is_a_persons {
                announce_price(game, host, controls, report, goods, b"PRICEDOWN", fonts);
            }
        }
    }
    if only >= 0 {
        add_pressure(game, goods, 0i16.wrapping_sub(drift));
    }
    if !is_a_persons && [HORSES, TOOLS, MUSKETS].contains(&goods) {
        let levels_easier = HARDEST_DIFFICULTY - i16::from(game.header.difficulty());
        let most = (((levels_easier * 3) >> 1) + COMPUTER_PRICE_BASE) as i8;
        let current = price(game, goods);
        set_price(game, goods, *min_char_ptr_1048_efbd(&most, &current));
    }
    let bid = i16::from(price(game, goods)) - 1;
    let value = *max_ptr_1048_efef(&0, &bid);
    game.goods_values[nation as usize][goods] = value as u8;
}

fn lowered_cap(game: &Game, cap: i8) -> i8 {
    let levels_easier = HARDEST_DIFFICULTY - i16::from(game.header.difficulty());
    let cap = (i16::from(cap) - levels_easier * CAP_FALL_PER_EASIER_LEVEL) as i8;
    let turns_left = CAP_FALLS_UNTIL_TURN.wrapping_sub(game.header.turn_counter());
    (i16::from(cap) - turns_left / TURNS_PER_CAP_FALL) as i8
}

fn announce_price(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    goods: usize,
    text: &[u8],
    fonts: PopupFonts,
) {
    let nation = game.current.nation;
    popup_say(game, GOODS_SLOT, game.goods_name_words[goods]);
    popup_say(
        game,
        POWER_SLOT,
        game.data_words.home_ports[nation as usize],
    );
    let bid = europe_bid_price(game, goods as i16);
    set_text_arg_i_1048_db6a(&mut game.message_arguments, BID_ARGUMENT, bid);
    popm(
        game,
        host,
        controls,
        report,
        text,
        PRICE_ANNOUNCED_FIGURE,
        fonts,
    );
}

fn trade_byte(game: &Game, goods: usize, offset: usize) -> i8 {
    let record: &GoodsTrade = &game.goods_trade[goods];
    record.0[offset] as i8
}

fn current_nation(game: &Game) -> &Nation {
    let nation = game.current.nation;
    game.nations
        .get(nation as usize)
        .unwrap_or_else(|| panic!("{ROUTINE} reads the market of nation {nation}"))
}

fn current_nation_mut(game: &mut Game) -> &mut Nation {
    let nation = game.current.nation;
    game.nations
        .get_mut(nation as usize)
        .unwrap_or_else(|| panic!("{ROUTINE} writes the market of nation {nation}"))
}

fn price(game: &Game, goods: usize) -> i8 {
    current_nation(game).0[PRICES_OFFSET + goods] as i8
}

fn set_price(game: &mut Game, goods: usize, price: i8) {
    current_nation_mut(game).0[PRICES_OFFSET + goods] = price as u8;
}

fn pressure(game: &Game, goods: usize) -> i16 {
    read_i16(&current_nation(game).0, PRICE_PRESSURE_OFFSET + 2 * goods)
}

fn add_pressure(game: &mut Game, goods: usize, amount: i16) {
    let pressure = pressure(game, goods).wrapping_add(amount);
    write_i16(
        &mut current_nation_mut(game).0,
        PRICE_PRESSURE_OFFSET + 2 * goods,
        pressure,
    );
}

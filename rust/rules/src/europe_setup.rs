//! The European powers' records and Europe's market as a new game starts them.

use crate::colonist::{CARPENTER, CRIMINAL, FARMER, INDENTURED_SERVANT, MISSIONARY, SCOUT};
use crate::control_chain::Controls;
use crate::current::set_europe;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::market::{GOODS_KIND_COUNT, STARTING_PRICE_HIGH_OFFSET, STARTING_PRICE_LOW_OFFSET};
use crate::nation::{
    is_played_by_a_person, ARTILLERY_CREDIT_OFFSET, ARTILLERY_OFFSET, BELLS_OFFSET,
    BELLS_TOTAL_OFFSET, BOYCOTTED_GOODS_OFFSET, CROSSES_OFFSET, DOCKS_OFFSET,
    EUROPEAN_NATION_COUNT, FATHER_BITS_OFFSET, FATHER_COUNT_OFFSET, FLAGS_OFFSET, FOUNDED_OFFSET,
    GOLD_OFFSET, GRANTS_TAKEN_OFFSET, HORSES_OFFSET, LAST_TAX_CHANGE_OFFSET, MUSKETS_OFFSET,
    NET_TAKE_OFFSET, NEXT_FATHER_OFFSET, PRICES_OFFSET, PRICE_PRESSURE_OFFSET,
    RECRUIT_COUNT_OFFSET, RECRUIT_GENERATOR_OFFSET, RECRUIT_SHIFT_OFFSET, ROYAL_GOLD_OFFSET,
    SHOWN_OFFSET, SOLD_AMOUNT_OFFSET, SUPPORT_OFFSET, TAX_OFFSET, TIMERS_OFFSET,
    TRADE_AMOUNT_OFFSET, TRADE_GOLD_OFFSET, UNUSED_PAIR_OFFSET, UNUSED_WORD_OFFSET,
    VILLAGES_BURNED_OFFSET,
};
use crate::popup_text::PopupFonts;
use crate::price_drift::europe_adjust_prices;
use crate::random::{rand_range, random_activate};
use crate::record::write_i32;
use crate::recruit::fill_docks;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "europe_init";

const DISCOVERER: u8 = 0;
const EXPLORER: u8 = 1;
const GOVERNOR: u8 = 3;
const VICEROY: u8 = 4;
const SPAIN: i16 = 2;

const DISCOVERERS_GOLD: i32 = 1000;
const EXPLORERS_GOLD: i32 = 300;
const NO_FATHER: i16 = -1;

const FIRST_RECRUIT_GENERATOR: i16 = 1;
const LAST_RECRUIT_GENERATOR: i16 = 0x20;
const FIRST_RECRUIT_SHIFT: i16 = 0;
const LAST_RECRUIT_SHIFT: i16 = 0x1f;

const LONG_BYTES: usize = 4;
const WORD_BYTES: usize = 2;
const FATHER_BYTES: usize = 4;
const TIMER_COUNT: usize = 4;
const UNUSED_PAIR_BYTES: usize = 2;

/// The parts of a power's record a new game starts at nought, each its place and its size
/// in bytes. The prices are set apart, and the docks filled.
const FIELDS_STARTED_AT_NOUGHT: [(usize, usize); 26] = [
    (FLAGS_OFFSET, 1),
    (GOLD_OFFSET, LONG_BYTES),
    (BELLS_OFFSET, WORD_BYTES),
    (FATHER_COUNT_OFFSET, 1),
    (BELLS_TOTAL_OFFSET, WORD_BYTES),
    (LAST_TAX_CHANGE_OFFSET, WORD_BYTES),
    (FATHER_BITS_OFFSET, FATHER_BYTES),
    (CROSSES_OFFSET, WORD_BYTES),
    (MUSKETS_OFFSET, 1),
    (HORSES_OFFSET, WORD_BYTES),
    (ARTILLERY_CREDIT_OFFSET, 1),
    (FOUNDED_OFFSET, WORD_BYTES),
    (VILLAGES_BURNED_OFFSET, 1),
    (UNUSED_PAIR_OFFSET, UNUSED_PAIR_BYTES),
    (BOYCOTTED_GOODS_OFFSET, WORD_BYTES),
    (SUPPORT_OFFSET, 1),
    (SHOWN_OFFSET, 1),
    (ARTILLERY_OFFSET, WORD_BYTES),
    (TAX_OFFSET, 1),
    (UNUSED_WORD_OFFSET, WORD_BYTES),
    (ROYAL_GOLD_OFFSET, LONG_BYTES),
    (NET_TAKE_OFFSET, LONG_BYTES),
    (GRANTS_TAKEN_OFFSET, 1),
    (RECRUIT_COUNT_OFFSET, 1),
    (TIMERS_OFFSET, TIMER_COUNT),
    (PRICE_PRESSURE_OFFSET, WORD_BYTES * GOODS_KIND_COUNT),
];

/// The tables of each goods a new game starts at nought, a long per goods each.
const GOODS_TABLES_STARTED_AT_NOUGHT: [usize; 3] =
    [TRADE_GOLD_OFFSET, TRADE_AMOUNT_OFFSET, SOLD_AMOUNT_OFFSET];

fn record_mut(game: &mut Game, nation: i16) -> &mut [u8] {
    &mut game.nations[nation as usize].0
}

fn clear_the_record(game: &mut Game, nation: i16) {
    let record = record_mut(game, nation);
    for (offset, bytes) in FIELDS_STARTED_AT_NOUGHT {
        record[offset..][..bytes].fill(0);
    }
    for table in GOODS_TABLES_STARTED_AT_NOUGHT {
        record[table..][..LONG_BYTES * GOODS_KIND_COUNT].fill(0);
    }
}

/// The gold a person starts with, at the two easiest levels.
fn starting_gold(difficulty: u8) -> i32 {
    match difficulty {
        DISCOVERER => DISCOVERERS_GOLD,
        EXPLORER => EXPLORERS_GOLD,
        _ => 0,
    }
}

fn set_dock(game: &mut Game, nation: i16, place: usize, specialty: i16) {
    record_mut(game, nation)[DOCKS_OFFSET + place] = specialty as u8;
}

/// Puts the first three colonists on the docks. Each draw sees the docks as they stand,
/// those not yet filled still holding what they held before.
fn fill_the_docks(game: &mut Game, nation: i16) {
    let difficulty = game.header.difficulty();
    let first = if difficulty < VICEROY {
        INDENTURED_SERVANT
    } else {
        CRIMINAL
    };
    set_dock(game, nation, 0, first);
    let is_second_from_the_pool = difficulty < GOVERNOR;
    let second = fill_docks(game, is_second_from_the_pool);
    set_dock(game, nation, 1, i16::from(second));
    let third = fill_docks(game, true);
    set_dock(game, nation, 2, i16::from(third));
}

/// A person at the two easiest levels starts with experts on the docks.
fn give_a_person_experts(game: &mut Game, nation: i16) {
    match game.header.difficulty() {
        DISCOVERER => {
            set_dock(game, nation, 0, CARPENTER);
            set_dock(game, nation, 1, FARMER);
            set_dock(game, nation, 2, SCOUT);
        }
        EXPLORER => {
            set_dock(game, nation, 1, FARMER);
            set_dock(game, nation, 2, SCOUT);
        }
        _ => {}
    }
}

fn start_the_record(game: &mut Game, nation: i16) {
    set_europe(game, nation);
    clear_the_record(game, nation);
    let is_a_person = is_played_by_a_person(&game.nation_texts, nation, ROUTINE);
    if is_a_person {
        let gold = starting_gold(game.header.difficulty());
        write_i32(record_mut(game, nation), GOLD_OFFSET, gold);
    }
    let next_father = NO_FATHER.to_le_bytes();
    record_mut(game, nation)[NEXT_FATHER_OFFSET..][..WORD_BYTES].copy_from_slice(&next_father);
    let generator = rand_range(
        &mut game.random,
        FIRST_RECRUIT_GENERATOR,
        LAST_RECRUIT_GENERATOR,
    );
    let shift = rand_range(&mut game.random, FIRST_RECRUIT_SHIFT, LAST_RECRUIT_SHIFT);
    let record = record_mut(game, nation);
    record[RECRUIT_GENERATOR_OFFSET] = generator as u8;
    record[RECRUIT_SHIFT_OFFSET] = shift as u8;
    fill_the_docks(game, nation);
    if is_a_person {
        give_a_person_experts(game, nation);
    }
    if nation == SPAIN {
        set_dock(game, nation, 0, MISSIONARY);
    }
}

/// Each goods' price is drawn once, from its starting range, and every power starts with it.
fn draw_the_prices(game: &mut Game) {
    for goods in 0..GOODS_KIND_COUNT {
        let trade = &game.goods_trade[goods].0;
        let lowest = i16::from(trade[STARTING_PRICE_LOW_OFFSET] as i8);
        let highest = i16::from(trade[STARTING_PRICE_HIGH_OFFSET] as i8);
        let span = highest.wrapping_sub(lowest).wrapping_add(1);
        let roll = rand_range(&mut game.random, 0, span.wrapping_sub(1));
        let price = lowest.wrapping_add(roll) as u8;
        for record in game.nations.iter_mut().take(EUROPEAN_NATION_COUNT.into()) {
            record.0[PRICES_OFFSET + goods] = price;
        }
    }
}

/// The original's `europe_init`: starts the four powers' records for a new game, from a
/// generator reseeded from the clock. Everything is cleared; a person starts with gold at
/// the two easiest levels. Each power draws how its recruits are drawn and its first three
/// colonists, experts for a person at the two easiest levels, Spain's first always a
/// missionary. Europe's prices are drawn and every power's market brought up to them.
pub fn europe_init(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    random_activate(&mut game.random, host);
    for nation in 0..i16::from(EUROPEAN_NATION_COUNT) {
        start_the_record(game, nation);
    }
    draw_the_prices(game);
    for nation in 0..i16::from(EUROPEAN_NATION_COUNT) {
        set_europe(game, nation);
        europe_adjust_prices(game, host, controls, report, 1, -1, fonts);
    }
}

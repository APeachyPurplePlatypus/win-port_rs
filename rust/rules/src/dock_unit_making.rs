//! Units made on a power's docks in Europe: trained for a calling, or bought.

use crate::control_chain::Controls;
use crate::europe_trade::purchase_available;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::nation::{
    is_played_by_a_person, Nation, GOLD_OFFSET, START_COLUMN_OFFSET, START_ROW_OFFSET,
};
use crate::numbered_units::{europe_square, EUROPE_SQUARE_OFFSET};
use crate::popup_text::PopupFonts;
use crate::purchase::{Purchase, PRICE_OFFSET, UNIT_KIND_OFFSET};
use crate::random::rand_range;
use crate::record::{field_position, table_byte, table_i16, write_table_i32};
use crate::treasury::check_gold;
use crate::unit::{Orders, Specialty, UnitKind};
use crate::unit_creation::create_unit;
use crate::unit_facts::is_ship;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "unit_from_docks";
const PIONEERS_TOOLS: u8 = 100;
/// A soldier recruited is a dragoon one time in this many, and the difficulty more for a
/// person's power.
const DRAGOON_CHANCES_ABOVE_THE_DIFFICULTY: i16 = 4;
const COMPUTERS_DIFFICULTY: i16 = 1;

/// The original's `unit_from_docks`: makes a unit for the current power on its docks in
/// Europe, of the kind that follows the calling it is trained for, on sentry. Gives the
/// unit, or -1 where none can be made.
#[allow(clippy::too_many_arguments)]
pub fn unit_from_docks(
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
    calling: i16,
    fonts: PopupFonts,
) -> i16 {
    let kind = kind_for_calling(game, calling);
    let nation = game.current.nation;
    let (x, y) = europe_square(game);
    let unit = create_unit(
        game,
        host,
        clock,
        controls,
        report,
        i16::from(kind.0),
        nation,
        x,
        y,
        fonts,
    );
    let Ok(record) = usize::try_from(unit) else {
        return unit;
    };
    let record = &mut game.units.records[record];
    record.set_orders(Orders::SENTRY);
    record.set_specialty(Specialty(calling as i8));
    if kind == UnitKind::PIONEERS {
        record.set_tools(PIONEERS_TOOLS);
    }
    unit
}

const PIONEER: i16 = Specialty::PIONEER.0 as i16;
const MISSIONARY: i16 = Specialty::MISSIONARY.0 as i16;
const SCOUT: i16 = Specialty::SCOUT.0 as i16;
const SOLDIER: i16 = Specialty::SOLDIER.0 as i16;

fn kind_for_calling(game: &mut Game, calling: i16) -> UnitKind {
    match calling {
        PIONEER => UnitKind::PIONEERS,
        MISSIONARY => UnitKind::MISSIONARIES,
        SCOUT => UnitKind::SCOUTS,
        SOLDIER => soldiers_or_dragoons(game),
        _ => UnitKind::COLONISTS,
    }
}

fn soldiers_or_dragoons(game: &mut Game) -> UnitKind {
    let nation = game.current.nation;
    let difficulty = if is_played_by_a_person(&game.nation_texts, nation, ROUTINE) {
        i16::from(game.header.difficulty())
    } else {
        COMPUTERS_DIFFICULTY
    };
    let roll = rand_range(
        &mut game.random,
        0,
        difficulty.wrapping_add(DRAGOON_CHANCES_ABOVE_THE_DIFFICULTY),
    );
    if roll == 0 {
        UnitKind::DRAGOONS
    } else {
        UnitKind::SOLDIERS
    }
}

/// The original's `try_to_purchase`: buys the purchase table's entry `purchase` for the
/// current power, made for the power whose turn it is on that power's docks and bound for
/// the current power's start. A ship waits for orders, any other unit is on sentry. Whether
/// the unit was bought: not where the current power cannot pay or no unit can be made.
#[allow(clippy::too_many_arguments)]
pub fn try_to_purchase(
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
    purchase: i16,
    _unread_price: i16,
    fonts: PopupFonts,
) -> bool {
    const PURCHASE_ROUTINE: &str = "try_to_purchase";

    if !purchase_available(purchase) {
        return false;
    }
    let price_position = field_position::<Purchase>(purchase, PRICE_OFFSET);
    let price = table_i16(&game.purchases, price_position, PURCHASE_ROUTINE);
    let buyer = game.current.nation;
    let gold = check_gold(&game.nations, buyer);
    if i32::from(price) > gold {
        return false;
    }
    let kind_position = field_position::<Purchase>(purchase, UNIT_KIND_OFFSET);
    let kind = table_byte(&game.purchases, kind_position, PURCHASE_ROUTINE);
    let turn_nation = game.header.turn_nation();
    let europe = turn_nation.wrapping_sub(EUROPE_SQUARE_OFFSET);
    let unit = create_unit(
        game,
        host,
        clock,
        controls,
        report,
        i16::from(kind),
        turn_nation,
        europe,
        europe,
        fonts,
    );
    let Ok(record) = usize::try_from(unit) else {
        return false;
    };
    let buyer_record = field_position::<Nation>(buyer, 0);
    let start_x_position = buyer_record + START_COLUMN_OFFSET as i32;
    let start_y_position = buyer_record + START_ROW_OFFSET as i32;
    let start_x = table_byte(&game.nations, start_x_position, PURCHASE_ROUTINE);
    let start_y = table_byte(&game.nations, start_y_position, PURCHASE_ROUTINE);
    let record = &mut game.units.records[record];
    record.set_destination(start_x, start_y);
    let orders = if is_ship(record.kind()) {
        Orders::NONE
    } else {
        Orders::SENTRY
    };
    record.set_orders(orders);
    let gold_position = field_position::<Nation>(buyer, GOLD_OFFSET);
    let gold_left = gold.wrapping_sub(i32::from(price));
    write_table_i32(
        &mut game.nations,
        gold_position,
        gold_left,
        PURCHASE_ROUTINE,
    );
    true
}

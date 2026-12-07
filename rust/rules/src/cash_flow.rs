//! What the current colony makes and uses of each kind of goods this turn, what that leaves
//! it short of, and what follows from it.

use crate::colony::{self, Colony};
use crate::colony_facts::{building_level, has_building};
use crate::game::Game;
use crate::record::{field_position, table_i16, Record};

/// The sixteen kinds of goods and four things a colony makes that are not goods.
pub const TALLIED_GOODS_COUNT: usize = 20;
pub type GoodsTally = [i16; TALLIED_GOODS_COUNT];
/// For each tallied kind of goods the kind used up in making it, negative for none.
pub type GoodsInputs = [i8; TALLIED_GOODS_COUNT];

/// The current colony's turn, kind of goods by kind of goods.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CashFlow {
    pub production: GoodsTally,
    pub consumption: GoodsTally,
    /// How much more is used than made, which comes out of the stock.
    pub deficit: GoodsTally,
    /// How much more is used than made and stocked together, which goes unmet.
    pub shortfall: GoodsTally,
}

impl CashFlow {
    pub const NOTHING: CashFlow = CashFlow {
        production: [0; TALLIED_GOODS_COUNT],
        consumption: [0; TALLIED_GOODS_COUNT],
        deficit: [0; TALLIED_GOODS_COUNT],
        shortfall: [0; TALLIED_GOODS_COUNT],
    };
}

pub const BUILD_NEED_RECORD_BYTES: usize = 4;
pub const BUILD_NEED_COUNT: usize = 6;
const NEEDED_BUILDING_OFFSET: usize = 0;
const NEED_GOODS_OFFSET: usize = 2;

/// A line of buildings the computer builds up as a colony makes more of a kind of goods.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuildNeed(pub [u8; BUILD_NEED_RECORD_BYTES]);

impl Record for BuildNeed {
    const BYTE_COUNT: usize = BUILD_NEED_RECORD_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl BuildNeed {
    pub const BLANK: BuildNeed = BuildNeed([0; BUILD_NEED_RECORD_BYTES]);
}

pub type BuildNeedTable = [BuildNeed; BUILD_NEED_COUNT];

const FOOD: i16 = 0;
const LUMBER: i16 = 5;
const ORE: i16 = 6;
const HORSES: i16 = 8;
const TOOLS: i16 = 14;
const MUSKETS: i16 = 15;
const ARMORY: i16 = 3;

const BYTES_OF_A_STOCK_ENTRY: i32 = 2;

fn tally_entry(goods: i16, routine: &str) -> usize {
    assert!(
        (0..TALLIED_GOODS_COUNT as i16).contains(&goods),
        "{routine} is asked about goods {goods}, and {TALLIED_GOODS_COUNT} kinds are tallied"
    );
    goods as usize
}

/// How much of a kind of goods the current colony has in stock. A kind past the sixteen
/// that are stocked is read from what follows the stock in the colonies' table.
fn stock_of_current_colony(game: &Game, goods: i16, routine: &str) -> i16 {
    let first_entry =
        field_position::<Colony>(game.current.colony_record as i16, colony::STOCK_OFFSET);
    let position = first_entry + i32::from(goods) * BYTES_OF_A_STOCK_ENTRY;
    table_i16(&game.colonies, position, routine)
}

/// The original's `analyze_cash_flow`: notes how much of a kind of goods the current colony
/// uses this turn, how much of that its production does not cover, and how much neither its
/// production nor its stock covers.
pub fn analyze_cash_flow(game: &mut Game, goods: i16, production: i16, used: i16, stock: i16) {
    let entry = tally_entry(goods, "analyze_cash_flow");
    let available = production.wrapping_add(stock);
    let cash_flow = &mut game.cash_flow;
    cash_flow.consumption[entry] = used;
    cash_flow.deficit[entry] = if used > production {
        used.wrapping_sub(production)
    } else {
        0
    };
    cash_flow.shortfall[entry] = if available < used {
        used.wrapping_sub(available)
    } else {
        0
    };
}

/// The original's `cargo_free`: whether the current colony makes and stocks more of a kind
/// of goods than it uses this turn.
pub fn cargo_free(game: &Game, goods: i16) -> bool {
    const ROUTINE: &str = "cargo_free";

    let entry = tally_entry(goods, ROUTINE);
    let stock = stock_of_current_colony(game, goods, ROUTINE);
    let available = game.cash_flow.production[entry].wrapping_add(stock);
    game.cash_flow.consumption[entry] < available
}

/// The original's `net_cargo_change`: how much the current colony gains of a kind of goods
/// this turn: what it makes less what it uses, and less what it is short of the goods used
/// up in making it. That shortage is also noted for the caller when asked for; a kind made
/// from nothing leaves the note as it was.
pub fn net_cargo_change(game: &Game, goods: i16, input_shortfall: Option<&mut i16>) -> i16 {
    const ROUTINE: &str = "net_cargo_change";

    let entry = tally_entry(goods, ROUTINE);
    let cash_flow = &game.cash_flow;
    let made_less_used = cash_flow.production[entry].wrapping_sub(cash_flow.consumption[entry]);
    let input = game.goods_input[entry];
    if input < 0 {
        return made_less_used;
    }
    let shortfall = cash_flow.shortfall[tally_entry(i16::from(input), ROUTINE)];
    if let Some(noted) = input_shortfall {
        *noted = shortfall;
    }
    made_less_used.wrapping_sub(shortfall)
}

/// The original's `ai_sell`: whether the computer may sell a kind of goods from the current
/// colony: never food, lumber, horses, tools or muskets, and not ore while the colony has
/// an armory or makes tools or muskets.
pub fn ai_sell(game: &Game, goods: i16) -> bool {
    if [FOOD, LUMBER, HORSES, TOOLS, MUSKETS].contains(&goods) {
        return false;
    }
    if goods != ORE {
        return true;
    }
    let production = &game.cash_flow.production;
    let is_ore_wanted = has_building(game, ARMORY) != 0
        || production[TOOLS as usize] != 0
        || production[MUSKETS as usize] != 0;
    !is_ore_wanted
}

const LEVEL_FOR_SOME_PRODUCTION: i16 = 2;
const LEVEL_FOR_MUCH: i16 = 3;
const SOME_PRODUCTION: u16 = 3;
const MUCH_PRODUCTION: u16 = 8;
const MUCH_STOCK: i16 = 100;

/// The original's `needs_a_building`: whether the current colony's line of buildings for a
/// kind of goods is built up less far than what it makes and stocks of them calls for: to
/// the second level when it makes three, to the third when it makes eight or stocks a
/// hundred. A negative production counts as a great one.
pub fn needs_a_building(game: &Game, need: i16) -> bool {
    const ROUTINE: &str = "needs_a_building";

    assert!(
        (0..BUILD_NEED_COUNT as i16).contains(&need),
        "{ROUTINE} is asked about need {need}, and there are {BUILD_NEED_COUNT}"
    );
    let build_need = &game.build_needs[need as usize];
    let goods = i16::from(build_need.0[NEED_GOODS_OFFSET]);
    let building = i16::from(build_need.0[NEEDED_BUILDING_OFFSET]);
    let level_built = building_level(game, building);
    let production = game.cash_flow.production[tally_entry(goods, ROUTINE)] as u16;
    let is_much_stocked = stock_of_current_colony(game, goods, ROUTINE) >= MUCH_STOCK;

    let level_needed = if production >= MUCH_PRODUCTION || is_much_stocked {
        LEVEL_FOR_MUCH
    } else if production >= SOME_PRODUCTION {
        LEVEL_FOR_SOME_PRODUCTION
    } else {
        0
    };
    level_built < level_needed
}

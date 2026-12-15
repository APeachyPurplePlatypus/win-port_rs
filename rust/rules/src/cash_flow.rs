//! What the current colony makes and uses of each kind of goods this turn, what that leaves
//! it short of, and what follows from it.

use crate::colony::{self, Colony};
use crate::colony_facts::get_warehouse;
use crate::colony_facts::{building_level, building_of_job, has_building, job_of_building};
use crate::colony_people::guys_at_building;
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
const NEED_EXPERT_OFFSET: usize = 1;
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

    /// The first building of the line.
    pub fn building(&self) -> u8 {
        self.0[NEEDED_BUILDING_OFFSET]
    }

    /// The speciality of the expert who works the line's buildings.
    pub fn expert_job(&self) -> u8 {
        self.0[NEED_EXPERT_OFFSET]
    }

    /// The kind of goods the line's buildings make.
    pub fn goods(&self) -> u8 {
        self.0[NEED_GOODS_OFFSET]
    }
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
pub(crate) fn stock_of_current_colony(game: &Game, goods: i16, routine: &str) -> i16 {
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

/// The original's `simple_cash_flow`: [`analyze_cash_flow`] for a kind of goods with what
/// the current colony makes and stocks of them. Tools count as made only as far as the
/// colony is not short of ore.
pub fn simple_cash_flow(game: &mut Game, goods: i16, used: i16) {
    const ROUTINE: &str = "simple_cash_flow";

    let made = game.cash_flow.production[tally_entry(goods, ROUTINE)];
    let ore_shortfall = game.cash_flow.shortfall[ORE as usize];
    let made_with_the_ore_there_is = if goods == TOOLS {
        made.wrapping_sub(ore_shortfall)
    } else {
        made
    };
    let stock = stock_of_current_colony(game, goods, ROUTINE);
    analyze_cash_flow(game, goods, made_with_the_ore_there_is, used, stock);
}

const STABLES: i16 = 17;
const PRINTING_PRESS: i16 = 19;
const NEWSPAPER: i16 = 20;

const DISTILLER: i16 = 9;
const TOBACCONIST: i16 = 10;
const WEAVER: i16 = 11;
const FUR_TRADER: i16 = 12;
const CARPENTER: i16 = 13;
const BLACKSMITH: i16 = 14;
const GUNSMITH: i16 = 15;
const PREACHER: i16 = 16;
const STATESMAN: i16 = 17;

const HAMMERS: i16 = 16;
const CROSSES: i16 = 17;
const BELLS: i16 = 18;
const NO_GOODS: i16 = -1;

const NO_PICTURE: i16 = 0;
const HORSES_PICTURE: i16 = 0x1f;
const HAMMERS_PICTURE: i16 = 0x37;
const CROSSES_PICTURE: i16 = 0x39;
const BELLS_PICTURE: i16 = 0x3f;
/// The picture of the goods a job makes comes this far after the job's number.
const GOODS_PICTURES_AFTER_JOBS: i16 = 0x17;

/// What one of the current colony's buildings puts out this turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuildingOutput {
    pub amount: i16,
    /// The kind of goods made by the people working in the building, -1 for none.
    pub goods: i16,
    pub picture: i16,
    /// Always nothing: the original never gives it another value.
    pub extra: i16,
}

/// The kind of goods and the picture for a job done inside a building.
fn goods_and_picture_of_job(job: i16) -> (i16, i16) {
    match job {
        DISTILLER | TOBACCONIST | WEAVER | FUR_TRADER | BLACKSMITH | GUNSMITH => {
            (job, job + GOODS_PICTURES_AFTER_JOBS)
        }
        CARPENTER => (HAMMERS, HAMMERS_PICTURE),
        PREACHER => (CROSSES, CROSSES_PICTURE),
        STATESMAN => (BELLS, BELLS_PICTURE),
        _ => (NO_GOODS, NO_PICTURE),
    }
}

/// The original's `output_of_building`: what a building of the current colony puts out
/// this turn. A printing press or a newspaper gives the bells the two add, the stables the
/// horses bred, and any other building what the job done in it makes, a statesman's bells
/// without those the press and the newspaper add. A building where no job is done, or a
/// stockade with units before it, gives nothing.
pub fn output_of_building(game: &Game, building: i16) -> BuildingOutput {
    let production = &game.cash_flow.production;
    let bells_from_the_press = i16::from(game.bells_extra);
    let nothing = BuildingOutput {
        amount: 0,
        goods: NO_GOODS,
        picture: NO_PICTURE,
        extra: 0,
    };
    if building == PRINTING_PRESS || building == NEWSPAPER {
        return BuildingOutput {
            amount: bells_from_the_press,
            picture: BELLS_PICTURE,
            ..nothing
        };
    }
    if building == STABLES {
        return BuildingOutput {
            amount: production[HORSES as usize],
            picture: HORSES_PICTURE,
            ..nothing
        };
    }
    let job = job_of_building(&game.job_of_building, building);
    if job < 0 || guys_at_building(game, building) < 0 {
        return nothing;
    }
    let (goods, picture) = goods_and_picture_of_job(job);
    let made = if goods > 0 {
        production[goods as usize]
    } else {
        0
    };
    let amount = if job == STATESMAN {
        made.wrapping_sub(bells_from_the_press)
    } else {
        made
    };
    BuildingOutput {
        amount,
        goods,
        picture,
        extra: 0,
    }
}

const LEVELS_THAT_USE_ALL_THEY_MAKE: i16 = 2;

/// The original's `factory_cash_flow`: tallies the raw goods the current colony uses up in
/// making `finished_goods`: as much as it makes of them, or two thirds of that where the
/// building they are made in is built up past its second level.
pub fn factory_cash_flow(game: &mut Game, raw_goods: i16, finished_goods: i16) {
    let made = game.cash_flow.production[tally_entry(finished_goods, "factory_cash_flow")];
    let workshop = building_of_job(&game.building_of_job, finished_goods);
    let used = if building_level(game, workshop) > LEVELS_THAT_USE_ALL_THEY_MAKE {
        made.wrapping_mul(2) / 3
    } else {
        made
    };
    simple_cash_flow(game, raw_goods, used);
}

const NO_GOODS_WANTED: i8 = -1;

/// The original's `ask_for_cargo`: has the current colony ask ships for a kind of goods,
/// or stop asking for it. A colony asks only when told to, when it has room left for the
/// goods and when it makes none itself; otherwise, if these are the goods it was asking
/// for, it asks for none.
pub fn ask_for_cargo(game: &mut Game, goods: i16, is_asked: i16) {
    const ROUTINE: &str = "ask_for_cargo";
    let has_room = get_warehouse(game) > stock_of_current_colony(game, goods, ROUTINE);
    let makes_none = game.cash_flow.production[tally_entry(goods, ROUTINE)] == 0;
    let goods_as_kept = goods as i8;
    let colony = &mut game.colonies[game.current.colony_record];
    if is_asked != 0 && has_room && makes_none {
        colony.set_wanted_goods(goods_as_kept);
    } else if colony.wanted_goods() == goods_as_kept {
        colony.set_wanted_goods(NO_GOODS_WANTED);
    }
}

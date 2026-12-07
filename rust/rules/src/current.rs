//! The colony, tribe, settlement and European power the game is "currently" working on.
//!
//! The original keeps one of each chosen in global variables, and many routines read whichever
//! is current instead of taking it as an argument. For each kind it remembers the number it
//! was asked for and, separately, the record it settled on.

use crate::arithmetic::shift_left_in_sixteen_bits;
use crate::game::Game;
use crate::nation::{
    self, european_controls, is_played_by_human, Nation, BOYCOTTED_GOODS_OFFSET,
    EUROPEAN_NATION_COUNT,
};
use crate::record::{field_position, table_byte_mut, table_i16};
use crate::tribe::TRIBE_COUNT;

const FALLBACK_RECORD: usize = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CurrentRecords {
    /// The colony number last asked for, in range or not.
    pub colony_requested: i16,
    pub colony_record: usize,
    pub is_colony_of_viewing_player: bool,
    pub are_grid_marks_done: bool,
    /// The tribe number last asked for, in range or not.
    pub tribe_requested: i16,
    pub tribe_record: usize,
    pub tribe_nation: i16,
    /// The settlement number last asked for, in range or not.
    pub settlement_requested: i16,
    pub settlement_record: usize,
    /// The European power last asked for. The original does not check it.
    pub nation: i16,
    /// The trade route last asked for. The original does not check it.
    pub route: i16,
    /// Where the current route's record starts, in bytes from the start of the route table,
    /// modulo 65536 as the original's 16-bit pointer arithmetic leaves it.
    pub route_record_position: u16,
    /// The stop of a trade route last asked for. The original does not check it.
    pub route_stop: i16,
    /// Where the current stop's entry starts, counted as `route_record_position` is.
    pub route_stop_position: u16,
}

impl CurrentRecords {
    pub const NONE_CHOSEN: CurrentRecords = CurrentRecords {
        colony_requested: 0,
        colony_record: FALLBACK_RECORD,
        is_colony_of_viewing_player: false,
        are_grid_marks_done: false,
        tribe_requested: 0,
        tribe_record: FALLBACK_RECORD,
        tribe_nation: 0,
        settlement_requested: 0,
        settlement_record: FALLBACK_RECORD,
        nation: 0,
        route: 0,
        route_record_position: 0,
        route_stop: 0,
        route_stop_position: 0,
    };
}

/// The original's `set_colony`: makes a colony current. A number outside the colonies that
/// exist selects the first colony instead, and such a colony never counts as the viewing
/// player's.
pub fn set_colony(game: &mut Game, colony: i16) {
    let is_existing_colony = colony >= 0 && colony < game.header.colony_count();
    let colony_record = if is_existing_colony {
        colony as usize
    } else {
        FALLBACK_RECORD
    };
    let owner = game.colonies[colony_record].nation();
    let is_owner_viewing = owner == game.header.view_nation() as u8;
    let is_owner_human = is_played_by_human(owner, &european_controls(&game.nation_texts));

    game.current.colony_requested = colony;
    game.current.colony_record = colony_record;
    game.current.is_colony_of_viewing_player =
        is_owner_viewing && is_owner_human && is_existing_colony;
    game.current.are_grid_marks_done = false;
}

/// The original's `set_tribe`: makes a tribe current. A number outside the eight tribes
/// selects the first tribe instead.
pub fn set_tribe(game: &mut Game, tribe: i16) {
    let is_real_tribe = tribe >= 0 && (tribe as usize) < TRIBE_COUNT;
    let tribe_record = if is_real_tribe {
        tribe as usize
    } else {
        FALLBACK_RECORD
    };

    game.current.tribe_requested = tribe;
    game.current.tribe_record = tribe_record;
    game.current.tribe_nation = tribe_record as i16 + i16::from(EUROPEAN_NATION_COUNT);
}

/// The original's `set_village`: makes a settlement, and the tribe that owns it, current.
/// A negative number is remembered and changes nothing else; a number past the settlements
/// that exist selects the first settlement.
pub fn set_village(game: &mut Game, settlement: i16) {
    game.current.settlement_requested = settlement;
    if settlement < 0 {
        return;
    }
    let is_existing_settlement = settlement < game.header.settlement_count();
    let settlement_record = if is_existing_settlement {
        settlement as usize
    } else {
        FALLBACK_RECORD
    };
    game.current.settlement_record = settlement_record;

    let owner_nation = i16::from(game.settlements[settlement_record].owner());
    set_tribe(game, owner_nation - i16::from(EUROPEAN_NATION_COUNT));
}

/// The original's `set_europe`: makes a European power current, without checking the number.
pub fn set_europe(game: &mut Game, nation: i16) {
    game.current.nation = nation;
}

/// The original's `boycott`: whether the current European power is boycotting `goods`.
pub fn boycott(game: &Game, goods: i16) -> bool {
    let position = field_position::<Nation>(game.current.nation, BOYCOTTED_GOODS_OFFSET);
    let boycotted_goods = table_i16(&game.nations, position, "boycott");
    boycotted_goods & shift_left_in_sixteen_bits(1, goods) as i16 != 0
}

/// The original's `assess_upkeep`: takes from the current European power the mark that
/// halves what its costly buildings make.
pub fn assess_upkeep(game: &mut Game) {
    let position = field_position::<Nation>(game.current.nation, nation::FLAGS_OFFSET);
    *table_byte_mut(&mut game.nations, position, "assess_upkeep") &=
        !nation::HALVES_UPKEPT_BUILDINGS_FLAG;
}

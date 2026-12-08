//! The tables the program fills in before a game is set up: where each building stands in
//! its line, and what can be bought on the docks.

use crate::colony_facts::setup_building;
use crate::game::Game;
use crate::purchase::{setup_purchase, PurchaseSetup};

const NONE: i16 = -1;

/// Where a building stands: the building it is built up from, the one it is built up
/// into, and the line both belong to.
struct PlaceInLine {
    building: i16,
    lesser_building: i16,
    greater_building: i16,
    line: i16,
}

const fn place(
    building: i16,
    lesser_building: i16,
    greater_building: i16,
    line: i16,
) -> PlaceInLine {
    PlaceInLine {
        building,
        lesser_building,
        greater_building,
        line,
    }
}

/// Building 9, the town hall, names no building it is built up into, though building 10
/// names the town hall as the one it is built up from. Building 17, the stables, shares
/// the warehouses' line and is tied to neither of them.
const PLACES_IN_LINE: [PlaceInLine; 42] = [
    place(0, NONE, 1, 0),
    place(1, 0, 2, 0),
    place(2, 1, NONE, 0),
    place(3, NONE, 4, 1),
    place(4, 3, 5, 1),
    place(5, 4, NONE, 1),
    place(6, NONE, 7, 2),
    place(7, 6, 8, 2),
    place(8, 7, NONE, 2),
    place(9, NONE, NONE, 3),
    place(10, 9, 11, 3),
    place(11, 10, NONE, 3),
    place(30, 11, 31, 3),
    place(31, 30, NONE, 3),
    place(12, NONE, 13, 4),
    place(13, 12, 14, 4),
    place(14, 13, NONE, 4),
    place(15, NONE, 16, 5),
    place(16, 15, NONE, 5),
    place(17, NONE, NONE, 5),
    place(18, NONE, NONE, 6),
    place(19, NONE, 20, 7),
    place(20, 19, NONE, 7),
    place(21, NONE, 22, 8),
    place(22, 21, 23, 8),
    place(23, 22, NONE, 8),
    place(24, NONE, 25, 9),
    place(25, 24, 26, 9),
    place(26, 25, NONE, 9),
    place(27, NONE, 28, 10),
    place(28, 27, 29, 10),
    place(29, 28, NONE, 10),
    place(32, NONE, 33, 11),
    place(33, 32, 34, 11),
    place(34, 33, NONE, 11),
    place(35, NONE, 36, 12),
    place(36, 35, NONE, 12),
    place(37, NONE, 38, 13),
    place(38, 37, NONE, 13),
    place(39, NONE, 40, 14),
    place(40, 39, 41, 14),
    place(41, 40, NONE, 14),
];

/// What the docks sell: the kind of unit, its price and the cut in tax the original keeps
/// beside it.
const PURCHASES: [(i16, i16, i16); 6] = [
    (11, 500, 2),
    (13, 1000, 2),
    (14, 2000, 4),
    (15, 3000, 6),
    (16, 2000, 3),
    (17, 5000, 8),
];

/// The original's `init_data`: fills in where each building stands in its line and what
/// the docks sell, and notes that the block the map pictures' makers share is not there
/// yet.
pub fn init_data(game: &mut Game) {
    game.seam_block = None;
    for place in &PLACES_IN_LINE {
        setup_building(
            game,
            place.building,
            place.lesser_building,
            NONE,
            place.greater_building,
            place.line,
        );
    }
    for (entry, (unit_kind, price, tax_cut)) in PURCHASES.into_iter().enumerate() {
        let setup = PurchaseSetup {
            first_byte: 0,
            unit_kind,
            price,
            tax_cut,
            fourth_byte: NONE,
        };
        setup_purchase(&mut game.purchases, setup, entry as i16);
    }
}

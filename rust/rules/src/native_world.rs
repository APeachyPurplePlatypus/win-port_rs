//! The native world of a new game: each tribe's figures from the game's table, its
//! settlements on the map, a brave beside each settlement, and the silver its mountains
//! promise.

use crate::control_chain::Controls;
use crate::current::{set_tribe, set_village};
use crate::game::Game;
use crate::host::{CdPlayer, SoundPlayer, SystemControls, TickClock};
use crate::map::on_map;
use crate::map_planes::{
    continent_at, feature_get, map_get, terrain_at, terrain_is_ocean, ARCTIC, SETTLEMENT_FEATURE,
    UNIT_FEATURE,
};
use crate::nation::{NationControl, EUROPEAN_NATION_COUNT};
use crate::nearest::find_close_village;
use crate::opening_pages::{build_check, OpeningHost};
use crate::popup_text::PopupFonts;
use crate::random::{rand_range, random_activate};
use crate::record::{field_position, table_byte_mut};
use crate::settlement::{Settlement, CAPITAL_FLAG, FLAGS_OFFSET};
use crate::sketch::Sketch;
use crate::terrain::MOUNTAINS;
use crate::text::strings;
use crate::text_reader::{text_get, text_item_number, text_open};
use crate::tribe::{set_anger, TRIBE_COUNT};
use crate::unit::UnitKind;
use crate::unit_creation::create_unit;
use crate::village::create_village;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "start_indians";
const TRIBES_TEXT: &[u8] = b"TRIBES";
/// The numbers each line of the tribes' table gives before the tribe's level, which are
/// read and passed over.
const NUMBERS_BEFORE_THE_LEVEL: usize = 3;
/// What the steps give [`build_check`]: the player cannot send the pages away.
const PAGES_GO_ON: i16 = 0;
const FIRST_TRIBE_NATION: i16 = EUROPEAN_NATION_COUNT as i16;
const ANY_NATION: i16 = -1;
const ANY_LAND: i16 = -1;
const OCCUPIED: u8 = UNIT_FEATURE | SETTLEMENT_FEATURE;

const HIGHEST_STARTING_ANGER: i16 = 14;
const ANGER_FOR_EACH_DIFFICULTY_AT_A_PERSON: i16 = 2;

/// The map is cut into cells of this many squares a side, and a settlement placed at
/// random marks its cell as taken.
const CELL_SIDE: i16 = 5;
const CELL_COLUMNS: i16 = 15;
const CELL_ROWS: i16 = 18;
const TAKEN_CELL: i8 = 1;

const CAPITAL_COLUMNS_KEPT_FROM_THE_EDGES: i16 = 8;
const CAPITAL_ROWS_KEPT_FROM_THE_EDGES: i16 = 12;
const HILLY_TERRAIN: u8 = 0x20;
const MOST_CAPITAL_TRIES: i16 = 12000;
/// A capital is kept this far from any other settlement at first, a square less every
/// four tries.
const FIRST_DISTANCE_KEPT: i16 = 90;
const TRIES_FOR_EACH_SQUARE_LESS_KEPT: i16 = 4;
/// A capital closer than this to another settlement waits this many tries for each square
/// closer.
const CLOSE_DISTANCE: i16 = 8;
const TRIES_FOR_EACH_SQUARE_CLOSER: i16 = 1000;
/// The first tribes' capitals wait this many tries for each column from the west edge, so
/// that they lie to the west.
const WESTERN_TRIBES: i16 = 2;
const TRIES_FOR_EACH_COLUMN: i16 = 8;
const TRIES_BEFORE_A_TAKEN_CELL: i16 = 10000;

const MOST_LISTED_SETTLEMENT_TRIES: i16 = 100;
const LISTED_TRIES_KEEPING_THREE_SQUARES: i16 = 0x21;
const LISTED_TRIES_KEEPING_TWO_SQUARES: i16 = 0x42;

const SETTLEMENTS_WANTED: i16 = 0x10e;
const TRIES_FOR_EACH_SETTLEMENT_WANTED: i16 = 8;
const MOST_SETTLEMENTS: i16 = 0x54;
/// The squares of a cell that a scattered settlement may take: all but its edges.
const CELL_INNER_SQUARES: std::ops::Range<i16> = 1..CELL_SIDE - 1;
/// The eight directions around a square, and the square itself.
const SQUARE_AND_ITS_NEIGHBOURS: usize = 9;

const BRAVE_DISTANCE: i16 = 2;
const MOST_BRAVE_TRIES: i16 = 100;
const SILVER_DISTANCE: i16 = 2;

/// The original's `start_indians`: builds the native world of a new game. Each tribe takes
/// its level from the game's table of tribes and starts afresh, angrier with a person's
/// power the harder the game. On a new world each tribe's capital is placed at random, the
/// first tribes to the west and every tribe farther from the others than the last, and
/// more settlements are scattered from the capitals into empty cells of the map; on the map
/// of America the settlements stand where the game's texts place them, near enough. Then
/// each settlement gets a brave beside it, and each tribe's silver grows by its level for
/// every mountain near one of its settlements.
#[allow(clippy::too_many_arguments)]
pub fn start_indians(
    game: &mut Game,
    host: &mut (impl OpeningHost + SystemControls + CdPlayer + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    random_activate(&mut game.random, host);
    text_open(&mut game.text_reader, host, Some(TRIBES_TEXT));
    game.sketch = Sketch::BLANK;
    game.tribe_settlement_counts = [0; TRIBE_COUNT];
    for tribe in 0..TRIBE_COUNT as i16 {
        start_tribe_afresh(game, tribe);
    }
    build_check(game, host, controls, PAGES_GO_ON);
    let mut scattered = 0;
    for tribe in 0..TRIBE_COUNT as i16 {
        build_check(game, host, controls, PAGES_GO_ON);
        if game.header.is_america_map() {
            place_listed_settlements(game, host, tribe);
        } else if place_capital(game, tribe) {
            scattered += 1;
        }
    }
    if !game.header.is_america_map() {
        scatter_settlements(game, host, controls, scattered);
    }
    for settlement_index in 0..game.header.settlement_count() {
        place_brave(game, host, clock, controls, report, settlement_index, fonts);
        build_check(game, host, controls, PAGES_GO_ON);
    }
    for settlement_index in 0..game.header.settlement_count() {
        add_silver_of_mountains(game, settlement_index);
    }
}

fn start_tribe_afresh(game: &mut Game, tribe: i16) {
    set_tribe(game, tribe);
    text_get(&mut game.text_reader);
    for _ in 0..NUMBERS_BEFORE_THE_LEVEL {
        text_item_number(&mut game.text_reader);
    }
    let level = text_item_number(&mut game.text_reader) as u8;
    let record = game.current.tribe_record;
    game.tribes[record].start_afresh(level);
    for nation in 0..EUROPEAN_NATION_COUNT {
        let anger = rand_range(&mut game.random, 0, HIGHEST_STARTING_ANGER)
            .wrapping_add(starting_anger_at(game, nation));
        set_anger(&mut game.tribes, tribe, i16::from(nation), anger, ROUTINE);
    }
}

fn starting_anger_at(game: &Game, nation: u8) -> i16 {
    if game.nation_texts[usize::from(nation)].control() != NationControl::HUMAN {
        return 0;
    }
    i16::from(game.header.difficulty()) * ANGER_FOR_EACH_DIFFICULTY_AT_A_PERSON
}

/// Places a tribe's capital at random on a new world. Gives whether it was placed.
fn place_capital(game: &mut Game, tribe: i16) -> bool {
    let Some((x, y)) = capital_square(game, tribe) else {
        return false;
    };
    game.tribes[tribe as usize].set_place(x as u8, y as u8);
    let settlement = create_village(game, tribe + FIRST_TRIBE_NATION, x, y);
    set_village(game, settlement);
    let record = game.current.settlement_record;
    game.settlements[record].mark_as_capital();
    let count = &mut game.tribe_settlement_counts[tribe as usize];
    *count = count.wrapping_add(1);
    *sketch_cell(game, x / CELL_SIDE, y / CELL_SIDE) = TAKEN_CELL;
    true
}

/// A square of open land for a capital, the tests on it loosening as the tries go on.
fn capital_square(game: &mut Game, tribe: i16) -> Option<(i16, i16)> {
    let width = game.map_size.width;
    let height = game.map_size.height;
    for tries in 1..=MOST_CAPITAL_TRIES {
        let x = rand_range(
            &mut game.random,
            CAPITAL_COLUMNS_KEPT_FROM_THE_EDGES,
            width - CAPITAL_COLUMNS_KEPT_FROM_THE_EDGES,
        );
        let y = rand_range(
            &mut game.random,
            CAPITAL_ROWS_KEPT_FROM_THE_EDGES,
            height - CAPITAL_ROWS_KEPT_FROM_THE_EDGES,
        );
        if is_capital_square(game, tribe, x, y, tries) {
            return Some((x, y));
        }
    }
    None
}

fn is_capital_square(game: &mut Game, tribe: i16, x: i16, y: i16, tries: i16) -> bool {
    if terrain_is_ocean(game, x, y) || map_get(game, x, y) & HILLY_TERRAIN != 0 {
        return false;
    }
    find_close_village(game, x, y, ANY_NATION, ANY_LAND);
    let distance = game.nearest_distance;
    if distance == 0 {
        return false;
    }
    if FIRST_DISTANCE_KEPT - tries / TRIES_FOR_EACH_SQUARE_LESS_KEPT > distance {
        return false;
    }
    if distance < CLOSE_DISTANCE
        && (CLOSE_DISTANCE - distance) * TRIES_FOR_EACH_SQUARE_CLOSER > tries
    {
        return false;
    }
    if tribe < WESTERN_TRIBES && x * TRIES_FOR_EACH_COLUMN > tries {
        return false;
    }
    *sketch_cell(game, x / CELL_SIDE, y / CELL_SIDE) == 0 || tries >= TRIES_BEFORE_A_TAKEN_CELL
}

/// Places a tribe's settlements on the map of America, near the squares the text named by
/// the tribe's adjective lists, the first of them its capital.
fn place_listed_settlements(game: &mut Game, host: &mut impl OpeningHost, tribe: i16) {
    let text_name = listed_settlements_text_name(game, tribe);
    text_open(&mut game.text_reader, host, Some(&text_name));
    let mut is_first = true;
    loop {
        text_get(&mut game.text_reader);
        let x = text_item_number(&mut game.text_reader);
        let y = text_item_number(&mut game.text_reader);
        if x <= 0 {
            return;
        }
        let Some((x, y)) = square_near_listed(game, x, y) else {
            continue;
        };
        let settlement = create_village(game, tribe + FIRST_TRIBE_NATION, x, y);
        if is_first {
            mark_listed_capital(game, settlement);
            is_first = false;
        }
    }
}

/// The tribe's adjective in capitals, as the text of its settlements is named.
fn listed_settlements_text_name(game: &Game, tribe: i16) -> Vec<u8> {
    const NAME_BYTES: usize = 0x50;
    let adjective = game.tribe_words[tribe as usize].adjective();
    let mut name = strings(&game.text_pool, adjective).to_vec();
    assert!(
        name.len() < NAME_BYTES,
        "{ROUTINE} copies a tribe's adjective of {} letters into {NAME_BYTES} bytes",
        name.len()
    );
    name.make_ascii_uppercase();
    name
}

// The original marks the capital through the number create_village gives, even when the
// table was full and it gave none.
fn mark_listed_capital(game: &mut Game, settlement: i16) {
    let position = field_position::<Settlement>(settlement, FLAGS_OFFSET);
    *table_byte_mut(&mut game.settlements, position, ROUTINE) |= CAPITAL_FLAG;
}

/// A square of open land within two squares of a listed one, the nearer the likelier, kept
/// three squares from any settlement at first, then two, then one.
fn square_near_listed(game: &mut Game, x: i16, y: i16) -> Option<(i16, i16)> {
    for tries in 1..=MOST_LISTED_SETTLEMENT_TRIES {
        let column_shift = triangular_shift(game);
        let row_shift = triangular_shift(game);
        let square = (x + column_shift, y + row_shift);
        if is_listed_square(game, square, tries) {
            return Some(square);
        }
    }
    None
}

fn triangular_shift(game: &mut Game) -> i16 {
    let first = rand_range(&mut game.random, -1, 1);
    first + rand_range(&mut game.random, -1, 1)
}

fn is_listed_square(game: &mut Game, (x, y): (i16, i16), tries: i16) -> bool {
    if !on_map(game.map_size, x, y) || !is_free_settling_land(game, x, y) {
        return false;
    }
    find_close_village(game, x, y, ANY_NATION, ANY_LAND);
    let distance_kept = if tries < LISTED_TRIES_KEEPING_THREE_SQUARES {
        3
    } else if tries < LISTED_TRIES_KEEPING_TWO_SQUARES {
        2
    } else {
        1
    };
    game.nearest_distance > distance_kept
}

/// Whether a square holds nothing yet and is land a settlement may stand on: neither
/// arctic, water, high ground, desert nor swamp.
fn is_free_settling_land(game: &Game, x: i16, y: i16) -> bool {
    const TUNDRA: i16 = 0;
    const PLAINS: i16 = 2;
    const MARSH: i16 = 6;
    const OPEN_LAND_MASK: i16 = 7;
    if feature_get(game, x, y) & OCCUPIED != 0 {
        return false;
    }
    let terrain = terrain_at(game, x, y);
    if terrain >= i16::from(ARCTIC) {
        return false;
    }
    let open_land = terrain & OPEN_LAND_MASK;
    (PLAINS..=MARSH).contains(&open_land) || open_land == TUNDRA
}

/// Scatters settlements from the tribes' capitals into empty cells of a new world until
/// enough have been tried for, or the table nearly fills.
fn scatter_settlements(
    game: &mut Game,
    host: &mut impl OpeningHost,
    controls: &Controls,
    mut scattered: i16,
) {
    let mut tries: i16 = 0;
    while scattered < SETTLEMENTS_WANTED
        && SETTLEMENTS_WANTED * TRIES_FOR_EACH_SETTLEMENT_WANTED > tries
        && game.header.settlement_count() < MOST_SETTLEMENTS
    {
        let tribe = tribe_with_a_settlement(game);
        let capital = &game.tribes[tribe as usize];
        let start = (
            i16::from(capital.x()) / CELL_SIDE,
            i16::from(capital.y()) / CELL_SIDE,
        );
        tries += 1;
        let Some(cell) = walk_to_an_empty_cell(game, start) else {
            continue;
        };
        settle_cell(game, cell);
        *sketch_cell(game, cell.0, cell.1) = TAKEN_CELL;
        scattered += 1;
        build_check(game, host, controls, PAGES_GO_ON);
    }
}

fn tribe_with_a_settlement(game: &mut Game) -> i16 {
    assert!(
        game.tribe_settlement_counts.iter().any(|&count| count != 0),
        "{ROUTINE} scatters settlements from capitals when no tribe has one, which the original never ends"
    );
    loop {
        let tribe = rand_range(&mut game.random, 0, TRIBE_COUNT as i16 - 1);
        if game.tribe_settlement_counts[tribe as usize] != 0 {
            return tribe;
        }
    }
}

/// Steps from a cell in random directions to the first cell not taken, or none once the
/// steps leave the cells.
fn walk_to_an_empty_cell(game: &mut Game, (mut column, mut row): (i16, i16)) -> Option<(i16, i16)> {
    loop {
        let direction = rand_range(&mut game.random, 0, 7) as usize;
        (column, row) = game.steps.neighbour(column, row, direction);
        if !(0..CELL_COLUMNS).contains(&column) || !(0..CELL_ROWS).contains(&row) {
            return None;
        }
        if *sketch_cell(game, column, row) == 0 {
            return Some((column, row));
        }
    }
}

/// Places a settlement on one of a cell's inner squares that is free settling land with
/// nothing around it, picked at random, for the tribe of the settlement nearest to it.
fn settle_cell(game: &mut Game, (column, row): (i16, i16)) {
    let (west, north) = (column * CELL_SIDE, row * CELL_SIDE);
    let mut candidates = 0;
    for y in CELL_INNER_SQUARES.map(|row_in_cell| north + row_in_cell) {
        for x in CELL_INNER_SQUARES.map(|column_in_cell| west + column_in_cell) {
            if is_scattered_settlement_square(game, x, y) {
                game.path_search.queue_columns[candidates] = x as u8;
                game.path_search.queue_rows[candidates] = y as u8;
                candidates += 1;
            }
        }
    }
    if candidates == 0 {
        return;
    }
    let picked = rand_range(&mut game.random, 0, candidates as i16 - 1) as usize;
    let x = i16::from(game.path_search.queue_columns[picked]);
    let y = i16::from(game.path_search.queue_rows[picked]);
    find_close_village(game, x, y, ANY_NATION, ANY_LAND);
    create_village(game, game.current.tribe_nation, x, y);
}

fn is_scattered_settlement_square(game: &Game, x: i16, y: i16) -> bool {
    if !on_map(game.map_size, x, y) || !is_free_settling_land(game, x, y) {
        return false;
    }
    (0..SQUARE_AND_ITS_NEIGHBOURS).all(|direction| {
        let (next_x, next_y) = game.steps.neighbour(x, y, direction);
        feature_get(game, next_x, next_y) & OCCUPIED == 0
    })
}

fn sketch_cell(game: &mut Game, column: i16, row: i16) -> &mut i8 {
    let is_on_the_sketch = (0..CELL_COLUMNS).contains(&column) && (0..CELL_ROWS).contains(&row);
    assert!(
        is_on_the_sketch,
        "{ROUTINE} marks cell ({column}, {row}), off the {CELL_COLUMNS} by {CELL_ROWS} cells"
    );
    &mut game.sketch.0[column as usize][row as usize]
}

/// Puts a brave of the settlement's tribe on land of the settlement's body within two
/// squares of it, where nothing stands, with the settlement as its home.
#[allow(clippy::too_many_arguments)]
fn place_brave(
    game: &mut Game,
    host: &mut (impl OpeningHost + SystemControls + CdPlayer + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    settlement_index: i16,
    fonts: PopupFonts,
) {
    let settlement = game.settlements[settlement_index as usize];
    let Some((x, y)) = brave_square(game, &settlement) else {
        return;
    };
    let unit = create_unit(
        game,
        host,
        clock,
        controls,
        report,
        i16::from(UnitKind::BRAVES.0),
        i16::from(settlement.owner()),
        x,
        y,
        fonts,
    );
    if unit >= 0 {
        game.units.records[unit as usize].set_home(settlement_index as i8);
    }
}

fn brave_square(game: &mut Game, settlement: &Settlement) -> Option<(i16, i16)> {
    let (home_x, home_y) = (i16::from(settlement.x()), i16::from(settlement.y()));
    let region = continent_at(game, home_x, home_y);
    for _ in 0..MOST_BRAVE_TRIES {
        let x = rand_range(&mut game.random, -BRAVE_DISTANCE, BRAVE_DISTANCE) + home_x;
        let y = rand_range(&mut game.random, -BRAVE_DISTANCE, BRAVE_DISTANCE) + home_y;
        let is_free_land_of_the_region = on_map(game.map_size, x, y)
            && continent_at(game, x, y) == region
            && !terrain_is_ocean(game, x, y)
            && feature_get(game, x, y) & OCCUPIED == 0;
        if is_free_land_of_the_region {
            return Some((x, y));
        }
    }
    None
}

/// Adds the settlement's tribe's level to the tribe's silver for every mountain within two
/// squares of the settlement.
fn add_silver_of_mountains(game: &mut Game, settlement_index: i16) {
    set_village(game, settlement_index);
    let settlement = game.settlements[game.current.settlement_record];
    let (home_x, home_y) = (i16::from(settlement.x()), i16::from(settlement.y()));
    let mountains = (home_y - SILVER_DISTANCE..=home_y + SILVER_DISTANCE)
        .flat_map(|y| (home_x - SILVER_DISTANCE..=home_x + SILVER_DISTANCE).map(move |x| (x, y)))
        .filter(|&(x, y)| terrain_at(game, x, y) == MOUNTAINS)
        .count();
    let tribe = &mut game.tribes[game.current.tribe_record];
    let level = i16::from(tribe.level());
    let mut silver = tribe.silver_base();
    for _ in 0..mountains {
        silver = silver.wrapping_add(level);
    }
    tribe.set_silver_base(silver);
}

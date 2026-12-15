//! Founding a colony: the limit on how many there may be, the new record's first values,
//! and the colony's first look at its people and its land.

use crate::colony::{
    Colony, BELLS_OFFSET, BUILDINGS_SEEN_OFFSET, BUILDING_BITS_OFFSET, CAPITOL_LEVEL_OFFSET,
    CUSTOM_HOUSE_GOODS_OFFSET, HAMMERS_OFFSET, POPULATION_OFFSET, POPULATION_SEEN_OFFSET,
    STATUS_OFFSET, STOCK_OFFSET, WAREHOUSE_LEVEL_OFFSET, WORKPLACES_OFFSET, WORKPLACE_COUNT,
};
use crate::colony_base::compute_colony_parameters;
use crate::colony_facts::set_building;
use crate::colony_people::set_specialty;
use crate::colony_sight::coronado_colony;
use crate::control_chain::Controls;
use crate::current::set_colony;
use crate::custom_house::custom_set;
use crate::directions::water_access;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::job_setting::set_job;
use crate::land_claims::colony_indian_table;
use crate::map::on_map;
use crate::map_planes::{continent_at, feature_loc};
use crate::nation::{has_father, is_played_by_a_person, EUROPEAN_NATION_COUNT};
use crate::popup_text::PopupFonts;
use crate::text_dialogs::show_text_dialog_1018_b3d1;
use crate::unit_chain::guy_number_of_unit;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "create_colony";
const NO_COLONY: i16 = -1;
const MOST_COLONIES: i16 = 0x30;
const TOO_MANY_COLONIES_TEXT: &[u8] = b"TOOMANYCOLONIES";
/// The feature bit of a square that holds a colony or a native settlement.
pub(crate) const SETTLEMENT_FEATURE: u8 = 2;

const AI_FLAGS_OFFSET: usize = 27;
const AI_PLAN_FLAGS_OFFSET: usize = 29;
const AI_IDLE_TURNS_OFFSET: usize = 140;
const WANT_DEFENDERS_OFFSET: usize = 142;
const TURNS_SINCE_SHIP_OFFSET: usize = 143;
const CHANGED_OFFSET: usize = 144;
const MINE_OFFSET: usize = 151;
const BONUS_HAMMERS_OFFSET: usize = 152;
/// The fields a new colony starts with at nought, each as its offset and its width.
const FIELDS_CLEARED_FIRST: [(usize, usize); 14] = [
    (AI_FLAGS_OFFSET, 1),
    (STATUS_OFFSET, 1),
    (AI_PLAN_FLAGS_OFFSET, 1),
    (POPULATION_OFFSET, 1),
    (HAMMERS_OFFSET, 2),
    (WAREHOUSE_LEVEL_OFFSET, 1),
    (CAPITOL_LEVEL_OFFSET, 1),
    (BONUS_HAMMERS_OFFSET, 2),
    (MINE_OFFSET, 1),
    (CHANGED_OFFSET, 2),
    (AI_IDLE_TURNS_OFFSET, 1),
    (WANT_DEFENDERS_OFFSET, 1),
    (TURNS_SINCE_SHIP_OFFSET, 1),
    (BELLS_OFFSET, 4),
];
const NO_WANTED_GOODS: i8 = -1;
const FIRST_BELLS_FOR_FULL_SUPPORT: i32 = 100;
const CUSTOM_HOUSE_GOODS_BYTES: usize = 2;
const BUILDING_BITS_BYTES: usize = 6;
const STOCK_BYTES: usize = 0x20;
const NOBODY_AT_WORK: u8 = 0xff;
/// The goods the custom house starts out selling: all but food, lumber, horses, trade goods,
/// tools and muskets.
const GOODS_SOLD_AT_FIRST: [i16; 10] = [1, 2, 3, 4, 6, 7, 9, 0xa, 0xb, 0xc];
const TOWN_HALL: i16 = 9;
const CARPENTERS_SHOP: i16 = 0x23;

const FIRST_JOB: i16 = 0;
const FIRST_PERSON: i16 = 0;
const FREE_COLONIST: i16 = 0x1c;

const POWERS_SEEING: usize = 4;
const FIRST_SEEN_POPULATION: u8 = 1;
const FIRST_SEEN_BUILDINGS: u8 = 0;
/// The body of water a port must reach: the open ocean.
const OPEN_OCEAN: u8 = 1;
const FIRST_CONSTRUCTION: u8 = 0xf;
const FIRST_CONSTRUCTION_IN_A_PORT: u8 = 6;
const FRANCISCO_DE_CORONADO: i16 = 6;

/// The original's `create_colony`: founds a colony for `nation` on a square, after the last
/// colony in the table, with the unit given as its first colonist, and gives its number.
/// Gives -1 when there are too many colonies, which a person's power is told, or when the
/// square is off the map.
#[allow(clippy::too_many_arguments)]
pub fn create_colony(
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
    nation: i16,
    x: i16,
    y: i16,
    unit: i16,
    fonts: PopupFonts,
) -> i16 {
    let colony_count = game.header.colony_count();
    if colony_count >= MOST_COLONIES {
        if is_played_by_a_person(&game.nation_texts, nation, ROUTINE) {
            show_text_dialog_1018_b3d1(game, host, controls, report, TOO_MANY_COLONIES_TEXT, fonts);
        }
        return NO_COLONY;
    }
    if !on_map(game.map_size, x, y) {
        return NO_COLONY;
    }
    let colony = colony_count;
    game.header.set_colony_count(colony_count.wrapping_add(1));
    count_new_colony(game, nation);
    set_colony(game, colony);
    *feature_loc(game, x, y) |= SETTLEMENT_FEATURE;
    write_first_values(current_colony_mut(game), nation as u8, x as u8, y as u8);
    open_custom_house_and_buildings(game);
    compute_colony_parameters(game, host, clock, controls, report, fonts);
    clear_stock_and_workplaces(current_colony_mut(game));
    if unit >= 0 {
        bring_in_first_colonist(game, host, clock, controls, report, colony, unit, fonts);
    }
    colony_indian_table(game, host, controls, report, fonts);
    compute_colony_parameters(game, host, clock, controls, report, fonts);
    note_first_sight(current_colony_mut(game));
    if water_access(game, x, y) && continent_at(game, game.ocean_x, game.ocean_y) == OPEN_OCEAN {
        current_colony_mut(game).mark_as_port();
    }
    choose_first_construction(current_colony_mut(game));
    show_to_coronados_powers(game, host, controls, report, fonts);
    colony
}

fn count_new_colony(game: &mut Game, nation: i16) {
    let count = usize::try_from(nation)
        .ok()
        .filter(|&power| power < usize::from(EUROPEAN_NATION_COUNT))
        .and_then(|power| game.standings.colony_counts.get_mut(power))
        .unwrap_or_else(|| panic!("{ROUTINE} counts a colony of nation {nation}, not a power"));
    *count = count.wrapping_add(1);
}

fn current_colony_mut(game: &mut Game) -> &mut Colony {
    &mut game.colonies[game.current.colony_record]
}

fn write_first_values(colony: &mut Colony, nation: u8, x: u8, y: u8) {
    colony.set_nation(nation);
    colony.set_x(x);
    colony.set_y(y);
    for (offset, width) in FIELDS_CLEARED_FIRST {
        colony.0[offset..][..width].fill(0);
    }
    colony.set_wanted_goods(NO_WANTED_GOODS);
    colony.set_bells_for_full_support(FIRST_BELLS_FOR_FULL_SUPPORT);
    colony.0[CUSTOM_HOUSE_GOODS_OFFSET..][..CUSTOM_HOUSE_GOODS_BYTES].fill(0);
}

fn open_custom_house_and_buildings(game: &mut Game) {
    for goods in GOODS_SOLD_AT_FIRST {
        custom_set(game, goods, true);
    }
    current_colony_mut(game).0[BUILDING_BITS_OFFSET..][..BUILDING_BITS_BYTES].fill(0);
    set_building(game, CARPENTERS_SHOP, true);
    set_building(game, TOWN_HALL, true);
}

fn clear_stock_and_workplaces(colony: &mut Colony) {
    colony.0[STOCK_OFFSET..][..STOCK_BYTES].fill(0);
    colony.0[WORKPLACES_OFFSET..][..WORKPLACE_COUNT].fill(NOBODY_AT_WORK);
}

/// Puts the founding unit to work at the first job, or, where it is not on the colony's
/// square, makes a free colonist the colony's one person in its place.
#[allow(clippy::too_many_arguments)]
fn bring_in_first_colonist(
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
    colony: i16,
    unit: i16,
    fonts: PopupFonts,
) {
    let colonist = guy_number_of_unit(game, unit);
    if colonist >= 0 {
        set_job(
            game, host, clock, controls, report, colonist, FIRST_JOB, fonts,
        );
        return;
    }
    game.colonies[colony as usize].set_population(1);
    set_job(
        game,
        host,
        clock,
        controls,
        report,
        FIRST_PERSON,
        FIRST_JOB,
        fonts,
    );
    set_specialty(game, FIRST_PERSON, FREE_COLONIST);
}

fn note_first_sight(colony: &mut Colony) {
    colony.0[POPULATION_SEEN_OFFSET..][..POWERS_SEEING].fill(FIRST_SEEN_POPULATION);
    colony.0[BUILDINGS_SEEN_OFFSET..][..POWERS_SEEING].fill(FIRST_SEEN_BUILDINGS);
}

fn choose_first_construction(colony: &mut Colony) {
    let item = if colony.is_port() {
        FIRST_CONSTRUCTION_IN_A_PORT
    } else {
        FIRST_CONSTRUCTION
    };
    colony.set_construction_item(item);
}

fn show_to_coronados_powers(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    for power in 0..i16::from(EUROPEAN_NATION_COUNT) {
        if has_father(&game.nations, power, FRANCISCO_DE_CORONADO) {
            let colony = game.current.colony_requested;
            coronado_colony(game, host, controls, report, colony, power, fonts);
        }
    }
}

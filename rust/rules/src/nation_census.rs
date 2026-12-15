//! Recounts the figures the game keeps about one European power from its units and colonies.

use crate::arithmetic::plus;
use crate::close_route::move_dist;
use crate::colony::{AI_BESIEGED_FLAG, AI_BLOCKADED_FLAG};
use crate::combat_strength::get_combat;
use crate::control_chain::Controls;
use crate::current::{set_colony, set_village};
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map::on_map;
use crate::map_planes::{is_city, is_colony, land_region_at};
use crate::map_searches::{find_colony, top_unit_in_square};
use crate::nation::{NationControl, EUROPEAN_NATION_COUNT};
use crate::popup_text::PopupFonts;
use crate::ranking::TALLIED_UNIT_KIND_COUNT;
use crate::regions::REGION_COUNT;

use crate::unit::{Orders, Unit, UnitKind};
use crate::unit_chain::next_unit;
use crate::unit_facts::{get_unit_region, is_ship, job_of_unit};
use crate::unit_type::{self, unit_type_byte};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "collect_stats";

type Square = (i16, i16);

/// Region flags: what stands on a body of land besides the counted power's own colonies.
const NATIVE_SETTLEMENT_IN_REGION: u8 = 0x01;
const RIVAL_UNITS_IN_REGION: u8 = 0x02;
const RIVAL_COLONY_IN_REGION: u8 = 0x04;
const GARRISON_OUTSIDE_COLONY_IN_REGION: u8 = 0x08;

/// A unit off the map stands at a column that says where it is and whose it is: these are
/// subtracted from the owner's number and kept to a byte.
const SAILING_TO_EUROPE_COLUMN_BASE: u8 = 12;
const SAILING_TO_AMERICA_COLUMN_BASE: u8 = 16;
const IN_EUROPE_COLUMN_BASE: u8 = 20;
/// The missions computer players give units sent to defend a colony.
const COLONY_DEFENCE_MISSIONS: [i8; 2] = [0x41, 0x47];
const LEAST_DEFENCE_OF_A_GARRISON: u8 = 1;

/// How far around a colony ships are looked for, and how near by sea they must be.
const SHIP_SEARCH_REACH: i16 = 5;
const SHIP_THREAT_STEPS: i16 = 5;
const SEA_SEARCH: i16 = 1;
const SHIP_SEARCH_LIMIT: i16 = 8;

/// The farmland of a body of land worth founding a colony on.
const FARMLAND_WORTH_CLAIMING: u8 = 8;

/// How many colonies of the last power counted have enemy warships near, and how many people
/// live in them. Frigates blockade; other warships besiege.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SiegeTally {
    pub colonies_besieged: u8,
    pub colonies_blockaded: u8,
    pub population_besieged: i16,
    pub population_blockaded: i16,
}

impl SiegeTally {
    pub const NONE: SiegeTally = SiegeTally {
        colonies_besieged: 0,
        colonies_blockaded: 0,
        population_besieged: 0,
        population_blockaded: 0,
    };
}

/// The original's `collect_stats`: clears and recounts what the game keeps about one European
/// power: its units, ships, colonies, people and strength, overall and for each body of land,
/// and which of its colonies enemy warships threaten. A unit of the power with no home colony
/// is given the colony on its square. The current colony is put back afterwards; the current
/// settlement is left at the last one.
pub fn collect_stats(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    nation: i16,
    fonts: PopupFonts,
) {
    let power = power_index(nation);
    clear_counts(game, power);
    let current_colony = game.current.colony_record;
    for unit_index in 0..game.header.unit_count() {
        count_unit(game, host, controls, report, power, unit_index, fonts);
    }
    game.siege = SiegeTally::NONE;
    for colony in 0..game.header.colony_count() {
        set_colony(game, colony);
        count_colony(game, host, controls, report, power, fonts);
    }
    for settlement in 0..game.header.settlement_count() {
        set_village(game, settlement);
        mark_settlement_region(game);
    }
    count_unclaimed_regions(game, power);
    average_colony_size(game, power);
    game.current.colony_record = current_colony;
}

fn power_index(nation: i16) -> usize {
    usize::try_from(nation)
        .ok()
        .filter(|&power| power < usize::from(EUROPEAN_NATION_COUNT))
        .unwrap_or_else(|| {
            panic!("{ROUTINE} counts nation {nation}, outside the four European powers")
        })
}

fn clear_counts(game: &mut Game, power: usize) {
    let standings = &mut game.standings;
    standings.unit_counts[power] = 0;
    standings.colony_counts[power] = 0;
    standings.free_colonists[power] = 0;
    standings.colony_populations[power] = 0;
    standings.populations[power] = 0;
    standings.defence_strengths[power] = 0;
    standings.cargo_capacities[power] = 0;
    standings.ship_counts[power] = 0;
    standings.armed_ship_counts[power] = 0;
    standings.military_powers[power] = 0;
    standings.field_attack_strengths[power] = 0;
    standings.unit_tallies[power] = [0; TALLIED_UNIT_KIND_COUNT];
    standings.ships_in_transit[power] = 0;
    standings.europe_land_unit_counts[power] = 0;
    standings.average_colony_sizes[power] = 0;
    let regions = &mut game.regions;
    regions.flags = [0; REGION_COUNT];
    regions.unit_counts[power] = [0; REGION_COUNT];
    regions.colony_counts[power] = [0; REGION_COUNT];
    regions.populations[power] = [0; REGION_COUNT];
    regions.defences[power] = [0; REGION_COUNT];
    regions.attacks[power] = [0; REGION_COUNT];
    regions.field_attacks[power] = [0; REGION_COUNT];
}

fn unit_record(game: &Game, unit_index: i16) -> &Unit {
    usize::try_from(unit_index)
        .ok()
        .and_then(|index| game.units.records.get(index))
        .unwrap_or_else(|| panic!("{ROUTINE} reads unit {unit_index}, outside the unit table"))
}

fn kind_byte(game: &Game, kind: UnitKind, field_offset: usize) -> u8 {
    unit_type_byte(&game.unit_types, kind, field_offset, ROUTINE)
}

fn region_slot(region: i16) -> Option<usize> {
    usize::try_from(region).ok()
}

fn count_unit(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    power: usize,
    unit_index: i16,
    fonts: PopupFonts,
) {
    let owner = unit_record(game, unit_index).owner_nation();
    let region = region_slot(get_unit_region(game, unit_index));
    if usize::from(owner) != power {
        if let Some(region) = region.filter(|_| owner < EUROPEAN_NATION_COUNT) {
            game.regions.flags[region] |= RIVAL_UNITS_IN_REGION;
        }
        return;
    }
    let kind = unit_record(game, unit_index).kind();
    if usize::from(kind.0) < TALLIED_UNIT_KIND_COUNT {
        plus(
            &mut game.standings.unit_tallies[power][usize::from(kind.0)],
            1,
        );
    }
    if is_ship(kind) {
        count_ship(game, power, unit_index);
    } else {
        count_land_unit_placement(game, power, unit_index, region);
    }
    give_home_colony_if_missing(game, host, controls, report, unit_index, fonts);
    count_unit_and_people(game, power, unit_index, region);
    if !is_ship(kind) {
        count_land_strength(game, power, unit_index, region);
    }
}

fn count_ship(game: &mut Game, power: usize, unit_index: i16) {
    let ship = unit_record(game, unit_index);
    let column = ship.x();
    let kind = ship.kind();
    let owner = power as u8;
    let holds = kind_byte(game, kind, unit_type::HOLDS_OFFSET);
    let is_armed = kind_byte(game, kind, unit_type::ATTACK_OFFSET) != 0;
    let standings = &mut game.standings;
    for column_base in [
        SAILING_TO_EUROPE_COLUMN_BASE,
        SAILING_TO_AMERICA_COLUMN_BASE,
    ] {
        if column == owner.wrapping_sub(column_base) {
            standings.ships_in_transit[power] = standings.ships_in_transit[power].wrapping_add(1);
        }
    }
    plus(&mut standings.cargo_capacities[power], i16::from(holds));
    plus(&mut standings.ship_counts[power], 1);
    if is_armed {
        standings.armed_ship_counts[power] = standings.armed_ship_counts[power].wrapping_add(1);
    }
}

fn count_land_unit_placement(
    game: &mut Game,
    power: usize,
    unit_index: i16,
    region: Option<usize>,
) {
    let unit = unit_record(game, unit_index);
    let (x, y) = (unit.x(), unit.y());
    let kind = unit.kind();
    let orders = unit.orders();
    if x == (power as u8).wrapping_sub(IN_EUROPE_COLUMN_BASE) {
        let in_europe = &mut game.standings.europe_land_unit_counts[power];
        *in_europe = in_europe.wrapping_add(1);
    }
    let is_garrison_outside_colony = kind_byte(game, kind, unit_type::DEFENCE_OFFSET)
        > LEAST_DEFENCE_OF_A_GARRISON
        && (orders == Orders::FORTIFY || orders == Orders::FORTIFIED)
        && is_colony(game, i16::from(x), i16::from(y)) < 0;
    if let Some(region) = region.filter(|_| is_garrison_outside_colony) {
        game.regions.flags[region] |= GARRISON_OUTSIDE_COLONY_IN_REGION;
    }
}

fn give_home_colony_if_missing(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit_index: i16,
    fonts: PopupFonts,
) {
    let unit = unit_record(game, unit_index);
    if unit.home() >= 0 {
        return;
    }
    let (x, y) = (i16::from(unit.x()), i16::from(unit.y()));
    let home = find_colony(game, host, controls, report, x, y, fonts);
    game.units.records[unit_index as usize].set_home(home as i8);
}

fn count_unit_and_people(game: &mut Game, power: usize, unit_index: i16, region: Option<usize>) {
    let is_free_colonist = unit_record(game, unit_index).kind() == UnitKind::COLONISTS;
    let is_colonist = job_of_unit(game, unit_index) >= 0;
    let standings = &mut game.standings;
    standings.unit_counts[power] = standings.unit_counts[power].wrapping_add(1);
    if let Some(region) = region {
        let in_region = &mut game.regions.unit_counts[power][region];
        *in_region = in_region.wrapping_add(1);
    }
    if is_free_colonist {
        standings.free_colonists[power] = standings.free_colonists[power].wrapping_add(1);
    }
    if is_colonist {
        plus(&mut standings.populations[power], 1);
        if let Some(region) = region {
            plus(&mut game.regions.populations[power][region], 1);
        }
    }
}

fn count_land_strength(game: &mut Game, power: usize, unit_index: i16, region: Option<usize>) {
    let defence = get_combat(game, unit_index, false);
    plus(&mut game.standings.defence_strengths[power], defence);
    if let Some(region) = region {
        plus(&mut game.regions.defences[power][region], defence);
    }
    let attack = get_combat(game, unit_index, true);
    let military_power = &mut game.standings.military_powers[power];
    *military_power = military_power.wrapping_add(attack as u16);
    if let Some(region) = region {
        plus(&mut game.regions.attacks[power][region], attack);
    }
    if is_in_the_field(game, power, unit_index) {
        plus(&mut game.standings.field_attack_strengths[power], attack);
        if let Some(region) = region {
            plus(&mut game.regions.field_attacks[power][region], attack);
        }
    }
}

/// Whether a unit counts towards its power's strength in the field: outside any colony or
/// settlement, or a computer player's unit not sent to defend a colony.
fn is_in_the_field(game: &Game, power: usize, unit_index: i16) -> bool {
    let unit = unit_record(game, unit_index);
    if is_city(game, i16::from(unit.x()), i16::from(unit.y())) < 0 {
        return true;
    }
    game.nation_texts[power].control() != NationControl::HUMAN
        && !COLONY_DEFENCE_MISSIONS.contains(&unit.mission())
}

fn count_colony(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    power: usize,
    fonts: PopupFonts,
) {
    let colony = &game.colonies[game.current.colony_record];
    let owner = colony.nation();
    let region = region_slot(land_region_at(
        game,
        i16::from(colony.x()),
        i16::from(colony.y()),
    ));
    if usize::from(owner) != power {
        if let Some(region) = region {
            game.regions.flags[region] |= RIVAL_COLONY_IN_REGION;
        }
        return;
    }
    count_colony_people(game, power, region);
    mark_threatening_ships(game, host, controls, report, power, fonts);
    tally_siege(game);
}

fn current_colony_population(game: &Game) -> i16 {
    i16::from(game.colonies[game.current.colony_record].population())
}

fn count_colony_people(game: &mut Game, power: usize, region: Option<usize>) {
    let population = current_colony_population(game);
    let standings = &mut game.standings;
    standings.colony_counts[power] = standings.colony_counts[power].wrapping_add(1);
    let size_total = &mut standings.average_colony_sizes[power];
    *size_total = size_total.wrapping_add(population);
    plus(&mut standings.populations[power], population);
    plus(&mut standings.colony_populations[power], population);
    if let Some(region) = region {
        let in_region = &mut game.regions.colony_counts[power][region];
        *in_region = in_region.wrapping_add(1);
        plus(&mut game.regions.populations[power][region], population);
    }
}

fn current_colony_square(game: &Game) -> Square {
    let colony = &game.colonies[game.current.colony_record];
    (i16::from(colony.x()), i16::from(colony.y()))
}

/// Clears the current colony's siege flags and sets them again for every enemy warship
/// within reach by sea. Only stacks whose top unit is not the power's own are looked through,
/// but every warship in such a stack counts, the power's own included.
fn mark_threatening_ships(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    power: usize,
    fonts: PopupFonts,
) {
    let record = game.current.colony_record;
    let flags = game.colonies[record].ai_flags();
    game.colonies[record].set_ai_flags(flags & !(AI_BESIEGED_FLAG | AI_BLOCKADED_FLAG));
    for row_offset in -SHIP_SEARCH_REACH..=SHIP_SEARCH_REACH {
        for column_offset in -SHIP_SEARCH_REACH..=SHIP_SEARCH_REACH {
            let (colony_x, colony_y) = current_colony_square(game);
            let square = (colony_x + column_offset, colony_y + row_offset);
            if !on_map(game.map_size, square.0, square.1) {
                continue;
            }
            let top = top_unit_in_square(game, host, controls, report, square.0, square.1, fonts);
            if top < 0 || usize::from(unit_record(game, top).owner_nation()) == power {
                continue;
            }
            mark_ships_in_stack(game, host, controls, report, top, square, fonts);
        }
    }
}

fn mark_ships_in_stack(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    top: i16,
    square: Square,
    fonts: PopupFonts,
) {
    let mut unit_index = top;
    while unit_index >= 0 {
        let kind = unit_record(game, unit_index).kind();
        let is_warship = is_ship(kind) && kind_byte(game, kind, unit_type::ATTACK_OFFSET) != 0;
        if is_warship {
            let colony_square = current_colony_square(game);
            let steps = move_dist(
                game,
                host,
                controls,
                report,
                square,
                colony_square,
                SEA_SEARCH,
                SHIP_SEARCH_LIMIT,
                fonts,
            );
            if (0..=SHIP_THREAT_STEPS).contains(&steps) {
                let threat = if kind == UnitKind::FRIGATE {
                    AI_BLOCKADED_FLAG
                } else {
                    AI_BESIEGED_FLAG
                };
                let record = game.current.colony_record;
                let flags = game.colonies[record].ai_flags();
                game.colonies[record].set_ai_flags(flags | threat);
            }
        }
        unit_index = next_unit(&game.units, unit_index);
    }
}

fn tally_siege(game: &mut Game) {
    let flags = game.colonies[game.current.colony_record].ai_flags();
    let population = current_colony_population(game);
    let siege = &mut game.siege;
    if flags & AI_BLOCKADED_FLAG != 0 {
        siege.colonies_blockaded = siege.colonies_blockaded.wrapping_add(1);
        siege.population_blockaded = siege.population_blockaded.wrapping_add(population);
    }
    if flags & AI_BESIEGED_FLAG != 0 {
        siege.colonies_besieged = siege.colonies_besieged.wrapping_add(1);
        siege.population_besieged = siege.population_besieged.wrapping_add(population);
    }
}

fn mark_settlement_region(game: &mut Game) {
    let settlement = &game.settlements[game.current.settlement_record];
    let (x, y) = (i16::from(settlement.x()), i16::from(settlement.y()));
    if let Some(region) = region_slot(land_region_at(game, x, y)) {
        game.regions.flags[region] |= NATIVE_SETTLEMENT_IN_REGION;
    }
}

fn count_unclaimed_regions(game: &mut Game, power: usize) {
    let regions = &mut game.regions;
    for region in 0..REGION_COUNT {
        let is_unclaimed = regions.farmland[region] >= FARMLAND_WORTH_CLAIMING
            && regions.colony_counts[power][region] == 0;
        if is_unclaimed {
            regions.unclaimed_count = regions.unclaimed_count.wrapping_add(1);
        }
    }
}

fn average_colony_size(game: &mut Game, power: usize) {
    let standings = &mut game.standings;
    let colony_count = standings.colony_counts[power];
    if colony_count != 0 {
        standings.average_colony_sizes[power] /= i16::from(colony_count);
    }
}

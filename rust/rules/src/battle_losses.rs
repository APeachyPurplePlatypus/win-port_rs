//! What happens to the unit that loses a fight: captured, demoted, boarded, damaged or lost.

use std::cell::RefCell;

use crate::arithmetic::{max_int_1020_a887, min_char_ptr_1020_b2f3, minimax};
use crate::cargo::{stow_cargo, unload_cargo};
use crate::cargo_capture::capture_cargo;
use crate::colony::{self, COLONY_RECORD_BYTES, COLONY_TABLE_CAPACITY};
use crate::colony_facts::colony_has_building;
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::map::{map_dist, on_map};
use crate::map_planes::terrain_is_ocean;
use crate::message_arguments::{
    popup_say, set_name_slot_1020_a94a, set_text_arg_char_1020_a973, set_text_arg_i_1020_a926,
};
use crate::music::new_mood;
use crate::nation::{
    is_played_by_a_person, EUROPEAN_NATION_COUNT, LEADER_NAME_OFFSET, START_COLUMN_OFFSET,
    START_ROW_OFFSET, TAX_OFFSET,
};
use crate::nation_words::get_adjective;
use crate::ownership::set_owner;
use crate::popup_text::PopupFonts;
use crate::purchase::{Purchase, PURCHASE_COUNT, PURCHASE_RECORD_BYTES};
use crate::random::rand_range;
use crate::record::{field_position, table_byte};
use crate::shared_host::SharedHost;
use crate::sound::sound_play;
use crate::stack::cargo_check;
use crate::stack_placing::{put_down_unit, Square};
use crate::text::terminated_text;
use crate::text_dialogs::popm;
use crate::unit::{Orders, Specialty, Unit, UnitKind, CONDITION_FLAGS_OFFSET};
use crate::unit_chain::{next_unit, pick_up_unit, top_unit};
use crate::unit_facts::is_ship;
use crate::unit_removal::delete_unit;
use crate::unit_type::{
    unit_type_byte, ATTACK_OFFSET, DEFENCE_OFFSET, GUNS_OFFSET, HOLDS_OFFSET, HULL_OFFSET,
    NAME_OFFSET,
};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "special_kill";

/// A loser at this index or past it is left alone.
const FIRST_UNIT_LEFT_ALONE: i16 = 0x12c;
const KILLED: i16 = 1;
const SPARED: i16 = 0;
/// The attacker a ship is taken to have fought when there is no winner.
const ATTACKER_WITHOUT_A_WINNER: UnitKind = UnitKind::PRIVATEER;

/// A brave flagged so has won at a colony, and always leaves its arms when beaten.
const WON_AT_A_COLONY_FLAG: u8 = 0x10;
/// A unit flagged so was lent by the crown.
const LENT_BY_THE_CROWN_FLAG: u8 = 0x40;
const DAMAGED_FLAG: u8 = 0x80;
const HORSES_A_MOUNTED_BRAVE_LEAVES: i16 = 0x19;

const SOLDIER_SPECIALTY: Specialty = Specialty(21);
const MISSIONARY_SPECIALTY: Specialty = Specialty(24);
const FREED_COLONIST_SPECIALTY: Specialty = Specialty(0x1c);
const CAPTURED_VALUE_SCALE: i16 = 100;
const CAPTURE_FIGURE: i16 = 1;
const DEMOTION_FIGURE: i16 = 1;
const SHIP_FIGURE: i16 = 0;

const SOUND_OF_BOARDING: u16 = 0x4d;
const SOUND_OF_SINKING: u16 = 0x57;
const MOOD_OF_A_LOSS: i16 = 1;
const MOOD_OF_A_VICTORY: i16 = 4;

/// A power with more armed ships than this, or more unarmed ones, does not have them damaged.
const SHIPS_KEPT_FROM_DAMAGE: i16 = 8;
const TURN_CARAVELS_ARE_LOST: i16 = 0x50;
const FEWEST_SHIPS_KEPT: i16 = 2;
const MEN_O_WAR_KEPT: u8 = 2;
const LEAST_ROOM_KEPT: i16 = 3;
const MOST_ROOM_KEPT: i16 = 6;
const POPULATION_SHIFT: u8 = 2;

const DOCKS: i16 = 7;
const NO_COLONY_FOUND: i16 = 0x3e7;
const FARTHEST_DISTANCE: i16 = 0x270f;
/// A power's Europe is the square this far before its number.
const EUROPE_SQUARE_BELOW_NATION: i16 = 0x14;
const DAMAGE_BY_LAND_SCALE: i16 = 2;
const FRIGATE_REPAIR_TURNS: i16 = 4;
const MAN_O_WAR_REPAIR_TURNS: i16 = 8;

/// The winner's nation where there is no winner, which the original leaves unset.
const UNSET_NATION: i16 = 0;

/// The two sides of a fight, as the loser's fate is decided.
struct Fight {
    loser: i16,
    winner: i16,
    loser_nation: i16,
    winner_nation: i16,
    attacker_kind: UnitKind,
    show: bool,
    x: i16,
    y: i16,
}

/// The original's `special_kill_stack`: [`special_kill`] for every unit of `unit`'s stack,
/// from the top down. A unit lost moves the records after it down one, so the next unit and
/// the winner are counted down past it.
#[allow(clippy::too_many_arguments)]
pub fn special_kill_stack(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit: i16,
    winner: i16,
    show: bool,
    x: i16,
    y: i16,
    fonts: PopupFonts,
) {
    let mut winner = winner;
    let mut next = top_unit(&game.units, unit);
    while next >= 0 {
        let loser = next;
        next = next_unit(&game.units, loser);
        let outcome = special_kill(
            game, host, controls, report, loser, winner, show, x, y, fonts,
        );
        if outcome == SPARED {
            continue;
        }
        if next > loser {
            next -= 1;
        }
        if winner > loser {
            winner -= 1;
        }
    }
}

/// The original's `special_kill`: what happens to `loser`, beaten by `winner` (below nought
/// for none) over the square `x`, `y`. A captured unit changes sides, a soldier is demoted,
/// artillery is damaged before it is lost, a ship is boarded and then damaged or sunk; each
/// is told of when `show` is set. Gives 1 when the loser is lost and its record freed.
#[allow(clippy::too_many_arguments)]
pub fn special_kill(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    loser: i16,
    winner: i16,
    show: bool,
    x: i16,
    y: i16,
    fonts: PopupFonts,
) -> i16 {
    if loser >= FIRST_UNIT_LEFT_ALONE {
        return SPARED;
    }
    let loser_nation = i16::from(unit_record(game, loser).owner_nation());
    let (winner_nation, attacker_kind) = if winner < 0 {
        (UNSET_NATION, ATTACKER_WITHOUT_A_WINNER)
    } else {
        let record = unit_record(game, winner);
        (i16::from(record.owner_nation()), record.kind())
    };
    let fight = Fight {
        loser,
        winner,
        loser_nation,
        winner_nation,
        attacker_kind,
        show,
        x,
        y,
    };
    if winner >= 0 {
        let is_at_sea = is_fought_at_sea(game, &fight);
        take_arms_from_a_brave(game, &fight);
        if is_captured(game, &fight, is_at_sea) {
            capture(game, host, controls, report, &fight, fonts);
            return SPARED;
        }
        let winner_is_a_ship = is_ship(unit_record(game, winner).kind());
        if !winner_is_a_ship
            && !is_at_sea
            && is_demoted_or_damaged(game, host, controls, report, &fight, fonts)
        {
            return SPARED;
        }
        if is_ship(loser_kind(game, &fight)) && winner_is_a_ship {
            board(game, host, controls, report, &fight, fonts);
        }
    }
    let is_naval = is_ship(loser_kind(game, &fight));
    let is_lost = if is_naval {
        say_the_loser(game, &fight);
        let is_damaged = is_ship_damaged(game, &fight);
        !is_damaged || !send_for_repair(game, host, controls, report, &fight, fonts)
    } else {
        true
    };
    if !is_lost {
        return SPARED;
    }
    lose(game, host, controls, report, &fight, is_naval, fonts);
    KILLED
}

fn unit_record(game: &Game, unit: i16) -> &Unit {
    usize::try_from(unit)
        .ok()
        .and_then(|index| game.units.records.get(index))
        .unwrap_or_else(|| panic!("{ROUTINE} reads unit {unit}, outside the unit table"))
}

fn unit_record_mut(game: &mut Game, unit: i16) -> &mut Unit {
    usize::try_from(unit)
        .ok()
        .and_then(|index| game.units.records.get_mut(index))
        .unwrap_or_else(|| panic!("{ROUTINE} writes unit {unit}, outside the unit table"))
}

fn loser_kind(game: &Game, fight: &Fight) -> UnitKind {
    unit_record(game, fight.loser).kind()
}

fn kind_byte(game: &Game, kind: UnitKind, field_offset: usize) -> u8 {
    unit_type_byte(&game.unit_types, kind, field_offset, ROUTINE)
}

fn kind_name(game: &Game, kind: UnitKind) -> i16 {
    let low = kind_byte(game, kind, NAME_OFFSET);
    let high = kind_byte(game, kind, NAME_OFFSET + 1);
    i16::from_le_bytes([low, high])
}

/// Whether the winner's square, or the loser's where the square fought over is on the map,
/// is ocean.
fn is_fought_at_sea(game: &Game, fight: &Fight) -> bool {
    let winner = unit_record(game, fight.winner);
    let (winner_x, winner_y) = (i16::from(winner.x()), i16::from(winner.y()));
    let mut is_at_sea = false;
    if on_map(game.map_size, winner_x, winner_y) {
        is_at_sea |= terrain_is_ocean(game, winner_x, winner_y);
    }
    if on_map(game.map_size, fight.x, fight.y) {
        let loser = unit_record(game, fight.loser);
        is_at_sea |= terrain_is_ocean(game, i16::from(loser.x()), i16::from(loser.y()));
    }
    is_at_sea
}

/// A beaten brave of a tribe leaves its muskets and horses to its tribe, always when it has
/// won at a colony and otherwise on an even roll.
fn take_arms_from_a_brave(game: &mut Game, fight: &Fight) {
    if fight.loser_nation < i16::from(EUROPEAN_NATION_COUNT) {
        return;
    }
    let has_won_at_a_colony =
        unit_record(game, fight.loser).condition_flags() & WON_AT_A_COLONY_FLAG != 0;
    if !has_won_at_a_colony && rand_range(&mut game.random, 0, 1) == 0 {
        return;
    }
    let kind = loser_kind(game, fight);
    let tribe_index = (fight.loser_nation - i16::from(EUROPEAN_NATION_COUNT)) as usize;
    let tribe = game
        .tribes
        .get_mut(tribe_index)
        .unwrap_or_else(|| panic!("{ROUTINE} reads tribe {tribe_index}, past the tribes' table"));
    if kind == UnitKind::ARMED_BRAVES || kind == UnitKind::MOUNTED_WARRIORS {
        tribe.set_muskets(tribe.muskets().wrapping_add(1));
    }
    if kind == UnitKind::MOUNTED_BRAVES || kind == UnitKind::MOUNTED_WARRIORS {
        tribe.set_horses(tribe.horses().wrapping_add(HORSES_A_MOUNTED_BRAVE_LEAVES));
    }
}

/// A treasure train, colonists or a wagon train beaten on land by a European unit that can
/// attack changes hands.
fn is_captured(game: &Game, fight: &Fight, is_at_sea: bool) -> bool {
    let kind = loser_kind(game, fight);
    let is_capturable = kind == UnitKind::TREASURE_TRAIN
        || kind == UnitKind::COLONISTS
        || kind == UnitKind::WAGON_TRAIN;
    is_capturable
        && kind_byte(game, fight.attacker_kind, ATTACK_OFFSET) != 0
        && !is_ship(unit_record(game, fight.winner).kind())
        && !is_at_sea
        && fight.winner_nation < i16::from(EUROPEAN_NATION_COUNT)
}

fn capture(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fight: &Fight,
    fonts: PopupFonts,
) {
    let winner = unit_record(game, fight.winner);
    let square = Square {
        x: i16::from(winner.x()),
        y: i16::from(winner.y()),
    };
    pick_up_unit(game, fight.loser);
    set_owner(&mut game.units, fight.loser as usize, fight.winner_nation);
    put_down_unit(game, host, controls, report, fight.loser, square, fonts);
    unit_record_mut(game, fight.loser).set_orders(Orders::NONE);
    if !fight.show {
        return;
    }
    let loser_adjective = get_adjective(game, fight.loser_nation);
    popup_say(game, 0, loser_adjective);
    let winner_adjective = get_adjective(game, fight.winner_nation);
    popup_say(game, 1, winner_adjective);
    let specialty = unit_record(game, fight.loser).specialty();
    let value = i16::from(specialty.0 as u8).wrapping_mul(CAPTURED_VALUE_SCALE);
    set_text_arg_i_1020_a926(&mut game.message_arguments, 0, value);
    let message: &[u8] = match loser_kind(game, fight) {
        UnitKind::TREASURE_TRAIN => b"LOOTCAPTURE",
        UnitKind::WAGON_TRAIN => b"WAGONCAPTURE",
        _ if specialty == SOLDIER_SPECIALTY => {
            unit_record_mut(game, fight.loser).set_specialty(FREED_COLONIST_SPECIALTY);
            b"COLONISTCAPTURE2"
        }
        _ => b"COLONISTCAPTURE",
    };
    popm(game, host, controls, report, message, CAPTURE_FIGURE, fonts);
}

/// The kind a beaten soldier becomes, if it is on the ladder.
fn demoted_kind(kind: UnitKind) -> Option<UnitKind> {
    match kind {
        UnitKind::DRAGOONS => Some(UnitKind::SOLDIERS),
        UnitKind::SOLDIERS | UnitKind::CONTINENTAL_ARMY => Some(UnitKind::COLONISTS),
        UnitKind::CONTINENTAL_CAVALRY => Some(UnitKind::CONTINENTAL_ARMY),
        UnitKind::CAVALRY => Some(UnitKind::REGULARS),
        _ => None,
    }
}

/// On land, a soldier is demoted and artillery not yet damaged is damaged; whether either
/// happened. Artillery already damaged is told of here and lost afterwards.
fn is_demoted_or_damaged(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fight: &Fight,
    fonts: PopupFonts,
) -> bool {
    let kind = loser_kind(game, fight);
    if let Some(demoted) = demoted_kind(kind) {
        let is_a_missionary = unit_record(game, fight.loser).specialty() == MISSIONARY_SPECIALTY;
        let demoted = if demoted == UnitKind::COLONISTS && is_a_missionary {
            UnitKind::MISSIONARIES
        } else {
            demoted
        };
        if fight.show {
            say_the_loser(game, fight);
            let demoted_name = kind_name(game, demoted);
            popup_say(game, 2, demoted_name);
            popm(
                game,
                host,
                controls,
                report,
                b"DEMOTE",
                DEMOTION_FIGURE,
                fonts,
            );
        }
        unit_record_mut(game, fight.loser).set_kind(demoted);
        return true;
    }
    if kind != UnitKind::ARTILLERY {
        return false;
    }
    let is_damaged = unit_record(game, fight.loser).condition_flags() & DAMAGED_FLAG != 0;
    if fight.show {
        say_the_loser(game, fight);
        let message: &[u8] = if is_damaged {
            b"ARTILLERY2"
        } else {
            b"ARTILLERY"
        };
        popm(
            game,
            host,
            controls,
            report,
            message,
            DEMOTION_FIGURE,
            fonts,
        );
    }
    if is_damaged {
        return false;
    }
    unit_record_mut(game, fight.loser).0[CONDITION_FLAGS_OFFSET] |= DAMAGED_FLAG;
    true
}

/// Names the loser's nation and kind in the first two text slots.
fn say_the_loser(game: &mut Game, fight: &Fight) {
    let adjective = get_adjective(game, fight.loser_nation);
    popup_say(game, 0, adjective);
    let name = kind_name(game, loser_kind(game, fight));
    popup_say(game, 1, name);
}

/// The winning ship takes the beaten ship's cargo while it has room, each load told of
/// where it is to be announced; the beaten ship is left with none.
fn board(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fight: &Fight,
    fonts: PopupFonts,
) {
    if fight.show {
        sound_play(game, host, SOUND_OF_BOARDING);
    }
    while cargo_check(game, fight.winner, 1, true) != 0 {
        let slot = capture_cargo(
            game,
            host,
            controls,
            report,
            fight.loser,
            fight.winner,
            fonts,
        );
        if slot < 0 {
            break;
        }
        let goods = unload_cargo(game, fight.loser, slot);
        let amount = game.found_cargo_amount;
        stow_cargo(game, fight.winner, goods, amount);
        if fight.show && game.cargo_captured != 0 {
            announce_the_capture(game, host, controls, report, fight, goods, fonts);
        }
    }
    unit_record_mut(game, fight.loser).set_cargo_count(0);
}

fn announce_the_capture(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fight: &Fight,
    goods: i16,
    fonts: PopupFonts,
) {
    let amount = game.found_cargo_amount;
    set_text_arg_i_1020_a926(&mut game.message_arguments, 0, amount);
    let loser_adjective = get_adjective(game, fight.loser_nation);
    popup_say(game, 0, loser_adjective);
    let goods_name = usize::try_from(goods)
        .ok()
        .and_then(|goods| game.goods_name_words.get(goods))
        .copied()
        .unwrap_or_else(|| panic!("{ROUTINE} names goods {goods}, outside the goods' names"));
    popup_say(game, 1, goods_name);
    let winner_adjective = get_adjective(game, fight.winner_nation);
    popup_say(game, 2, winner_adjective);
    let attacker_name = kind_name(game, fight.attacker_kind);
    popup_say(game, 3, attacker_name);
    popm(
        game,
        host,
        controls,
        report,
        b"CARGOCAPTURE",
        SHIP_FIGURE,
        fonts,
    );
}

fn power_index(nation: i16) -> usize {
    usize::try_from(nation)
        .ok()
        .filter(|power| *power < usize::from(EUROPEAN_NATION_COUNT))
        .unwrap_or_else(|| panic!("{ROUTINE} counts the ships of nation {nation}, not a power"))
}

/// Whether a beaten ship is damaged rather than sunk. An attacker with guns rolls against
/// the ship's hull, and the verdict is then turned by how many ships its power can spare;
/// a ship sunk is taken off its power's standings.
fn is_ship_damaged(game: &mut Game, fight: &Fight) -> bool {
    let guns = kind_byte(game, fight.attacker_kind, GUNS_OFFSET);
    if guns == 0 {
        return true;
    }
    let kind = loser_kind(game, fight);
    let hull = i16::from(kind_byte(game, kind, HULL_OFFSET));
    let roll = rand_range(&mut game.random, 1, i16::from(guns).wrapping_add(hull));
    let mut is_damaged = roll <= hull;
    let is_armed = kind_byte(game, kind, ATTACK_OFFSET) != 0;
    if is_armed {
        if !game.header.is_independence_declared() {
            is_damaged = is_armed_ship_spared(game, fight, kind, is_damaged);
        }
    } else {
        is_damaged = is_unarmed_ship_spared(game, fight, kind, is_damaged);
    }
    if is_the_crowns_last_man_o_war(game, fight, kind) || fight.winner < 0 {
        is_damaged = true;
    }
    if !is_damaged {
        take_the_ship_off_the_tallies(game, fight, kind, is_armed);
    }
    is_damaged
}

/// Before independence, an armed ship of a power with more of its kind than colonies, or
/// with many armed ships, is sunk, as is a frigate beaten by a frigate of a power with fewer
/// frigates; a power's last of a kind is kept while it has colonies.
fn is_armed_ship_spared(game: &Game, fight: &Fight, kind: UnitKind, is_damaged: bool) -> bool {
    let power = power_index(fight.loser_nation);
    let standings = &game.standings;
    let of_its_kind = standings.unit_tallies[power][usize::from(kind.0)];
    let colonies = standings.colony_counts[power];
    let mut is_damaged = is_damaged;
    if colonies < of_its_kind
        || i16::from(standings.armed_ship_counts[power]) > SHIPS_KEPT_FROM_DAMAGE
    {
        is_damaged = false;
    }
    if kind == UnitKind::FRIGATE && fight.attacker_kind == UnitKind::FRIGATE {
        let winners_frigates = standings.unit_tallies[power_index(fight.winner_nation)]
            [usize::from(UnitKind::FRIGATE.0)];
        if winners_frigates < of_its_kind {
            is_damaged = false;
        }
    }
    if i16::from(of_its_kind) < FEWEST_SHIPS_KEPT && colonies != 0 {
        is_damaged = true;
    }
    is_damaged
}

/// An unarmed ship of a power with many unarmed ships, or a caravel late in the game, is
/// sunk, unless the room the power's other merchant ships have falls short of what its
/// people need.
fn is_unarmed_ship_spared(game: &Game, fight: &Fight, kind: UnitKind, is_damaged: bool) -> bool {
    let power = power_index(fight.loser_nation);
    let standings = &game.standings;
    let frigates = i16::from(standings.unit_tallies[power][usize::from(UnitKind::FRIGATE.0)]);
    let privateers = i16::from(standings.unit_tallies[power][usize::from(UnitKind::PRIVATEER.0)]);
    let frigate_holds = i16::from(kind_byte(game, UnitKind::FRIGATE, HOLDS_OFFSET));
    let merchant_room = i16::from(standings.cargo_capacities[power])
        .wrapping_sub(frigates.wrapping_mul(frigate_holds))
        .wrapping_sub(privateers)
        .wrapping_sub(i16::from(kind_byte(game, kind, HOLDS_OFFSET)));
    let mut is_damaged = is_damaged;
    let unarmed_ships =
        i16::from(standings.ship_counts[power]) - i16::from(standings.armed_ship_counts[power]);
    if unarmed_ships > SHIPS_KEPT_FROM_DAMAGE {
        is_damaged = false;
    }
    if kind == UnitKind::CARAVEL && game.header.turn_counter() >= TURN_CARAVELS_ARE_LOST {
        is_damaged = false;
    }
    let room_needed = minimax(
        i16::from(game.standings.populations[power] >> POPULATION_SHIFT),
        LEAST_ROOM_KEPT,
        MOST_ROOM_KEPT,
    );
    if merchant_room < room_needed {
        is_damaged = true;
    }
    is_damaged
}

/// After independence the crown's men-o'-war are damaged, not sunk, while it has fewer
/// than two.
fn is_the_crowns_last_man_o_war(game: &Game, fight: &Fight, kind: UnitKind) -> bool {
    game.header.is_independence_declared()
        && game.header.mother_country() == fight.loser_nation
        && kind == UnitKind::MAN_O_WAR
        && game.standings.unit_tallies[power_index(fight.loser_nation)]
            [usize::from(UnitKind::MAN_O_WAR.0)]
            < MEN_O_WAR_KEPT
}

fn take_the_ship_off_the_tallies(game: &mut Game, fight: &Fight, kind: UnitKind, is_armed: bool) {
    let power = power_index(fight.loser_nation);
    let holds = kind_byte(game, kind, HOLDS_OFFSET);
    let standings = &mut game.standings;
    standings.cargo_capacities[power] = standings.cargo_capacities[power].wrapping_sub(holds);
    let of_its_kind = &mut standings.unit_tallies[power][usize::from(kind.0)];
    *of_its_kind = of_its_kind.wrapping_sub(1);
    if is_armed {
        standings.armed_ship_counts[power] = standings.armed_ship_counts[power].wrapping_sub(1);
    }
}

/// Where a damaged ship is repaired: the nearest other colony of its power with docks.
fn nearest_colony_with_docks(game: &Game, fight: &Fight) -> Option<i16> {
    let mut nearest = NO_COLONY_FOUND;
    let mut nearest_distance = FARTHEST_DISTANCE;
    for colony in 0..game.header.colony_count() {
        let record = game
            .colonies
            .get(colony as usize)
            .unwrap_or_else(|| panic!("{ROUTINE} reads colony {colony}, past the colonies' table"));
        if record.nation() != fight.loser_nation as u8 {
            continue;
        }
        if colony_has_building(game, colony, DOCKS) == 0 {
            continue;
        }
        let distance = map_dist(
            fight.x,
            fight.y,
            i16::from(record.x()),
            i16::from(record.y()),
        );
        if distance <= nearest_distance && distance != 0 {
            nearest_distance = distance;
            nearest = colony;
        }
    }
    (nearest != NO_COLONY_FOUND).then_some(nearest)
}

/// Sends a damaged ship to be repaired, at a colony with docks or in Europe; whether it was
/// sent. A person's ship after independence has no Europe to go to.
fn send_for_repair(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fight: &Fight,
    fonts: PopupFonts,
) -> bool {
    let repair_square = match nearest_colony_with_docks(game, fight) {
        Some(colony) => {
            let record = game.colonies[colony as usize];
            let name = terminated_text(&record.0, colony::NAME_OFFSET, ROUTINE).to_vec();
            set_name_slot_1020_a94a(&mut game.message_arguments, 2, &name);
            Square {
                x: i16::from(record.x()),
                y: i16::from(record.y()),
            }
        }
        None => {
            if game.header.is_independence_declared()
                && game.header.player_nation() == fight.loser_nation
            {
                return false;
            }
            let country = if game.header.mother_country() == fight.loser_nation {
                game.header.player_nation()
            } else {
                fight.loser_nation
            };
            let country_name = game.nation_names[power_index(country)];
            popup_say(game, 2, country_name);
            let europe = fight.loser_nation - EUROPE_SQUARE_BELOW_NATION;
            Square {
                x: europe,
                y: europe,
            }
        }
    };
    damage_the_ship(game, fight);
    pick_up_unit(game, fight.loser);
    put_down_unit(
        game,
        host,
        controls,
        report,
        fight.loser,
        repair_square,
        fonts,
    );
    if fight.show {
        popm(
            game,
            host,
            controls,
            report,
            b"SHIPDAMAGE",
            SHIP_FIGURE,
            fonts,
        );
    }
    true
}

/// Marks the ship damaged, empties it, heads it for its power's start and sets how many
/// turns its repair takes: its defence less the attacker's, the attacker's doubled for a
/// unit on land, with a least for a frigate and a man-o'-war.
fn damage_the_ship(game: &mut Game, fight: &Fight) {
    let power = power_index(fight.loser_nation);
    let start_x = game.nations[power].0[START_COLUMN_OFFSET];
    let start_y = game.nations[power].0[START_ROW_OFFSET];
    let mut damage = i16::from(kind_byte(game, fight.attacker_kind, DEFENCE_OFFSET));
    if !is_ship(winner_kind(game, fight)) {
        damage *= DAMAGE_BY_LAND_SCALE;
    }
    let kind = loser_kind(game, fight);
    let defence = i16::from(kind_byte(game, kind, DEFENCE_OFFSET));
    let ship = unit_record_mut(game, fight.loser);
    ship.0[CONDITION_FLAGS_OFFSET] |= DAMAGED_FLAG;
    ship.set_counter(0);
    ship.set_cargo_count(0);
    ship.set_orders(Orders::NONE);
    ship.set_destination(start_x, start_y);
    if defence > damage {
        ship.set_counter((defence - damage) as u8);
    }
    let least_turns = match kind {
        UnitKind::FRIGATE => Some(FRIGATE_REPAIR_TURNS),
        UnitKind::MAN_O_WAR => Some(MAN_O_WAR_REPAIR_TURNS),
        _ => None,
    };
    if let Some(least_turns) = least_turns {
        let turns = max_int_1020_a887(least_turns, i16::from(ship.counter()));
        ship.set_counter(turns as u8);
    }
}

/// The winner's kind, read as the original reads it.
fn winner_kind(game: &Game, fight: &Fight) -> UnitKind {
    const KIND_OFFSET: usize = 2;
    const COLONY_TABLE_BYTES: i32 = (COLONY_RECORD_BYTES * COLONY_TABLE_CAPACITY) as i32;

    if fight.winner >= 0 {
        return unit_record(game, fight.winner).kind();
    }
    // BUG(1995) B111: with no winner the record before the unit table is read, and the
    // colonies' table ends where the units' begins.
    let position = field_position::<Unit>(fight.winner, KIND_OFFSET);
    UnitKind(table_byte(
        &game.colonies,
        COLONY_TABLE_BYTES + position,
        ROUTINE,
    ))
}

/// The loser is lost: a ship's sinking is told of, a ship the crown lent gives its power a
/// cut in taxes, and the unit's record is freed.
fn lose(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fight: &Fight,
    is_naval: bool,
    fonts: PopupFonts,
) {
    if is_naval {
        // BUG(1995) B111: with no winner, its nation is never set.
        let winner_adjective = get_adjective(game, fight.winner_nation);
        popup_say(game, 2, winner_adjective);
        let attacker_name = kind_name(game, fight.attacker_kind);
        popup_say(game, 3, attacker_name);
        if fight.show {
            tell_of_the_sinking(game, host, controls, report, fight, fonts);
        }
    }
    if unit_record(game, fight.loser).condition_flags() & LENT_BY_THE_CROWN_FLAG != 0 {
        cut_taxes_for_a_lent_ship(game, fight);
    }
    delete_unit(game, fight.loser);
}

fn tell_of_the_sinking(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fight: &Fight,
    fonts: PopupFonts,
) {
    sound_play(game, host, SOUND_OF_SINKING);
    if is_played_by_a_person(&game.nation_texts, fight.loser_nation, ROUTINE) {
        play_mood(game, host, MOOD_OF_A_LOSS);
    }
    if is_played_by_a_person(&game.nation_texts, fight.winner_nation, ROUTINE) {
        play_mood(game, host, MOOD_OF_A_VICTORY);
    }
    popm(
        game,
        host,
        controls,
        report,
        b"SHIPSUNK",
        SHIP_FIGURE,
        fonts,
    );
}

fn play_mood(game: &mut Game, host: &mut (impl CdPlayer + SoundPlayer + TickClock), mood: i16) {
    let shared = RefCell::new(host);
    new_mood(
        game,
        &mut SharedHost(&shared),
        &mut SharedHost(&shared),
        mood,
    );
}

/// The tax cut a purchase table entry gives, read as the original reads it.
fn tax_cut_of_purchase(game: &Game, entry: usize) -> i8 {
    const TAX_CUT_OFFSET: usize = 2;
    const RESOURCES_AFTER_PURCHASES: usize = PURCHASE_COUNT * PURCHASE_RECORD_BYTES;

    let position = field_position::<Purchase>(entry as i16, TAX_CUT_OFFSET) as usize;
    if position < RESOURCES_AFTER_PURCHASES {
        return table_byte(&game.purchases, position as i32, ROUTINE) as i8;
    }
    // BUG(1995) B6: past the last entry the bonus resources' values are read.
    let resource = position - RESOURCES_AFTER_PURCHASES;
    let value = game
        .data_tables
        .resource_values
        .get(resource)
        .unwrap_or_else(|| panic!("{ROUTINE} reads resource value {resource}, past the table"));
    *value as i8
}

/// A lost ship the crown lent cuts its power's taxes by the purchase table's cut for its
/// kind, at most the whole rate. The words of a message are set for a person's power, and
/// the message is never shown.
fn cut_taxes_for_a_lent_ship(game: &mut Game, fight: &Fight) {
    const KIND_OFFSET: usize = 1;

    let kind = loser_kind(game, fight);
    let entry = (0..PURCHASE_COUNT).find(|entry| {
        let position = field_position::<Purchase>(*entry as i16, KIND_OFFSET);
        table_byte(&game.purchases, position, ROUTINE) == kind.0
    });
    // BUG(1995) B6: the first entry is skipped, and the cut is read from the entry after.
    let Some(entry) = entry.filter(|entry| *entry > 0) else {
        return;
    };
    let power = power_index(fight.loser_nation);
    let tax = game.nations[power].0[TAX_OFFSET] as i8;
    let cut = *min_char_ptr_1020_b2f3(&tax, &tax_cut_of_purchase(game, entry + 1));
    if cut <= 0 {
        return;
    }
    let new_tax = tax.wrapping_sub(cut);
    game.nations[power].0[TAX_OFFSET] = new_tax as u8;
    if !is_played_by_a_person(&game.nation_texts, fight.loser_nation, ROUTINE) {
        return;
    }
    let difficulty_word = game.difficulty_words[usize::from(game.header.difficulty())];
    popup_say(game, 0, difficulty_word);
    let leader = terminated_text(&game.nation_texts[power].0, LEADER_NAME_OFFSET, ROUTINE).to_vec();
    set_name_slot_1020_a94a(&mut game.message_arguments, 1, &leader);
    let kind_name = kind_name(game, kind);
    popup_say(game, 2, kind_name);
    set_text_arg_i_1020_a926(&mut game.message_arguments, 0, i16::from(cut));
    set_text_arg_char_1020_a973(&mut game.message_arguments, 1, new_tax);
}

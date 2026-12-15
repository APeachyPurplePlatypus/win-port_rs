//! Taking a native settlement off the map and out of the game's records.

use crate::control_chain::Controls;
use crate::current::set_village;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_planes::feature_set;
use crate::message_arguments::popup_say;
use crate::nation_words::get_adjective;
use crate::popup_text::PopupFonts;
use crate::settlement::Settlement;
use crate::text_dialogs::popm;
use crate::unit_removal::delete_unit;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "delete_village";
const SETTLEMENT_FEATURE: i16 = 0x02;
const FIRST_TRIBE_NATION: u8 = 4;
const EXTINCT_TEXT: &[u8] = b"EXTINCT";
const EXTINCT_FIGURE: i16 = 3;
const TRIBE_SLOT: i16 = 0;

/// The original's `delete_village`: removes a settlement from the map and the records,
/// with the natives who call it home; the others of the tribe are renumbered to match. A
/// tribe left with settlements loses a share of its horses; one left with none is marked
/// destroyed and its end is announced.
pub fn delete_village(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    settlement: i16,
    fonts: PopupFonts,
) {
    set_village(game, settlement);
    let removed = settlement_record(game, settlement);
    let (x, y) = (i16::from(removed.x()), i16::from(removed.y()));
    feature_set(game, x, y, SETTLEMENT_FEATURE, false);
    remove_the_natives_of(game, settlement as i8);
    close_gap_in_settlements(game, settlement);
    let settlement_count = game.header.settlement_count();
    game.header
        .set_settlement_count(settlement_count.wrapping_sub(1));
    let settlements_left = count_one_settlement_fewer(game);
    if settlements_left > 0 {
        share_out_horses(game, settlements_left);
    } else {
        announce_extinction(game, host, controls, report, fonts);
    }
}

/// Panics for a settlement outside the table: the original would read beyond it.
fn settlement_record(game: &Game, settlement: i16) -> Settlement {
    match usize::try_from(settlement)
        .ok()
        .and_then(|index| game.settlements.get(index))
    {
        Some(&record) => record,
        None => panic!("{ROUTINE} reads settlement {settlement}"),
    }
}

/// Deletes each native whose home is the settlement and moves the homes numbered above it
/// down by one, from the last unit to the first.
fn remove_the_natives_of(game: &mut Game, settlement: i8) {
    for unit_index in (0..game.header.unit_count()).rev() {
        let unit = game.units.records[unit_index as usize];
        if unit.owner_nation() < FIRST_TRIBE_NATION {
            continue;
        }
        let home = unit.home();
        if home == settlement {
            delete_unit(game, unit_index);
        } else if home > settlement {
            game.units.records[unit_index as usize].set_home(home - 1);
        }
    }
}

/// Moves each settlement after the one removed down by one record. The last record is
/// left as it was.
fn close_gap_in_settlements(game: &mut Game, settlement: i16) {
    let last = game.header.settlement_count().wrapping_sub(1);
    let mut index = settlement;
    while last > index {
        let next = settlement_record(game, index + 1);
        game.settlements[index as usize] = next;
        index += 1;
    }
}

/// Counts one settlement fewer for the current tribe and gives how many it has left.
fn count_one_settlement_fewer(game: &mut Game) -> u8 {
    let tribe = game.current.tribe_requested;
    let count = match usize::try_from(tribe)
        .ok()
        .and_then(|index| game.tribe_settlement_counts.get_mut(index))
    {
        Some(count) => count,
        None => panic!("{ROUTINE} counts the settlements of tribe {tribe}"),
    };
    *count = count.wrapping_sub(1);
    *count
}

/// The herds and horses lost with the settlement: its share of what the tribe had.
fn share_out_horses(game: &mut Game, settlements_left: u8) {
    let settlements_before = i16::from(settlements_left) + 1;
    let tribe = &mut game.tribes[game.current.tribe_record];
    let herds = i16::from(tribe.horse_herds());
    tribe.set_horse_herds((herds - herds / settlements_before) as i8);
    let horses = tribe.horses();
    tribe.set_horses(horses - horses / settlements_before);
}

fn announce_extinction(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    game.tribes[game.current.tribe_record].mark_destroyed();
    let adjective = get_adjective(game, game.current.tribe_nation);
    popup_say(game, TRIBE_SLOT, adjective);
    popm(
        game,
        host,
        controls,
        report,
        EXTINCT_TEXT,
        EXTINCT_FIGURE,
        fonts,
    );
}

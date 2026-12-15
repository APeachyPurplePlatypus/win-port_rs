//! A colony finishing what it was building.

use crate::building_sites::make_building_table;
use crate::colony_announcement::possible_popup;
use crate::colony_facts::{
    get_production_class, get_production_name, has_building, set_building, ProductionClass,
};
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Handlers, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::message_arguments::set_name_slot_1018_b3f6;
use crate::music::new_mood;
use crate::nation::{is_played_by_a_person, Nation, ARTILLERY_CREDIT_OFFSET};
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_byte_mut};
use crate::unit_creation::create_unit;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "produce_something";

const WAREHOUSE: i16 = 0x0f;
const WAREHOUSE_EXPANSION: i16 = 0x10;
const CAPITOL: i16 = 0x1e;
const CAPITOL_EXPANSION: i16 = 0x1f;
const MOST_WAREHOUSE_LEVELS: u8 = 2;
const ARTILLERY: i16 = 0x0b;
/// The printing press, the newspaper, the armory and the magazine.
const STIRRING_BUILDINGS: [i16; 4] = [0x13, 0x14, 3, 4];
const STIRRING_MOOD: i16 = 3;
const BUILDING_MOOD: i16 = 2;

const ITEM_SLOT: i16 = 1;
const BUILT_TEXT: &[u8] = b"BUILT";
const NO_MORE_WAREHOUSE_TEXT: &[u8] = b"NOMOREWAREHOUSE";
const COLONY_MODE_AFTER_ZOOMING: i16 = 2;
const AT_THE_COLONY: (i16, i16) = (0, 0);
const CONSTRUCTION_FIGURE: i16 = 5;
const NO_SOUND: i16 = 0;
const BUILT_SOUND: i16 = 0x54;

/// What became of a construction item the colony finished.
enum Outcome {
    /// Nothing was made and nothing is said.
    Dropped,
    /// The building or unit stands, and is announced.
    Finished,
}

/// The original's `produce_something`: the current colony finishes its construction item.
/// A building it has already is dropped, a third warehouse level is refused, a level of the
/// warehouse or the capitol is counted, and anything else is built or made; the colony's
/// hammers are then spent, the item announced and the colony's buildings laid out again. A
/// computer power that makes artillery earns one towards artillery in Europe.
pub fn produce_something(
    game: &mut Game,
    host: &mut (impl Drawing
              + Handlers
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let item = current_construction_item(game);
    let production = get_production_class(item);
    let outcome = match production.class {
        ProductionClass::Nothing => Outcome::Dropped,
        ProductionClass::Building => {
            put_up_building(game, host, controls, report, production.index, fonts)
        }
        ProductionClass::Unit => {
            make_unit(game, host, clock, controls, report, production.index, fonts);
            Outcome::Finished
        }
    };
    if let Outcome::Finished = outcome {
        announce_construction(game, host, clock, controls, report, item, fonts);
    }
}

fn current_construction_item(game: &Game) -> i16 {
    i16::from(game.colonies[game.current.colony_record].construction_item() as i8)
}

fn put_up_building(
    game: &mut Game,
    host: &mut (impl Drawing
              + Handlers
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    building: i16,
    fonts: PopupFonts,
) -> Outcome {
    if has_building(game, building) != 0 {
        return Outcome::Dropped;
    }
    let colony = &mut game.colonies[game.current.colony_record];
    if building == WAREHOUSE_EXPANSION && colony.warehouse_level() >= MOST_WAREHOUSE_LEVELS {
        tell_of_construction(
            game,
            host,
            controls,
            report,
            NO_MORE_WAREHOUSE_TEXT,
            NO_SOUND,
            fonts,
        );
        game.colonies[game.current.colony_record].mark_construction_done();
        return Outcome::Dropped;
    }
    match building {
        WAREHOUSE | WAREHOUSE_EXPANSION => {
            colony.set_warehouse_level(colony.warehouse_level().wrapping_add(1));
            if building == WAREHOUSE_EXPANSION {
                colony.mark_construction_done();
                return Outcome::Finished;
            }
        }
        CAPITOL | CAPITOL_EXPANSION => {
            colony.set_capitol_level(colony.capitol_level().wrapping_add(1));
            if building == CAPITOL_EXPANSION {
                return Outcome::Finished;
            }
        }
        _ => {}
    }
    set_building(game, building, true);
    game.colonies[game.current.colony_record].mark_construction_done();
    Outcome::Finished
}

fn make_unit(
    game: &mut Game,
    host: &mut (impl Drawing
              + Handlers
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    kind: i16,
    fonts: PopupFonts,
) {
    let colony = &game.colonies[game.current.colony_record];
    let nation = i16::from(colony.nation());
    let (x, y) = (i16::from(colony.x()), i16::from(colony.y()));
    create_unit(
        game, host, clock, controls, report, kind, nation, x, y, fonts,
    );
    if kind == ARTILLERY && !is_played_by_a_person(&game.nation_texts, nation, ROUTINE) {
        credit_artillery(game, nation);
    }
}

fn credit_artillery(game: &mut Game, nation: i16) {
    let position = field_position::<Nation>(nation, ARTILLERY_CREDIT_OFFSET);
    let credit = table_byte_mut(&mut game.nations, position, ROUTINE);
    *credit = credit.wrapping_add(1);
}

fn announce_construction(
    game: &mut Game,
    host: &mut (impl Drawing
              + Handlers
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    item: i16,
    fonts: PopupFonts,
) {
    game.colonies[game.current.colony_record].set_hammers(0);
    let name = get_production_name(game, item).to_vec();
    set_name_slot_1018_b3f6(&mut game.message_arguments, ITEM_SLOT, &name);
    let production = get_production_class(item);
    let building = (production.class == ProductionClass::Building).then_some(production.index);
    if game.current.is_colony_of_viewing_player {
        new_mood(game, host, clock, mood_of_construction(building));
    }
    tell_of_construction(game, host, controls, report, BUILT_TEXT, BUILT_SOUND, fonts);
    if let Some(building) = building.filter(|&building| building != CAPITOL_EXPANSION) {
        game.new_building = building;
    }
    make_building_table(game, clock);
}

fn mood_of_construction(building: Option<i16>) -> i16 {
    match building {
        Some(building) if STIRRING_BUILDINGS.contains(&building) => STIRRING_MOOD,
        _ => BUILDING_MOOD,
    }
}

fn tell_of_construction(
    game: &mut Game,
    host: &mut (impl Drawing
              + Handlers
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    message: &[u8],
    sound: i16,
    fonts: PopupFonts,
) {
    let may_zoom = i16::from(!game.has_zoomed_to_the_colony);
    let has_zoomed = possible_popup(
        game,
        host,
        controls,
        report,
        message,
        may_zoom,
        COLONY_MODE_AFTER_ZOOMING,
        AT_THE_COLONY,
        CONSTRUCTION_FIGURE,
        sound,
        fonts,
    );
    game.has_zoomed_to_the_colony |= has_zoomed;
}

//! Units made on the current power's docks in Europe, each trained for a calling.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::nation::is_played_by_a_person;
use crate::numbered_units::europe_square;
use crate::popup_text::PopupFonts;
use crate::random::rand_range;
use crate::unit::{Orders, Specialty, UnitKind};
use crate::unit_creation::create_unit;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "unit_from_docks";
const PIONEERS_TOOLS: u8 = 100;
/// A soldier recruited is a dragoon one time in this many, and the difficulty more for a
/// person's power.
const DRAGOON_CHANCES_ABOVE_THE_DIFFICULTY: i16 = 4;
const COMPUTERS_DIFFICULTY: i16 = 1;

/// The original's `unit_from_docks`: makes a unit for the current power on its docks in
/// Europe, of the kind that follows the calling it is trained for, on sentry. Gives the
/// unit, or -1 where none can be made.
#[allow(clippy::too_many_arguments)]
pub fn unit_from_docks(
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
    report: &ReportWindowParts,
    calling: i16,
    fonts: PopupFonts,
) -> i16 {
    let kind = kind_for_calling(game, calling);
    let nation = game.current.nation;
    let (x, y) = europe_square(game);
    let unit = create_unit(
        game,
        host,
        clock,
        controls,
        report,
        i16::from(kind.0),
        nation,
        x,
        y,
        fonts,
    );
    let Ok(record) = usize::try_from(unit) else {
        return unit;
    };
    let record = &mut game.units.records[record];
    record.set_orders(Orders::SENTRY);
    record.set_specialty(Specialty(calling as i8));
    if kind == UnitKind::PIONEERS {
        record.set_tools(PIONEERS_TOOLS);
    }
    unit
}

const PIONEER: i16 = Specialty::PIONEER.0 as i16;
const MISSIONARY: i16 = Specialty::MISSIONARY.0 as i16;
const SCOUT: i16 = Specialty::SCOUT.0 as i16;
const SOLDIER: i16 = Specialty::SOLDIER.0 as i16;

fn kind_for_calling(game: &mut Game, calling: i16) -> UnitKind {
    match calling {
        PIONEER => UnitKind::PIONEERS,
        MISSIONARY => UnitKind::MISSIONARIES,
        SCOUT => UnitKind::SCOUTS,
        SOLDIER => soldiers_or_dragoons(game),
        _ => UnitKind::COLONISTS,
    }
}

fn soldiers_or_dragoons(game: &mut Game) -> UnitKind {
    let nation = game.current.nation;
    let difficulty = if is_played_by_a_person(&game.nation_texts, nation, ROUTINE) {
        i16::from(game.header.difficulty())
    } else {
        COMPUTERS_DIFFICULTY
    };
    let roll = rand_range(
        &mut game.random,
        0,
        difficulty.wrapping_add(DRAGOON_CHANCES_ABOVE_THE_DIFFICULTY),
    );
    if roll == 0 {
        UnitKind::DRAGOONS
    } else {
        UnitKind::SOLDIERS
    }
}

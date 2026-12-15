//! Moves a whole stack of units onto another square, and reorders the stack a unit stands
//! in, each by putting its units on top one after another.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_searches::top_unit_in_square;
use crate::numbered_units::can_carry_cargo;
use crate::popup_text::PopupFonts;
use crate::stack_placing::{relocate_unit, Square};
use crate::unit::UnitKind;
use crate::unit_chain::{next_unit, top_unit};
use crate::unit_type::{unit_type_byte, SIZE_OFFSET};
use crate::window_classes::ReportWindowParts;

/// The square off the map that `sort_stack_by_class` stacks units on while it sorts them.
const SQUARE_SET_ASIDE: Square = Square { x: -3, y: -3 };
/// The sizes of unit `sort_stack_by_class` orders by.
const SMALLEST_UNIT_SIZE: u8 = 1;
const LARGEST_UNIT_SIZE: u8 = 6;

/// The original's `relocate_stacked_units`: moves the whole stack a unit stands in, from its
/// top down, onto the top of the stack on another square.
pub fn relocate_stacked_units(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit_index: i16,
    square: Square,
    fonts: PopupFonts,
) {
    let mut moved_unit = top_unit(&game.units, unit_index);
    while moved_unit >= 0 {
        let next = next_unit(&game.units, moved_unit);
        relocate_unit(game, host, controls, report, moved_unit, square, fonts);
        moved_unit = next;
    }
}

/// The original's `move_to_top`: puts a unit on top of the stack it stands in.
pub fn move_to_top(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit_index: i16,
    fonts: PopupFonts,
) {
    let square = square_of(game, unit_index, "move_to_top");
    relocate_unit(game, host, controls, report, unit_index, square, fonts);
}

/// The original's `sort_stack_by_class`: orders the stack a unit stands in from the top:
/// units that carry cargo, then treasure trains, then the rest from the largest size down.
/// Each class is moved aside in turn, so the last moved ends on top, and the stack moved
/// aside is then moved back whole. Units of none of the sizes are left where they were.
pub fn sort_stack_by_class(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit_index: i16,
    fonts: PopupFonts,
) {
    if unit_index < 0 {
        return;
    }
    let square = square_of(game, unit_index, "sort_stack_by_class");
    let first_unit = top_unit(&game.units, unit_index);
    let mut last_set_aside = set_aside(
        game,
        host,
        controls,
        report,
        first_unit,
        can_carry_cargo,
        fonts,
    );
    let first_unit = top_unit_in_square(game, host, controls, report, square.x, square.y, fonts);
    let set_aside_now = set_aside(
        game,
        host,
        controls,
        report,
        first_unit,
        is_treasure_train,
        fonts,
    );
    last_set_aside = set_aside_now.or(last_set_aside);
    for size in (SMALLEST_UNIT_SIZE..=LARGEST_UNIT_SIZE).rev() {
        let first_unit =
            top_unit_in_square(game, host, controls, report, square.x, square.y, fonts);
        let is_of_size = |game: &Game, unit_index: i16| size_of_unit(game, unit_index) == size;
        let set_aside_now = set_aside(game, host, controls, report, first_unit, is_of_size, fonts);
        last_set_aside = set_aside_now.or(last_set_aside);
    }
    if let Some(unit_set_aside) = last_set_aside {
        relocate_stacked_units(game, host, controls, report, unit_set_aside, square, fonts);
    }
}

/// The original's `master_unit_in_stack`: orders the stack a unit stands in by class, as
/// [`sort_stack_by_class`] does, and gives the unit then on top of it.
pub fn master_unit_in_stack(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit_index: i16,
    fonts: PopupFonts,
) -> i16 {
    sort_stack_by_class(game, host, controls, report, unit_index, fonts);
    top_unit(&game.units, unit_index)
}

/// Moves each unit of the stack from `first_unit` down that is of the class asked for onto
/// the square units are set aside on, and gives the last of them.
fn set_aside(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    first_unit: i16,
    is_of_class: impl Fn(&Game, i16) -> bool,
    fonts: PopupFonts,
) -> Option<i16> {
    let mut last_set_aside = None;
    let mut unit_index = first_unit;
    while unit_index >= 0 {
        let next = next_unit(&game.units, unit_index);
        if is_of_class(game, unit_index) {
            last_set_aside = Some(unit_index);
            relocate_unit(
                game,
                host,
                controls,
                report,
                unit_index,
                SQUARE_SET_ASIDE,
                fonts,
            );
        }
        unit_index = next;
    }
    last_set_aside
}

fn is_treasure_train(game: &Game, unit_index: i16) -> bool {
    game.units.records[unit_index as usize].kind() == UnitKind::TREASURE_TRAIN
}

fn size_of_unit(game: &Game, unit_index: i16) -> u8 {
    let kind = game.units.records[unit_index as usize].kind();
    unit_type_byte(&game.unit_types, kind, SIZE_OFFSET, "sort_stack_by_class")
}

/// The square a unit stands on, its position read as bytes. Panics past the unit table,
/// naming `routine`.
fn square_of(game: &Game, unit_index: i16, routine: &str) -> Square {
    let capacity = game.units.records.len();
    let unit = usize::try_from(unit_index)
        .ok()
        .and_then(|record| game.units.records.get(record))
        .unwrap_or_else(|| {
            panic!("{routine} reads unit {unit_index}, past the {capacity} the table holds")
        });
    Square {
        x: i16::from(unit.x()),
        y: i16::from(unit.y()),
    }
}

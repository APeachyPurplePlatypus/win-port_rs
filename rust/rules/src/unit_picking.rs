//! Picking one of the player's units on a square to give orders to.

use crate::colonist::{self, Specialty, COLONIST_FROM_DOCKS};
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Handlers, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::icon::unit_icon;
use crate::map_redraw::draw_map_region;
use crate::map_searches::top_unit_in_square;
use crate::next_unit::{game_brains_end_unit_turn, TurnEndWindows};
use crate::popup::Popup;
use crate::popup_closing::popup_dtor;
use crate::popup_lists::popup_sprite;
use crate::popup_making::{popup_ctor, popup_setup_plain_1008_ce18};
use crate::popup_running::popup_run_thunk_1008_cd83;
use crate::popup_sizing::icon_sprite_pointer;
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_i16};
use crate::stack_order::sort_stack_by_class;
use crate::text::{append_text, say_string, space_string, terminated_text, TERMINATOR};
use crate::unit::{Orders, Unit};
use crate::unit_activation::unit_activate;
use crate::unit_chain::{next_unit, top_unit};
use crate::unit_facts::{job_of_unit, unit_is_active};
use crate::unit_type::{UnitType, NAME_OFFSET};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "orders_activate";
const STACK_POPUP_BYTES: u16 = 0x800;
/// The most units the list shows.
const MOST_UNITS_LISTED: i16 = 10;
const FIRST_LINE_ID: i16 = 1;
const LINE_BYTES: usize = 0x50;
const MISC_NONE: usize = 3;
const MISC_EXPERT: usize = 4;
const OPENING: &[u8] = b" (";
const CLOSING: &[u8] = b")";
const MOVE_ON_NOT_FORCED: bool = false;

/// The original's `orders_activate`: of the units on the square `x`, `y`, picks the one to
/// give orders to, when the top one is the moving power's. A unit alone is picked when it can
/// be moved or has orders, which are taken away; otherwise the player picks from a list of
/// up to ten. The unit picked is selected without orders, and the unit's turn moves on as at
/// its end. Gives whether a unit was picked.
#[allow(clippy::too_many_arguments)]
pub fn orders_activate(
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
    windows: &TurnEndWindows,
    x: i16,
    y: i16,
    fonts: PopupFonts,
) -> bool {
    let mut popup = Popup::default();
    popup_ctor(
        host,
        &mut popup,
        STACK_POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    let picked = pick_unit(game, host, controls, report, &mut popup, x, y, fonts);
    if let Some(unit) = picked {
        give_orders_to(game, host, clock, controls, report, windows, unit, fonts);
    }
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
    picked.is_some()
}

/// The unit on the square to give orders to, if the player has one there and picks one.
#[allow(clippy::too_many_arguments)]
fn pick_unit(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    popup: &mut Popup,
    x: i16,
    y: i16,
    fonts: PopupFonts,
) -> Option<i16> {
    let found = top_unit_in_square(game, host, controls, report, x, y, fonts);
    if found < 0 || unit_record(game, found).owner_nation() != game.header.turn_nation() as u8 {
        return None;
    }
    sort_stack_by_class(game, host, controls, report, found, fonts);
    let top = top_unit(&game.units, found);
    let record = unit_record(game, top);
    let is_alone = record.unit_below() < 0;
    if is_alone && (unit_is_active(game, top) || record.orders() != Orders::NONE) {
        game.units.records[top as usize].set_orders(Orders::NONE);
        return Some(top);
    }
    popup_setup_plain_1008_ce18(game, host, controls, popup, fonts.normal);
    list_the_stack(game, host, popup, top);
    let line_picked = popup_run_thunk_1008_cd83(game, host, controls, popup, report);
    if line_picked < FIRST_LINE_ID {
        return None;
    }
    let mut unit = top;
    for _ in FIRST_LINE_ID..line_picked {
        unit = next_unit(&game.units, unit);
    }
    Some(unit)
}

/// Lists the units of the stack from `top` down, up to ten, each with its picture.
fn list_the_stack(game: &Game, host: &mut impl WindowSystem, popup: &mut Popup, top: i16) {
    let mut unit = top;
    let mut line_id = FIRST_LINE_ID;
    loop {
        let line = unit_line(game, unit);
        let text = terminated_text(&line, 0, ROUTINE);
        let picture = icon_sprite_pointer(unit_icon(game, unit));
        popup_sprite(host, popup, picture, line_id, Some(text));
        line_id += 1;
        unit = next_unit(&game.units, unit);
        if unit < 0 || line_id > MOST_UNITS_LISTED {
            break;
        }
    }
}

/// A unit's line: its power's adjective and its kind's name, and for a colonist the
/// specialty it works as, in parentheses.
fn unit_line(game: &Game, unit_index: i16) -> [u8; LINE_BYTES] {
    let unit = *unit_record(game, unit_index);
    let mut line = [TERMINATOR; LINE_BYTES];
    let nation = usize::from(unit.owner_nation());
    let adjective = *game
        .nation_adjectives
        .get(nation)
        .unwrap_or_else(|| panic!("{ROUTINE} reads the adjective of power {nation}"));
    say_string(&mut line, &game.text_pool, adjective);
    space_string(&mut line);
    say_string(&mut line, &game.text_pool, kind_name(game, unit));
    let job = job_of_unit(game, unit_index);
    if job >= 0 {
        append_text(&mut line, OPENING, ROUTINE);
        say_string(&mut line, &game.text_pool, work_name(game, unit, job));
        append_text(&mut line, CLOSING, ROUTINE);
    }
    line
}

/// The name of what a colonist works as: its specialty's, or "expert" where that is what
/// its kind does, or "none" for a plain colonist from the docks.
fn work_name(game: &Game, unit: Unit, job: i16) -> i16 {
    let specialty = i16::from(unit.specialty().0);
    if i16::from(job as i8) == specialty {
        return game.misc_words[MISC_EXPERT];
    }
    if specialty == COLONIST_FROM_DOCKS {
        return game.misc_words[MISC_NONE];
    }
    let position = field_position::<Specialty>(specialty, colonist::NAME_OFFSET);
    table_i16(&game.specialties, position, ROUTINE)
}

fn kind_name(game: &Game, unit: Unit) -> i16 {
    let position = field_position::<UnitType>(i16::from(unit.kind().0), NAME_OFFSET);
    table_i16(&game.unit_types, position, ROUTINE)
}

/// Selects the unit without orders, drawing the square of the unit selected before without
/// its blink, and moves the unit's turn on.
#[allow(clippy::too_many_arguments)]
fn give_orders_to(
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
    windows: &TurnEndWindows,
    unit: i16,
    fonts: PopupFonts,
) {
    let selected = game.header.selected_unit();
    if selected >= 0 {
        let record = unit_record(game, selected);
        let (column, row) = (i16::from(record.x()), i16::from(record.y()));
        game.is_unit_blinking = false;
        draw_map_region(
            game,
            host,
            controls,
            report,
            windows.mini_map,
            column,
            row,
            1,
            1,
            true,
            fonts,
        );
        game.is_unit_blinking = true;
    }
    unit_activate(
        game,
        host,
        clock,
        controls,
        report,
        windows.mini_map,
        unit,
        fonts,
    );
    let selected = game.header.selected_unit();
    if selected >= 0 {
        game.units.records[selected as usize].set_orders(Orders::NONE);
    }
    game_brains_end_unit_turn(
        game,
        host,
        clock,
        controls,
        report,
        windows,
        MOVE_ON_NOT_FORCED,
        fonts,
    );
}

fn unit_record(game: &Game, unit: i16) -> &Unit {
    usize::try_from(unit)
        .ok()
        .and_then(|place| game.units.records.get(place))
        .unwrap_or_else(|| panic!("{ROUTINE} reads unit {unit}, outside the unit table"))
}

/// The original's `GameBrains_UnitActivate`: the player clicked the square `x`, `y` to give
/// orders to a unit there, so the turn is the player's, and the unit is picked as
/// [`orders_activate`] picks it.
#[allow(clippy::too_many_arguments)]
pub fn game_brains_unit_activate(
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
    windows: &TurnEndWindows,
    x: i16,
    y: i16,
    fonts: PopupFonts,
) {
    game.is_turn_handed_to_player = true;
    orders_activate(game, host, clock, controls, report, windows, x, y, fonts);
}

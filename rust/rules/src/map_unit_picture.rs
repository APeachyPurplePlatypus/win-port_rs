//! Draws a unit on the map window at its square, the selected unit solid or blinking.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_searches::find_colony;
use crate::popup_text::PopupFonts;
use crate::unit_facts::unit_record;
use crate::unit_piece::piece_draw_noport;
use crate::window_classes::ReportWindowParts;

/// Marks the unit's picture as one of a stack of several.
const STACK_SHOWN: i16 = 0x80;
/// Asks for the first ship on the unit's square to be shown in its place.
const SHIP_WANTED: i16 = 0x40;
/// Marks the unit as another nation's than the one viewing.
const SOMEONE_ELSES: i16 = 0x20;

/// The original's `GenerateUnitStack`: draws a unit on the map, centred across its square
/// and hanging from its top. The arrived unit's normal frame (`active` without `blink`)
/// draws nothing, and outside its blink a unit standing in a colony is left to the colony's
/// picture.
#[allow(clippy::too_many_arguments)]
pub fn generate_unit_stack(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &ReportWindowParts,
    unit_index: i16,
    active: i16,
    blink: i16,
    fonts: PopupFonts,
) {
    let is_active = active != 0;
    let is_blinking = blink != 0;
    if is_active && !is_blinking {
        return;
    }
    let unit = *unit_record(game, unit_index);
    let (column, row) = (i16::from(unit.x()), i16::from(unit.y()));
    if !is_active || !is_blinking {
        let colony = find_colony(game, host, controls, report, column, row, fonts);
        if colony >= 0 {
            return;
        }
    }

    let mut flags = if is_active {
        STACK_SHOWN
    } else {
        STACK_SHOWN | SHIP_WANTED
    };
    if unit.owner_nation() != game.header.view_nation() as u8 {
        flags |= SOMEONE_ELSES;
    }
    let view = &game.view;
    let left = column
        .wrapping_sub(view.first_column)
        .wrapping_mul(view.square_width);
    let top = row
        .wrapping_sub(view.first_row)
        .wrapping_mul(view.square_height);
    let x = (view.square_width >> 1).wrapping_add(left);
    piece_draw_noport(game, host, unit_index, flags, x, top);
}

/// The selected unit's ways of being drawn, as `GenerateUnitStack`'s two flags: solid; the
/// frame its blink hides it in, which draws nothing; and the frame it is shown in.
const SOLID: (i16, i16) = (0, 0);
const BLINK_HIDDEN: (i16, i16) = (1, 0);
const BLINK_SHOWN: (i16, i16) = (1, 1);

/// The original's `GenerateActiveUnit`: draws the selected unit. While it blinks it is drawn
/// only when `blink` is set; otherwise it is drawn solid.
pub fn generate_active_unit(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &ReportWindowParts,
    blink: i16,
    fonts: PopupFonts,
) {
    let mut draw_selected = |game: &mut Game, (active, blinking): (i16, i16)| {
        let selected = game.header.selected_unit();
        generate_unit_stack(
            game, host, controls, report, selected, active, blinking, fonts,
        );
    };
    if !game.is_unit_blinking {
        draw_selected(game, SOLID);
        return;
    }
    draw_selected(game, BLINK_HIDDEN);
    if blink != 0 {
        draw_selected(game, BLINK_SHOWN);
    }
}

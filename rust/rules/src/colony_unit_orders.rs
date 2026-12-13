//! The menu of orders for a unit picked on the colony screen.

use crate::colonist::{Specialty, COLONIST_FROM_DOCKS, EXPERT_NAME_OFFSET};
use crate::control_chain::Controls;
use crate::custom_house_dialog::ColonyWindowObject;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::icon::unit_icon;
use crate::message_arguments::{expand_text_template, popup_say, set_name_slot_1010_e658};
use crate::popup::Popup;
use crate::popup_closing::popup_dtor;
use crate::popup_lists::{popup_item, popup_set_active, popup_sprite};
use crate::popup_making::popup_ctor;
use crate::popup_running::popup_run_thunk_1010_e4b1;
use crate::popup_sizing::icon_sprite_pointer;
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_i16};
use crate::sound::sound_play;
use crate::stack_order::move_to_top;
use crate::text::{
    close_string, open_string, say_string, space_string, terminated_text, TERMINATOR,
};
use crate::text_dialogs::show_plain_step_1010_e484;
use crate::text_reader::{text_get, text_open, READER_BUFFER_BYTES};
use crate::unit::{Orders, Unit};
use crate::unit_chain::nth_noncarrier_in_chain;
use crate::unit_facts::{is_colonist, unit_is_active};
use crate::unit_type::{UnitType, NAME_OFFSET};
use crate::window_classes::ReportWindowParts;
use crate::window_system::{
    win_disable_1010_e459, win_enable_1010_e4d4, win_show_and_focus_1010_e4ff,
};

const ROUTINE: &str = "ColonyWin_ColonyClickUnits";
const ORDERS_POPUP_BYTES: u16 = 0x800;
const ORDERS_TEXT: &[u8] = b"COLONYUNIT";
const OPTIONS_TEXT: &[u8] = b"UNITOPTIONS";
/// A flag the menus of a unit's orders set on their popups, which no popup routine reads.
const UNIT_MENU_FLAG: i16 = 2;
/// The name slots the popup's text reads: the unit's kind, then its specialty.
const KIND_NAME_SLOT: i16 = 0;
const SPECIALTY_NAME_SLOT: i16 = 1;
const PICTURE_ID: i16 = 0;
/// The sound of a unit taking up arms to fortify.
const FORTIFYING_SOUND: u16 = 0x58;

/// The menu's lines, in the order `UNITOPTIONS` holds them; each is also the line's id.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Choice {
    MoveToFront,
    ClearOrders,
    Sentry,
    Fortify,
    NoChanges,
}

const CHOICES: [Choice; 5] = [
    Choice::MoveToFront,
    Choice::ClearOrders,
    Choice::Sentry,
    Choice::Fortify,
    Choice::NoChanges,
];

/// What the popup gives for a line: one more than its id.
const ANSWER_ABOVE_ID: i16 = 1;

/// The original's `ColonyWin_ColonyClickUnits`: offers a person the orders that would change
/// something for the unit picked on the colony's square, which is made the selected unit
/// where it can move, and carries out the order taken. The colony screen takes no input
/// meanwhile; after it the main window takes none and the colony screen takes the keyboard.
#[allow(clippy::too_many_arguments)]
pub fn colony_win_colony_click_units(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &ReportWindowParts,
    colony_window: ColonyWindowObject,
    fonts: PopupFonts,
) {
    let mut popup = Popup::default();
    popup_ctor(
        host,
        &mut popup,
        ORDERS_POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    win_disable_1010_e459(host, colony_window.screen);
    let unit_index = nth_noncarrier_in_chain(
        game,
        game.colony_square_first_unit,
        game.colony_square_picked,
    );
    if unit_index >= 0 {
        let answer = ask_for_orders(game, host, controls, report, &mut popup, unit_index, fonts);
        carry_out(game, host, controls, report, unit_index, answer, fonts);
    }
    win_disable_1010_e459(host, &mut game.main_window);
    win_enable_1010_e4d4(host, colony_window.screen);
    win_show_and_focus_1010_e4ff(host, controls, colony_window.screen, colony_window.dialog);
    popup_dtor(game, host, controls, &mut popup, fonts.normal);
}

fn ask_for_orders(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &ReportWindowParts,
    popup: &mut Popup,
    unit_index: i16,
    fonts: PopupFonts,
) -> i16 {
    if unit_is_active(game, unit_index) {
        game.header.set_selected_unit(unit_index);
    }
    let unit = *unit_record(game, unit_index);
    popup_say(game, KIND_NAME_SLOT, kind_name(game, unit));
    let specialty_name = specialty_in_parentheses(game, unit_index, unit);
    set_name_slot_1010_e658(
        &mut game.message_arguments,
        SPECIALTY_NAME_SLOT,
        terminated_text(&specialty_name, 0, ROUTINE),
    );
    show_plain_step_1010_e484(game, host, controls, popup, ORDERS_TEXT, fonts);
    popup.flags |= UNIT_MENU_FLAG;
    // The original gives up where this answers anything but nought, which it never does.
    text_open(&mut game.text_reader, host, Some(OPTIONS_TEXT));
    let picture = icon_sprite_pointer(unit_icon(game, unit_index));
    popup_sprite(host, popup, picture, PICTURE_ID, None);
    let font = popup.font;
    for choice in CHOICES {
        let line = next_choice_line(game);
        if !changes_something(game, unit_index, unit, choice) {
            continue;
        }
        let id = choice as i16;
        popup_item(host, popup, &font, terminated_text(&line, 0, ROUTINE), id);
        if choice == Choice::NoChanges {
            popup_set_active(popup, id);
        }
    }
    popup_run_thunk_1010_e4b1(game, host, controls, popup, report)
}

/// The unit's specialty as ` (Expert Farmer)`, or nothing for a unit that is not a colonist
/// or is a plain colonist from the docks.
fn specialty_in_parentheses(game: &Game, unit_index: i16, unit: Unit) -> [u8; READER_BUFFER_BYTES] {
    let mut text = [TERMINATOR; READER_BUFFER_BYTES];
    let specialty = i16::from(unit.specialty().0);
    if !is_colonist(game, unit_index) || specialty == COLONIST_FROM_DOCKS {
        return text;
    }
    let position = field_position::<Specialty>(specialty, EXPERT_NAME_OFFSET);
    let expert_name = table_i16(&game.specialties, position, ROUTINE);
    space_string(&mut text);
    open_string(&mut text);
    say_string(&mut text, &game.text_pool, expert_name);
    close_string(&mut text);
    text
}

fn next_choice_line(game: &mut Game) -> [u8; READER_BUFFER_BYTES] {
    text_get(&mut game.text_reader);
    let mut template = game.text_reader.line;
    let mut line = [TERMINATOR; READER_BUFFER_BYTES];
    expand_text_template(game, &mut template, &mut line);
    game.text_reader.line = template;
    line
}

fn changes_something(game: &Game, unit_index: i16, unit: Unit, choice: Choice) -> bool {
    let orders = unit.orders();
    match choice {
        Choice::MoveToFront => game.colony_square_first_unit != unit_index,
        Choice::ClearOrders => orders != Orders::NONE,
        Choice::Sentry => orders != Orders::SENTRY,
        Choice::Fortify => orders != Orders::FORTIFY && orders != Orders::FORTIFIED,
        Choice::NoChanges => true,
    }
}

fn carry_out(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &ReportWindowParts,
    unit_index: i16,
    answer: i16,
    fonts: PopupFonts,
) {
    let chosen = CHOICES
        .into_iter()
        .find(|&choice| choice as i16 + ANSWER_ABOVE_ID == answer);
    match chosen {
        Some(Choice::MoveToFront) => {
            move_to_top(game, host, controls, report, unit_index, fonts);
            game.colony_square_first_unit = unit_index;
            game.colony_square_picked = 0;
        }
        Some(Choice::ClearOrders) => unit_record_mut(game, unit_index).set_orders(Orders::NONE),
        Some(Choice::Sentry) => unit_record_mut(game, unit_index).set_orders(Orders::SENTRY),
        Some(Choice::Fortify) => {
            unit_record_mut(game, unit_index).set_orders(Orders::FORTIFY);
            sound_play(game, host, FORTIFYING_SOUND);
        }
        Some(Choice::NoChanges) | None => {}
    }
}

fn kind_name(game: &Game, unit: Unit) -> i16 {
    let position = field_position::<UnitType>(i16::from(unit.kind().0), NAME_OFFSET);
    table_i16(&game.unit_types, position, ROUTINE)
}

fn unit_record(game: &Game, unit_index: i16) -> &Unit {
    usize::try_from(unit_index)
        .ok()
        .and_then(|index| game.units.records.get(index))
        .unwrap_or_else(|| panic!("{ROUTINE} reads unit {unit_index}, outside the unit table"))
}

fn unit_record_mut(game: &mut Game, unit_index: i16) -> &mut Unit {
    usize::try_from(unit_index)
        .ok()
        .and_then(|index| game.units.records.get_mut(index))
        .unwrap_or_else(|| panic!("{ROUTINE} writes unit {unit_index}, outside the unit table"))
}

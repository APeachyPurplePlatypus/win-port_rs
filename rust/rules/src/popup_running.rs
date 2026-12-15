//! Runs a popup: shows it, waits for its answer, and reads back what was typed, picked and
//! checked in it.

use crate::control::{
    ctl_get_text, ctl_sel_text, get_checked_1050_8d83, listbox_get_text_1050_8d5d, Control,
};
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, SystemControls, TickClock, WindowSystem};
use crate::message_arguments::{NAME_SLOT_BYTES, NAME_SLOT_COUNT};
use crate::modal_loop::{event_win_modal, ModalWindow};
use crate::popup::{Popup, ANSWERED_FLAG};
use crate::popup_closing::popup_close;
use crate::popup_controls::CHECK_BOXES_FLAG;
use crate::popup_drawing::popup_draw;
use crate::popup_king::draw_kingo;
use crate::popup_lists::{CHECKED_ITEM_FLAG, HAS_LIST_FLAG, ITEM_FLAGS, ITEM_ID, ITEM_NEXT};
use crate::popup_portrait::NO_PORTRAIT;
use crate::popup_window::popup_owner_screen_mut;
use crate::window_classes::ReportWindowParts;
use crate::window_making::dialog_part_of;
use crate::window_object::get_w_77a;
use crate::window_ref::{EventWindow, Screen};
use crate::window_system::{
    msdo_all_tasks_1050_8be7, msflush_input_1050_8d10, msget_ticks_1050_8cf9,
    mshide_window_of_1050_8cd8, show_window_1050_8bc8, win_disable_1050_8c93, win_enable_1050_82e1,
};

const ROUTINE: &str = "Popup_exec";

/// Set in a popup's flags for one that is only drawn, never waited on.
pub const DRAWN_ONLY_FLAG: i16 = 8;
/// Set in a popup's flags for one left open once answered.
const KEPT_OPEN_FLAG: i16 = 0x800;

/// What the report window shows when it shows no report, and the report it can stay
/// shown over a popup with: the trade routes.
const NO_REPORT: i16 = -1;
const TRADE_ROUTES_REPORT: i16 = 0x63;

/// The colours of the game's palette a popup may take over while the report window is hidden.
const FIRST_KEPT_COLOUR: i16 = 0x8e;
const KEPT_COLOURS: i16 = 0x61;
const BYTES_OF_A_COLOUR: usize = 3;
const KEPT_COLOUR_BYTES: usize = KEPT_COLOURS as usize * BYTES_OF_A_COLOUR;

/// The popup's tribe for a message from the crown, shown after the king's animation.
pub(crate) const KING_TRIBE: i16 = 8;
const KING_FRAMES: i16 = 5;
const TICKS_PER_KING_FRAME: i32 = 15;
/// The popup's tile laid over where the king's frames are drawn, before each frame.
const KING_TILE_SIZE: usize = 0x20;
const KING_TILES_ACROSS: std::ops::RangeInclusive<i16> = 0..=0x60;
const KING_TILES_DOWN: std::ops::RangeInclusive<i16> = 0x40..=0xd2;

/// How long a list box's line may be.
const LIST_LINE_BYTES: usize = 0x50;

impl ModalWindow for Popup {
    fn screen(&self) -> &Screen {
        &self.window.screen
    }

    fn events(&mut self) -> &mut EventWindow {
        &mut self.window.events
    }
}

/// The original's `Popup_exec`: shows a popup and waits for its answer, and gives that
/// answer; nought at once while another popup is current. What was typed into its first box
/// goes to `text`, where there is room for it.
pub fn popup_exec(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock),
    controls: &mut Controls,
    popup: &mut Popup,
    report: &mut ReportWindowParts,
    text: Option<&mut [u8]>,
) -> i16 {
    let destination = match text {
        Some(text) => TypedTextDestination::Text(text),
        None => TypedTextDestination::Nowhere,
    };
    run_popup(game, host, controls, popup, report, destination)
}

/// Where a popup's run copies what was typed into its first box.
pub(crate) enum TypedTextDestination<'text> {
    Nowhere,
    Text(&'text mut [u8]),
    /// The first name slot, which the run also copies each box's text to where there is more
    /// than one box.
    FirstNameSlot,
}

/// Runs the popup as [`popup_exec`] does, copying what was typed into its first box to
/// `destination`.
pub(crate) fn run_popup(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock),
    controls: &mut Controls,
    popup: &mut Popup,
    report: &mut ReportWindowParts,
    destination: TypedTextDestination,
) -> i16 {
    if game.popup_is_current {
        return 0;
    }
    win_disable_1050_8c93(host, popup_owner_screen_mut(game, report, ROUTINE));
    let kept_colours = hide_report_window(game, host, report);
    popup_draw(game, host, controls, report, popup);
    if popup.flags & DRAWN_ONLY_FLAG == 0 {
        if game.popup_tribe == KING_TRIBE {
            animate_king(host, popup);
        }
        wait_for_answer(game, host, controls, popup);
        read_answers(game, host, controls, popup, destination);
        if popup.flags & KEPT_OPEN_FLAG == 0 {
            popup_close(game, host, controls, popup);
            msdo_all_tasks_1050_8be7(host);
        }
        game.popup_tribe = NO_PORTRAIT;
        game.popup_figure = NO_PORTRAIT;
        game.popup_nation = NO_PORTRAIT;
    }
    win_enable_1050_82e1(host, popup_owner_screen_mut(game, report, ROUTINE));
    restore_report_window(host, controls, report, kept_colours);
    popup.result
}

/// Hides the report window where it shows a report the popup's colours may spoil, giving
/// the colours kept to put back.
fn hide_report_window(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    report: &mut ReportWindowParts,
) -> Option<[u8; KEPT_COLOUR_BYTES]> {
    let shown = get_w_77a(&report.report);
    if shown == NO_REPORT || shown == TRADE_ROUTES_REPORT {
        return None;
    }
    let mut colours = [0; KEPT_COLOUR_BYTES];
    host.copy_palette_colors(
        &game.game_palette,
        FIRST_KEPT_COLOUR,
        KEPT_COLOURS,
        &mut colours,
    );
    mshide_window_of_1050_8cd8(host, &report.child.window.screen);
    msdo_all_tasks_1050_8be7(host);
    Some(colours)
}

/// Shows the report window again where it shows a report, with the colours kept for it.
fn restore_report_window(
    host: &mut (impl Drawing + WindowSystem),
    controls: &Controls,
    report: &mut ReportWindowParts,
    kept_colours: Option<[u8; KEPT_COLOUR_BYTES]>,
) {
    if get_w_77a(&report.report) == NO_REPORT {
        return;
    }
    // BUG(1995) B106: over the trade routes report no colours were kept, and the original
    // sets them from whatever its stack held; the port leaves them as they are.
    if let Some(colours) = kept_colours {
        host.fill_game_palette(FIRST_KEPT_COLOUR, KEPT_COLOURS, &colours);
    }
    let window = &report.child.window;
    show_window_1050_8bc8(host, controls, &window.screen, &window.dialog);
    msdo_all_tasks_1050_8be7(host);
}

/// Plays the king's animation in the popup, a frame each time the clock moves on, the
/// popup's tile laid under each frame.
fn animate_king(host: &mut (impl Drawing + WindowSystem + TickClock), popup: &Popup) {
    for frame in 1..=KING_FRAMES {
        let until = msget_ticks_1050_8cf9(host).wrapping_add(TICKS_PER_KING_FRAME);
        while msget_ticks_1050_8cf9(host) < until {}
        for y in KING_TILES_DOWN.step_by(KING_TILE_SIZE) {
            for x in KING_TILES_ACROSS.step_by(KING_TILE_SIZE) {
                host.draw_sprite(&popup.tile, &popup.window.port, x, y);
            }
        }
        draw_kingo(host, &popup.window.port, &popup.window.screen, frame);
    }
}

/// Runs the popup's window as the game's modal window, then lets the system handle events
/// until the popup has its answer.
fn wait_for_answer(
    game: &mut Game,
    host: &mut impl WindowSystem,
    controls: &mut Controls,
    popup: &mut Popup,
) {
    let window_object = popup
        .window_object
        .unwrap_or_else(|| panic!("{ROUTINE} waits on a popup that has no window"));
    event_win_modal(game, host, popup, dialog_part_of(window_object));
    msflush_input_1050_8d10(host);
    while popup.flags & ANSWERED_FLAG == 0 {
        host.do_popup_task(game, controls, popup);
    }
}

/// Reads back what the popup's boxes hold: the typed texts, the item whose text is picked
/// in its list where it has no answer yet, or which of its check boxes are checked.
fn read_answers(
    game: &mut Game,
    host: &mut impl WindowSystem,
    controls: &Controls,
    popup: &mut Popup,
    destination: TypedTextDestination,
) {
    read_typed_texts(game, host, controls, popup, destination);
    if popup.flags & HAS_LIST_FLAG != 0 {
        if popup.result == 0 {
            if let Some(id) = picked_item_id(host, controls, popup) {
                popup.result = id;
            }
        }
    } else if popup.flags & CHECK_BOXES_FLAG != 0 {
        mark_checked_items(popup);
    }
}

/// Copies what was typed into the first box to `destination`, and, where there is more
/// than one box, what was typed into each to the name slot of its place.
fn read_typed_texts(
    game: &mut Game,
    host: &mut impl WindowSystem,
    controls: &Controls,
    popup: &Popup,
    destination: TypedTextDestination,
) {
    if popup.edit_boxes.is_some() {
        let first_box = edit_box_control(controls, popup, 0);
        match destination {
            TypedTextDestination::Nowhere => {}
            TypedTextDestination::Text(text) => ctl_get_text(host, first_box, text),
            TypedTextDestination::FirstNameSlot => {
                ctl_get_text(host, first_box, name_slot_mut(game, 0));
            }
        }
    }
    if popup.edit_count <= 1 {
        return;
    }
    for index in 0..popup.edit_count {
        let name = name_slot_mut(game, index);
        ctl_get_text(host, edit_box_control(controls, popup, index), name);
    }
}

fn name_slot_mut(game: &mut Game, index: i16) -> &mut [u8] {
    let slot = usize::try_from(index).unwrap();
    if slot >= NAME_SLOT_COUNT {
        panic!("{ROUTINE} copies a typed text past the {NAME_SLOT_COUNT} name slots");
    }
    &mut game.message_arguments.names[slot * NAME_SLOT_BYTES..][..NAME_SLOT_BYTES]
}

fn edit_box_control<'controls>(
    controls: &'controls Controls,
    popup: &Popup,
    index: i16,
) -> &'controls Control {
    let address = popup
        .edit_boxes
        .as_ref()
        .and_then(|boxes| boxes.address_at(index))
        .unwrap_or_else(|| panic!("{ROUTINE} reads typing box {index}, which it did not make"));
    controls.at(address, ROUTINE)
}

/// The id of the last item whose text is the line picked in the popup's list, where one is.
fn picked_item_id(host: &mut impl WindowSystem, controls: &Controls, popup: &Popup) -> Option<i16> {
    let list_box = popup
        .list_box
        .as_ref()
        .unwrap_or_else(|| panic!("{ROUTINE} reads the list of a popup that has none"));
    let control = controls.at(list_box.address, ROUTINE);
    let mut picked = [0; LIST_LINE_BYTES];
    ctl_sel_text(host, control, &mut picked);
    let mut picked_id = None;
    let mut item = popup.first_item;
    let mut line: i16 = 0;
    while let Some(place) = item {
        let mut item_text = [0; LIST_LINE_BYTES];
        listbox_get_text_1050_8d5d(host, control, line, &mut item_text);
        if text_before_end(&picked) == text_before_end(&item_text) {
            picked_id = Some(popup.arena.number_at(place + ITEM_ID, ROUTINE));
        }
        item = popup.arena.place_at(place + ITEM_NEXT, ROUTINE);
        line = line.wrapping_add(1);
    }
    picked_id
}

fn text_before_end(text: &[u8]) -> &[u8] {
    let end = text
        .iter()
        .position(|&letter| letter == 0)
        .unwrap_or(text.len());
    &text[..end]
}

/// Marks each item checked whose check box is checked, and only those.
fn mark_checked_items(popup: &mut Popup) {
    let mut item = popup.first_item;
    let mut index = 0;
    while let Some(place) = item {
        let flags = popup.arena.number_at(place + ITEM_FLAGS, ROUTINE) & !CHECKED_ITEM_FLAG;
        let check_box = popup
            .check_boxes
            .as_ref()
            .and_then(|boxes| boxes.parts.get(index))
            .unwrap_or_else(|| panic!("{ROUTINE} reads check box {index}, which it did not make"));
        let checked = if get_checked_1050_8d83(check_box) != 0 {
            CHECKED_ITEM_FLAG
        } else {
            0
        };
        popup
            .arena
            .set_number_at(place + ITEM_FLAGS, flags | checked, ROUTINE);
        index += 1;
        item = popup.arena.place_at(place + ITEM_NEXT, ROUTINE);
    }
}

/// The original's `popup_run_thunk_1008_cd83`: runs a popup and gives its answer, with nowhere to
/// copy what was typed into it.
pub fn popup_run_thunk_1008_cd83(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock),
    controls: &mut Controls,
    popup: &mut Popup,
    report: &mut ReportWindowParts,
) -> i16 {
    popup_exec(game, host, controls, popup, report, None)
}

/// The original's `popup_run_thunk_1010_e4b1`: runs a popup and gives its answer, with nowhere to
/// copy what was typed into it.
pub fn popup_run_thunk_1010_e4b1(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock),
    controls: &mut Controls,
    popup: &mut Popup,
    report: &mut ReportWindowParts,
) -> i16 {
    popup_exec(game, host, controls, popup, report, None)
}

/// The original's `popup_run_thunk_1018_b44f`: runs a popup and gives its answer, with nowhere to
/// copy what was typed into it.
pub fn popup_run_thunk_1018_b44f(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock),
    controls: &mut Controls,
    popup: &mut Popup,
    report: &mut ReportWindowParts,
) -> i16 {
    popup_exec(game, host, controls, popup, report, None)
}

/// The original's `popup_run_thunk_1020_a903`: runs a popup and gives its answer, with nowhere to
/// copy what was typed into it.
pub fn popup_run_thunk_1020_a903(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock),
    controls: &mut Controls,
    popup: &mut Popup,
    report: &mut ReportWindowParts,
) -> i16 {
    popup_exec(game, host, controls, popup, report, None)
}

/// The original's `popup_run_thunk_1028_e46b`: runs a popup and gives its answer, with nowhere to
/// copy what was typed into it.
pub fn popup_run_thunk_1028_e46b(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock),
    controls: &mut Controls,
    popup: &mut Popup,
    report: &mut ReportWindowParts,
) -> i16 {
    popup_exec(game, host, controls, popup, report, None)
}

/// The original's `popup_run_thunk_1030_ebe7`: runs a popup and gives its answer, with nowhere to
/// copy what was typed into it.
pub fn popup_run_thunk_1030_ebe7(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock),
    controls: &mut Controls,
    popup: &mut Popup,
    report: &mut ReportWindowParts,
) -> i16 {
    popup_exec(game, host, controls, popup, report, None)
}

/// The original's `popup_run_thunk_1048_de13`: runs a popup and gives its answer, with nowhere to
/// copy what was typed into it.
pub fn popup_run_thunk_1048_de13(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock),
    controls: &mut Controls,
    popup: &mut Popup,
    report: &mut ReportWindowParts,
) -> i16 {
    popup_exec(game, host, controls, popup, report, None)
}

/// The original's `popup_run_default`: runs a popup and gives its answer, with nowhere to copy
/// what was typed into it.
pub fn popup_run_default(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock),
    controls: &mut Controls,
    popup: &mut Popup,
    report: &mut ReportWindowParts,
) -> i16 {
    popup_exec(game, host, controls, popup, report, None)
}

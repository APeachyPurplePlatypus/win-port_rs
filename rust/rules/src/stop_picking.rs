//! The list of the current trade route's stops a person picks one from.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::placeholders::report_error_1028_e4db;
use crate::popup::Popup;
use crate::popup_closing::popup_dtor;
use crate::popup_lists::{popup_item, popup_set_active};
use crate::popup_making::popup_ctor;
use crate::popup_running::popup_run_thunk_1028_e46b;
use crate::popup_sizing::HAS_A_CANCEL_BUTTON;
use crate::popup_text::PopupFonts;
use crate::record::table_byte;
use crate::route::{dest_name, STOP_COUNT_OFFSET};
use crate::text_dialogs::show_plain_dialog_1028_e43b;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "dest_get";
const STOP_POPUP_BYTES: u16 = 0x800;
const PLAIN_DIALOG: i16 = 0;
const SEA_ROUTE_TEXT: &[u8] = b"SAILPORT";
const LAND_ROUTE_TEXT: &[u8] = b"TRAVELPLACE";
/// Where a route record keeps whether it goes by sea.
const BY_SEA_OFFSET: u16 = 0x20;
const ITEM_NOTE: &[u8] = b"item set";
const ANSWER_NOTE: &[u8] = b"event returned";
/// Each stop is listed with the id one above its number, and the popup answers with that id.
const ID_ABOVE_STOP: i16 = 1;
const NO_STOP_PICKED: i16 = -1;

/// The original's `dest_get`: asks a person to pick one of the current trade route's stops,
/// listed by name, `current_stop` chosen to begin with; asked as a port for a route by sea
/// and as a colony otherwise. Gives the stop picked, or -1.
pub fn dest_get(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    current_stop: i16,
    fonts: PopupFonts,
) -> i16 {
    let mut popup = Popup::default();
    popup_ctor(
        host,
        &mut popup,
        STOP_POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    let title = match current_route_byte(game, BY_SEA_OFFSET) != 0 {
        true => SEA_ROUTE_TEXT,
        false => LAND_ROUTE_TEXT,
    };
    show_plain_dialog_1028_e43b(
        game,
        host,
        controls,
        report,
        &mut popup,
        title,
        PLAIN_DIALOG,
        fonts,
    );
    popup.flags |= HAS_A_CANCEL_BUTTON;
    list_stops(game, host, &mut popup, current_stop);
    let answer = popup_run_thunk_1028_e46b(game, host, controls, &mut popup, report);
    report_error_1028_e4db(ANSWER_NOTE, i32::from(answer));
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
    match answer > 0 {
        true => answer - ID_ABOVE_STOP,
        false => NO_STOP_PICKED,
    }
}

/// The count of stops is read again for every stop, as the original reads it.
fn list_stops(game: &Game, host: &mut impl WindowSystem, popup: &mut Popup, current_stop: i16) {
    let font = popup.font;
    let mut stop = 0;
    while stop < i16::from(current_route_byte(game, STOP_COUNT_OFFSET)) {
        let id = stop + ID_ABOVE_STOP;
        popup_item(host, popup, &font, dest_name(game, stop), id);
        report_error_1028_e4db(ITEM_NOTE, i32::from(id));
        if stop == current_stop {
            popup_set_active(popup, id);
        }
        stop += 1;
    }
}

fn current_route_byte(game: &Game, offset: u16) -> u8 {
    let position = game.current.route_record_position.wrapping_add(offset);
    table_byte(&game.routes, i32::from(position), ROUTINE)
}

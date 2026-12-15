//! The list of trade routes a person picks one from.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::message_arguments::popup_say;
use crate::popup::Popup;
use crate::popup_closing::popup_dtor;
use crate::popup_lists::{popup_item, popup_set_active};
use crate::popup_making::popup_ctor;
use crate::popup_running::popup_run_thunk_1028_e46b;
use crate::popup_sizing::HAS_A_CANCEL_BUTTON;
use crate::popup_text::PopupFonts;
use crate::record::table_byte;
use crate::route::set_dest;
use crate::text::{append_text, period_string, say_number, terminated_text, TERMINATOR};
use crate::text_dialogs::{
    show_plain_dialog_1028_e43b, show_text_dialog_1028_e48e, show_text_dialog_a,
};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "route_get";

const ROUTE_POPUP_BYTES: u16 = 0x800;
const LINE_BYTES: usize = 0x50;
const PLAIN_DIALOG: i16 = 0;
const NO_FLAGS: i16 = 0;
const NO_ROUTES_TEXT: &[u8] = b"TRADENONE";
const NO_ROUTES_OF_THE_KIND_TEXT: &[u8] = b"TRADENONE2";

/// The kinds of route asked for: every route, or only those by land or by sea.
const EVERY_ROUTE: i16 = 0;
const SEA_ROUTES: i16 = 2;
/// Where a route record keeps whether it goes by sea.
pub(crate) const BY_SEA_OFFSET: u16 = 0x20;

/// The route labels told when no route is of the kind asked for: the one for routes of
/// that kind where the last route is of it, and otherwise the other.
const LABEL_OF_THE_KIND: usize = 3;
const LABEL_OF_THE_OTHER_KIND: usize = 4;
const LABEL_SLOT: i16 = 0;

/// The popup answers with the id of the item picked and one more; the routes' ids are one
/// above their numbers.
const NO_ROUTE_PICKED: i16 = -1;

/// The original's `route_get`: asks a person, with the text `title`, to pick one of the
/// trade routes of a kind (0 every route, 1 those by land, 2 those by sea), listed by
/// number and name, `route` chosen to begin with. Gives the route picked, or -1. With no
/// routes at all, or none of the kind, the person is told so instead.
#[allow(clippy::too_many_arguments)]
pub fn route_get(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    kind: i16,
    route: i16,
    title: &[u8],
    fonts: PopupFonts,
) -> i16 {
    let mut popup = Popup::default();
    popup_ctor(
        host,
        &mut popup,
        ROUTE_POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    let asked = RouteAsked { kind, route, title };
    let picked = pick_route(game, host, controls, report, &mut popup, asked, fonts);
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
    picked
}

/// The kind of route asked for, the route chosen to begin with, and the text asked with.
#[derive(Clone, Copy)]
struct RouteAsked<'title> {
    kind: i16,
    route: i16,
    title: &'title [u8],
}

fn pick_route(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    popup: &mut Popup,
    asked: RouteAsked,
    fonts: PopupFonts,
) -> i16 {
    if game.header.trade_route_count() < 1 {
        show_text_dialog_1028_e48e(game, host, controls, report, NO_ROUTES_TEXT, fonts);
        return NO_ROUTE_PICKED;
    }
    show_plain_dialog_1028_e43b(
        game,
        host,
        controls,
        report,
        popup,
        asked.title,
        PLAIN_DIALOG,
        fonts,
    );
    popup.flags |= HAS_A_CANCEL_BUTTON;
    let listed_count = list_routes(game, host, popup, asked);
    if listed_count == 0 {
        tell_of_no_route_of_the_kind(game, host, controls, report, asked.kind, fonts);
        return NO_ROUTE_PICKED;
    }
    let answer = popup_run_thunk_1028_e46b(game, host, controls, popup, report);
    let id_picked = answer.wrapping_sub(1);
    match id_picked > 0 {
        true => id_picked - 1,
        false => NO_ROUTE_PICKED,
    }
}

/// Adds each route of the kind asked for to the popup, numbered one above the route, and
/// chooses the route asked for. Gives how many were added; the last route is left current.
fn list_routes(
    game: &mut Game,
    host: &mut impl WindowSystem,
    popup: &mut Popup,
    asked: RouteAsked,
) -> i16 {
    let font = popup.font;
    let mut listed_count = 0;
    let mut route = 0;
    while game.header.trade_route_count() > route {
        set_dest(game, route);
        if asked.kind == EVERY_ROUTE || is_current_route_of_kind(game, asked.kind) {
            let id = route + 1;
            let line = route_line(game, id);
            popup_item(host, popup, &font, terminated_text(&line, 0, ROUTINE), id);
            listed_count += 1;
            if route == asked.route {
                popup_set_active(popup, id);
            }
        }
        route += 1;
    }
    listed_count
}

fn is_current_route_of_kind(game: &Game, kind: i16) -> bool {
    let position = game
        .current
        .route_record_position
        .wrapping_add(BY_SEA_OFFSET);
    let by_sea = table_byte(&game.routes, i32::from(position), ROUTINE);
    by_sea == u8::from(kind == SEA_ROUTES)
}

/// The route's number, a full stop and its name.
fn route_line(game: &Game, number: i16) -> [u8; LINE_BYTES] {
    let mut line = [TERMINATOR; LINE_BYTES];
    say_number(&mut line, number);
    period_string(&mut line);
    append_text(&mut line, &current_route_name(game), ROUTINE);
    line
}

/// The name the current route's record starts with, up to the first zero byte.
fn current_route_name(game: &Game) -> Vec<u8> {
    let start = i32::from(game.current.route_record_position);
    (start..)
        .map(|position| table_byte(&game.routes, position, ROUTINE))
        .take_while(|letter| *letter != TERMINATOR)
        .collect()
}

fn tell_of_no_route_of_the_kind(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    kind: i16,
    fonts: PopupFonts,
) {
    let label = match is_current_route_of_kind(game, kind) {
        true => LABEL_OF_THE_KIND,
        false => LABEL_OF_THE_OTHER_KIND,
    };
    popup_say(game, LABEL_SLOT, game.data_words.route_labels[label]);
    show_text_dialog_a(
        game,
        host,
        controls,
        report,
        NO_ROUTES_OF_THE_KIND_TEXT,
        NO_FLAGS,
        fonts,
    );
}

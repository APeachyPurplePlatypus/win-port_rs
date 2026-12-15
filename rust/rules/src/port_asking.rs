//! The list of ports a person sends a unit to, or names a trade route's stop from.

use crate::colony::NAME_OFFSET;
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::popup::Popup;
use crate::popup_closing::popup_dtor;
use crate::popup_lists::{popup_grey, popup_item, popup_set_active};
use crate::popup_making::popup_ctor;
use crate::popup_running::popup_run_thunk_1028_e46b;
use crate::popup_sizing::HAS_A_CANCEL_BUTTON;
use crate::popup_text::PopupFonts;
use crate::port::{valid_port, NO_COLONY};
use crate::screen_titles::word_of;
use crate::text::{
    close_string, open_string, say_string, space_string, strings, terminated_text, TERMINATOR,
};
use crate::text_dialogs::show_plain_dialog_1028_e43b;
use crate::unit_facts::{is_ship, unit_record};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "ask_port";

const PORT_POPUP_BYTES: u16 = 0x800;
const LINE_BYTES: usize = 0x50;
const PLAIN_DIALOG: i16 = 0;
const SHIP_TITLE: &[u8] = b"SAILPORT";
const LAND_UNIT_TITLE: &[u8] = b"TRAVELPLACE";
const ROUTE_STOP_TITLE: &[u8] = b"TRADESTART";

/// The colony title that reads "More".
const MORE_TITLE: usize = 6;
/// The route label offered as the caller's own last item.
const EXTRA_ITEM_LABEL: usize = 8;

const PORTS_ON_A_FULL_PAGE: i16 = 10;
/// The most ports listed without pages; the European port is counted as one more.
const MOST_PORTS_ON_ONE_PAGE: i16 = 10;

const EARLIER_PAGE_ITEM: i16 = 0x3e5;
const LATER_PAGE_ITEM: i16 = 0x3e6;
/// The European port's item, the number valid_port takes for "no colony" as well.
const EUROPE_ITEM: i16 = NO_COLONY;
const EXTRA_ITEM: i16 = 0x3e8;

/// The popup answers with the id of the item picked and one more, and with nought when
/// it is dismissed.
const ANSWER_ABOVE_ID: i16 = 1;
const EARLIER_PAGE_ANSWER: i16 = EARLIER_PAGE_ITEM + ANSWER_ABOVE_ID;
const LATER_PAGE_ANSWER: i16 = LATER_PAGE_ITEM + ANSWER_ABOVE_ID;
const NOTHING_ANSWERED: i16 = 0;

/// The original's `ask_port`: asks a person which port a unit is to go to, or, with no
/// unit (a negative number), which colony a trade route stops at. Every colony
/// `valid_port` lets the unit reach is listed, ten to a page, with the nation's European
/// port first for a ship that can sail there. With `mark_here` set, the colony the unit
/// stands in is greyed for a ship and left out for any other unit; with `offer_extra` set,
/// the route label "delete destination" follows the last page as item 0x3e8. `current`
/// is the port chosen to begin with. Gives the colony picked, 0x3e7 for Europe, 0x3e8 for
/// the extra item, or -1.
#[allow(clippy::too_many_arguments)]
pub fn ask_port(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit_index: i16,
    current: i16,
    mark_here: i16,
    offer_extra: i16,
    fonts: PopupFonts,
) -> i16 {
    let mut popup = Popup::default();
    popup_ctor(
        host,
        &mut popup,
        PORT_POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    let asked = PortAsked {
        unit_index,
        current,
        is_here_marked: mark_here != 0,
        is_extra_offered: offer_extra != 0,
    };
    let answer = page_through_ports(game, host, controls, report, &mut popup, asked, fonts);
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
    answer.wrapping_sub(ANSWER_ABOVE_ID)
}

/// The unit asked about, the port chosen to begin with, and the caller's two choices.
#[derive(Clone, Copy)]
struct PortAsked {
    unit_index: i16,
    current: i16,
    is_here_marked: bool,
    is_extra_offered: bool,
}

/// Which ports one page lists, counted with the European port as the first.
#[derive(Clone, Copy)]
struct Page {
    number: i16,
    first: i16,
    last: i16,
    is_last: bool,
}

/// Shows the ports page by page until the person picks one or dismisses the popup, and
/// gives the popup's last answer.
fn page_through_ports(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    popup: &mut Popup,
    asked: PortAsked,
    fonts: PopupFonts,
) -> i16 {
    let reachable_count = count_reachable_colonies(game, asked.unit_index);
    let (page_count, ports_per_page) = match reachable_count > MOST_PORTS_ON_ONE_PAGE {
        // BUG(1995) B109: the European port takes a place on the first page that the page
        // count leaves out, so a ship with a multiple of ten colonies past ten never sees
        // its last colony.
        true => (
            (reachable_count + 9) / PORTS_ON_A_FULL_PAGE,
            PORTS_ON_A_FULL_PAGE,
        ),
        false => (1, reachable_count + 1),
    };
    let mut page_number: i16 = 0;
    let mut is_a_port_chosen = false;
    let mut answer = NOTHING_ANSWERED;
    loop {
        let first = page_number.wrapping_mul(ports_per_page);
        let page = Page {
            number: page_number,
            first,
            last: first.wrapping_add(ports_per_page).wrapping_sub(1),
            is_last: page_count - 1 <= page_number,
        };
        show_plain_dialog_1028_e43b(
            game,
            host,
            controls,
            report,
            popup,
            title_for(game, asked.unit_index),
            PLAIN_DIALOG,
            fonts,
        );
        popup.flags |= HAS_A_CANCEL_BUTTON;
        list_page(game, host, popup, asked, page, &mut is_a_port_chosen);
        if popup.item_count < 1 {
            return answer;
        }
        answer = popup_run_thunk_1028_e46b(game, host, controls, popup, report);
        match answer {
            EARLIER_PAGE_ANSWER => page_number -= 1,
            LATER_PAGE_ANSWER => page_number += 1,
            _ => return answer,
        }
    }
}

fn count_reachable_colonies(game: &mut Game, unit_index: i16) -> i16 {
    let mut reachable_count = 0;
    for colony in 0..game.header.colony_count() {
        if valid_port(game, colony, unit_index) {
            reachable_count += 1;
        }
    }
    reachable_count
}

fn title_for(game: &Game, unit_index: i16) -> &'static [u8] {
    if unit_index < 0 {
        return ROUTE_STOP_TITLE;
    }
    match is_ship(unit_record(game, unit_index).kind()) {
        true => SHIP_TITLE,
        false => LAND_UNIT_TITLE,
    }
}

/// Adds one page's items: "More" back to the page before, the European port, the colonies
/// the page holds, and "More" on to the next page or the caller's extra item. The first
/// port listed while none is chosen becomes the chosen one, as does `current`.
fn list_page(
    game: &mut Game,
    host: &mut impl WindowSystem,
    popup: &mut Popup,
    asked: PortAsked,
    page: Page,
    is_a_port_chosen: &mut bool,
) {
    if page.number > 0 {
        add_word_item(game, host, popup, more_word(game), EARLIER_PAGE_ITEM);
    }
    let mut place = 0;
    if can_sail_to_europe(game, asked.unit_index) {
        if page.number == 0 {
            add_europe(game, host, popup, asked.current, is_a_port_chosen);
        }
        place += 1;
    }
    for colony in 0..game.header.colony_count() {
        if !valid_port(game, colony, asked.unit_index) {
            continue;
        }
        if (page.first..=page.last).contains(&place) {
            add_colony(game, host, popup, asked, colony, is_a_port_chosen);
        }
        place += 1;
    }
    if !page.is_last {
        add_word_item(game, host, popup, more_word(game), LATER_PAGE_ITEM);
    } else if asked.is_extra_offered {
        let extra_word = game.data_words.route_labels[EXTRA_ITEM_LABEL];
        add_word_item(game, host, popup, extra_word, EXTRA_ITEM);
    }
}

fn more_word(game: &Game) -> i16 {
    game.data_words.colony_titles[MORE_TITLE]
}

fn add_word_item(game: &Game, host: &mut impl WindowSystem, popup: &mut Popup, word: i16, id: i16) {
    let font = popup.font;
    popup_item(host, popup, &font, strings(&game.text_pool, word), id);
}

fn can_sail_to_europe(game: &mut Game, unit_index: i16) -> bool {
    unit_index >= 0
        && is_ship(unit_record(game, unit_index).kind())
        && valid_port(game, NO_COLONY, unit_index)
}

/// Adds the European port, named for the nation on turn, chosen when it is `current` or
/// no port is chosen yet.
fn add_europe(
    game: &Game,
    host: &mut impl WindowSystem,
    popup: &mut Popup,
    current: i16,
    is_a_port_chosen: &mut bool,
) {
    let line = europe_line(game);
    let font = popup.font;
    popup_item(
        host,
        popup,
        &font,
        terminated_text(&line, 0, ROUTINE),
        EUROPE_ITEM,
    );
    if current == EUROPE_ITEM || !*is_a_port_chosen {
        popup_set_active(popup, EUROPE_ITEM);
        *is_a_port_chosen = true;
    }
}

/// The nation's home port and, in parentheses, the nation's name.
fn europe_line(game: &Game) -> [u8; LINE_BYTES] {
    let nation = game.header.turn_nation();
    let pool = &game.text_pool;
    let mut line = [TERMINATOR; LINE_BYTES];
    say_string(
        &mut line,
        pool,
        word_of(&game.data_words.home_ports, nation, ROUTINE),
    );
    space_string(&mut line);
    open_string(&mut line);
    say_string(
        &mut line,
        pool,
        word_of(&game.nation_names, nation, ROUTINE),
    );
    close_string(&mut line);
    line
}

/// Adds the colony valid_port has just made current, unless it is where a unit other than
/// a ship stands and that is marked: greyed when it is where the unit stands, chosen when
/// it is `current` or the first port listed.
fn add_colony(
    game: &Game,
    host: &mut impl WindowSystem,
    popup: &mut Popup,
    asked: PortAsked,
    colony: i16,
    is_a_port_chosen: &mut bool,
) {
    let is_here = asked.is_here_marked && is_unit_in_current_colony(game, asked.unit_index);
    if is_here && !is_ship(unit_record(game, asked.unit_index).kind()) {
        return;
    }
    let record = &game.colonies[game.current.colony_record];
    let name = terminated_text(&record.0, NAME_OFFSET, ROUTINE);
    let font = popup.font;
    popup_item(host, popup, &font, name, colony);
    if is_here {
        popup_grey(popup, colony, 1);
    } else if asked.current == colony {
        popup_set_active(popup, colony);
        *is_a_port_chosen = true;
    }
    if !*is_a_port_chosen {
        popup_set_active(popup, colony);
        *is_a_port_chosen = true;
    }
}

fn is_unit_in_current_colony(game: &Game, unit_index: i16) -> bool {
    assert!(
        unit_index >= 0,
        "{ROUTINE} marks where unit {unit_index} stands, a unit before the table"
    );
    let unit = unit_record(game, unit_index);
    let colony = &game.colonies[game.current.colony_record];
    unit.x() == colony.x() && unit.y() == colony.y()
}

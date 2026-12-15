//! The choices the player makes for a new game: the level of difficulty, the nation and its
//! leader's name, after which two pages introduce the nation. Every European power is then
//! handed to the computer but the player's.

use crate::control_chain::Controls;
use crate::control_look::{set_wrap_font, SMALL_FONT_AT};
use crate::desktop_backdrop::GAME_PALETTE_AT;
use crate::drawing::{port_height_1008_db11, port_width_1008_daf2, Port};
use crate::event_table::{
    set_on_keydown_after_1008_da94, set_on_lclick_1008_da22, set_on_rclick_1008_da5b, EventTable,
};
use crate::fancy_text::draw_text_resource;
use crate::game::Game;
use crate::game_setup_dialogs::{set_difficulty, set_nation};
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::nation::{
    leader_name, Nation, NationControl, NationText, CONTROL_OFFSET, EUROPEAN_NATION_COUNT,
    GOLD_OFFSET, LEADER_NAME_OFFSET, ONCE_FLAGS_OFFSET,
};
use crate::popup_asking::popup_ask;
use crate::popup_text::{PopupFonts, PopupText};
use crate::port_making::grport_ctor;
use crate::random::rand_range;
use crate::record::{field_position, table_byte_mut, write_table_i32};
use crate::screen_area::{Rect, ScreenBox};
use crate::text::{terminated_text, TERMINATOR};
use crate::window_classes::ReportWindowParts;
use crate::window_making::{
    game_win_ctor_1008_d8ee, game_win_dtor_1008_d965, game_win_init, EventWindowParts,
    GameWindowParts,
};
use crate::window_marks::{SET_DONE_FLAG_1008_B362, SET_DONE_FLAG_1008_B37C};
use crate::window_object::{DialogWindow, GameWindow, WindowMaking};
use crate::window_ref::{is_backdrop, EventWindow, Screen, WindowRef};
use crate::window_system::{
    copy_all_to_screen_1008_db30, msdo_all_tasks_1008_ce3f, show_window_1008_d117,
    win_center_1008_dacd, win_hide_1008_d0bc,
};

const ROUTINE: &str = "get_game_options";

/// What the routine gives once everything is chosen, and when the player cancels a dialog.
const CHOSEN: i16 = 0;
const CANCELLED: i16 = 1;
/// What a dialog that sets a game up, and the popup asking the leader's name, give when
/// answered rather than cancelled.
const ANSWERED: i16 = 0;

/// The level of difficulty and the nations of a game started without the dialogs.
const DIFFICULTY_WITHOUT_DIALOGS: u8 = 2;
const FIRST_NATION: i16 = 0;
const LAST_NATION: i16 = 3;
const DISCOVERER: u8 = 0;
/// The bit of the game's flags the easiest level of difficulty sets.
const DISCOVERER_FLAG: i16 = 0x80;

const ENGLAND: i16 = 0;
/// The nation the nations' dialog may give past the four powers, which is played as
/// England.
const PAST_THE_POWERS: i16 = 4;
const NATION_NAMES: [&[u8]; EUROPEAN_NATION_COUNT as usize] =
    [b"ENGLAND", b"FRANCE", b"SPAIN", b"NETHERLANDS"];

const WINDOW_LOOK: WindowMaking = WindowMaking {
    title: b"",
    style: 0x801,
    place: ScreenBox {
        x: 0,
        y: 0,
        width: 0x280,
        height: 0x1e0,
    },
};

/// The colours the pages are written in: yellow and green.
const YELLOW_ENTRY: i16 = 0xf;
const GREEN_ENTRY: i16 = 0xe;
const FULL: u8 = 0xff;
const NONE: u8 = 0;

const PICTURE: i16 = 0xca;
const PICTURE_FIRST_COLOR: i16 = 0x10;
const PICTURE_COLOR_COUNT: i16 = 0x18;

const ASKING_THE_LEADER: &[u8] = b"LEADERNAME";
const LONGEST_LEADER_NAME: i16 = 0x17;

const OUTER_FRAME_MARGIN: i16 = 10;
const OUTER_FRAME_DEPTH: i16 = 2;
const INNER_FRAME_DEPTH: i16 = -2;
const FRAME_LIGHT: i16 = 7;
const INNER_FRAME_INSET_ACROSS: i16 = 10;
const INNER_FRAME_INSET_DOWN: i16 = 0x14;
const INNER_FRAME_TOP_DROP: i16 = 10;
const HEADING_COLOR: u8 = 0xc;
const HEADING_Y: i16 = 0x1c;
const HEADING_ALIGNMENT: i16 = 0;
const TEXT_TOP: i16 = 0x50;
const TEXT_RIGHT_MARGIN: i16 = 0x32;
const TEXT_BOTTOM_MARGIN: i16 = 0x3c;

const NAME_ONCE_FLAGS_CLEARED: u8 = 0;
const NO_GOLD: i32 = 0;

/// The two pages that introduce the nation: the text each is named by before the nation's
/// number and its letter, and the left edge of its text.
#[derive(Clone, Copy)]
struct Page {
    letter: u8,
    text_left: i16,
}

const FIRST_PAGE: Page = Page {
    letter: b'A',
    text_left: 0x3c,
};
const SECOND_PAGE: Page = Page {
    letter: b'B',
    text_left: 0x5a,
};
const PAGE_TEXT_NAME: &[u8] = b"NATION";

/// The original's `get_game_options`: asks the level of difficulty and the nation, or, in
/// the debugging mode, takes the third level and a nation at random; asks the leader's name
/// and shows the two pages that introduce the nation; then has the computer play every
/// European power, with no gold, but the player's. Gives nought once everything is chosen
/// and one where the player cancels a dialog, which leaves the powers as they were.
///
/// Panics where the nations' dialog gives a nation the original would make human outside
/// the four powers' records.
pub fn get_game_options(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) -> i16 {
    let mut window = new_window();
    let mut unused_port = Port::default();
    grport_ctor(&mut unused_port);
    let answer = choose_the_options(game, host, controls, report, fonts, &mut window);
    host.dispose_port(&mut unused_port);
    game_win_dtor_1008_d965(host, &mut window);
    answer
}

fn choose_the_options(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
    window: &mut GameWindowParts,
) -> i16 {
    let is_asked = game.debug_mode == 0;
    if is_asked {
        if set_difficulty(game, host, controls) != ANSWERED {
            return CANCELLED;
        }
    } else {
        game.header.set_difficulty(DIFFICULTY_WITHOUT_DIALOGS);
    }
    if game.header.difficulty() == DISCOVERER {
        let flags = game.header.game_flags() | DISCOVERER_FLAG;
        game.header.set_game_flags(flags);
    }
    if is_asked {
        if set_nation(game, host, controls) != ANSWERED {
            return CANCELLED;
        }
    } else {
        let nation = rand_range(&mut game.random, FIRST_NATION, LAST_NATION);
        game.header.set_player_nation(nation);
    }
    let chosen_nation = game.header.player_nation();
    if chosen_nation > LAST_NATION {
        game.header.set_player_nation(ENGLAND);
    }
    if is_asked && introduce_the_nation(game, host, controls, report, fonts, window) != ANSWERED {
        return CANCELLED;
    }
    hand_the_powers_to_the_computer(game);
    let human_nation = if chosen_nation == PAST_THE_POWERS {
        game.header.set_player_nation(ENGLAND);
        ENGLAND
    } else {
        chosen_nation
    };
    set_control(game, human_nation, NationControl::HUMAN);
    CHOSEN
}

/// Asks the leader's name and shows the two pages, each until a click or a key sends it
/// away. Gives what the popup asking the name gives.
fn introduce_the_nation(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
    window: &mut GameWindowParts,
) -> i16 {
    host.set_game_palette_color(YELLOW_ENTRY, FULL, FULL, NONE);
    host.set_game_palette_color(GREEN_ENTRY, NONE, FULL, NONE);
    game.is_dialog_done = false;
    open_window(game, host, window);
    load_picture(host, &mut window.port);
    let answer = ask_the_leaders_name(game, host, controls, report, fonts);
    if answer != ANSWERED {
        return answer;
    }
    show_page(game, host, controls, window, FIRST_PAGE);
    win_hide_1008_d0bc(host, &window.screen);
    msdo_all_tasks_1008_ce3f(host);
    load_picture(host, &mut window.port);
    game.is_dialog_done = false;
    show_page(game, host, controls, window, SECOND_PAGE);
    msdo_all_tasks_1008_ce3f(host);
    ANSWERED
}

fn new_window() -> GameWindowParts {
    let mut window = GameWindowParts {
        port: Port::default(),
        screen: Screen::default(),
        table: EventTable::EMPTY,
        events: EventWindow::default(),
        dialog: DialogWindow::default(),
        game: GameWindow::default(),
    };
    game_win_ctor_1008_d8ee(&mut window);
    window
}

/// Opens the window over the backdrop, which a click or a key then also sends away, or
/// over the main window.
fn open_window(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing),
    window: &mut GameWindowParts,
) {
    let is_over_backdrop = is_backdrop(game) != WindowRef::NONE;
    let owner = if is_over_backdrop {
        open_backdrop(game).screen
    } else {
        game.main_window
    };
    let colors = game.game_palette;
    game_win_init(
        host,
        window,
        WindowRef::ON_THE_STACK,
        &WINDOW_LOOK,
        GAME_PALETTE_AT,
        &colors,
        &owner,
    );
    if is_over_backdrop {
        send_away_on_click_or_key(&mut open_backdrop(game).table);
    }
    send_away_on_click_or_key(&mut window.table);
}

fn open_backdrop(game: &mut Game) -> &mut EventWindowParts {
    game.backdrop
        .as_mut()
        .unwrap_or_else(|| panic!("{ROUTINE} opens its window over a backdrop that is not open"))
}

fn send_away_on_click_or_key(table: &mut EventTable) {
    set_on_lclick_1008_da22(table, SET_DONE_FLAG_1008_B362);
    set_on_rclick_1008_da5b(table, SET_DONE_FLAG_1008_B362);
    set_on_keydown_after_1008_da94(table, SET_DONE_FLAG_1008_B37C);
}

fn load_picture(host: &mut impl Drawing, port: &mut Port) {
    host.load_picture(
        port,
        PICTURE,
        PICTURE_FIRST_COLOR,
        PICTURE_COLOR_COUNT,
        GAME_PALETTE_AT,
    );
}

/// Asks the leader's name, offering the one the player's nation has, and keeps the name
/// given as the nation's. Gives what the popup gives.
fn ask_the_leaders_name(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) -> i16 {
    let nation = game.header.player_nation();
    let offered_name = leader_name(&game.nation_texts, nation, ROUTINE);
    let text = PopupText {
        name: ASKING_THE_LEADER,
        chosen: LONGEST_LEADER_NAME,
        typed: Some(&offered_name),
    };
    let answer = popup_ask(game, host, controls, report, text, fonts);
    if answer != ANSWERED {
        return answer;
    }
    let given_name = terminated_text(&game.message_arguments.names, 0, ROUTINE).to_vec();
    set_leader_name(game, nation, &given_name);
    ANSWERED
}

/// Copies the name over the nation's leader's, with the zero byte that ends it, as the
/// original's copy does: on into the records after the nation's where it is long.
fn set_leader_name(game: &mut Game, nation: i16, name: &[u8]) {
    let start = field_position::<NationText>(nation, LEADER_NAME_OFFSET);
    for (position, &letter) in (start..).zip(name.iter().chain([&TERMINATOR])) {
        *table_byte_mut(&mut game.nation_texts, position, ROUTINE) = letter;
    }
}

/// Frames the window, writes the nation's name at its top and the page's text inside the
/// frame, and shows the window until a click or a key sends it away.
fn show_page(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + Resources),
    controls: &Controls,
    window: &GameWindowParts,
    page: Page,
) {
    let nation = game.header.player_nation();
    set_wrap_font(game, SMALL_FONT_AT);
    let width = port_width_1008_daf2(&window.port);
    let height = port_height_1008_db11(&window.port);
    let dark = i16::from(game.draw_color);
    let mut frame = Rect {
        left: OUTER_FRAME_MARGIN,
        top: OUTER_FRAME_MARGIN,
        right: width.wrapping_sub(OUTER_FRAME_MARGIN),
        bottom: height.wrapping_sub(OUTER_FRAME_MARGIN),
    };
    host.frame_info_rect(&window.port, &frame, OUTER_FRAME_DEPTH, FRAME_LIGHT, dark);
    frame = inset(&frame, INNER_FRAME_INSET_ACROSS, INNER_FRAME_INSET_DOWN);
    frame.top = frame.top.wrapping_add(INNER_FRAME_TOP_DROP);
    host.frame_info_rect(&window.port, &frame, INNER_FRAME_DEPTH, FRAME_LIGHT, dark);
    host.set_text_color(HEADING_COLOR);
    host.draw_text(
        &window.port,
        &game.fonts.report,
        nation_name(nation),
        width / 2,
        HEADING_Y,
        HEADING_ALIGNMENT,
    );
    let text_area = Rect {
        left: page.text_left,
        top: TEXT_TOP,
        right: width.wrapping_sub(TEXT_RIGHT_MARGIN),
        bottom: height.wrapping_sub(TEXT_BOTTOM_MARGIN),
    };
    draw_text_resource(
        game,
        host,
        &window.port,
        &page_text_name(nation, page),
        &text_area,
    );
    copy_all_to_screen_1008_db30(host, &window.port, &window.screen);
    win_center_1008_dacd(host, &window.screen);
    show_window_1008_d117(host, controls, &window.screen, &window.dialog);
    msdo_all_tasks_1008_ce3f(host);
    while !game.is_dialog_done {
        host.do_dialog_task(game, &window.table);
    }
}

fn inset(area: &Rect, across: i16, down: i16) -> Rect {
    Rect {
        left: area.left.wrapping_add(across),
        top: area.top.wrapping_add(down),
        right: area.right.wrapping_sub(across),
        bottom: area.bottom.wrapping_sub(down),
    }
}

fn nation_name(nation: i16) -> &'static [u8] {
    usize::try_from(nation)
        .ok()
        .and_then(|index| NATION_NAMES.get(index))
        .unwrap_or_else(|| panic!("{ROUTINE} has no name for nation {nation}"))
}

/// The page's text's name: NATION, then the digit that counts up from nought by the
/// nation, then the page's letter.
fn page_text_name(nation: i16, page: Page) -> Vec<u8> {
    let mut name = PAGE_TEXT_NAME.to_vec();
    name.push(b'0'.wrapping_add(nation as u8));
    name.push(page.letter);
    name
}

fn hand_the_powers_to_the_computer(game: &mut Game) {
    for nation in 0..i16::from(EUROPEAN_NATION_COUNT) {
        set_control(game, nation, NationControl::COMPUTER);
        let gold = field_position::<Nation>(nation, GOLD_OFFSET);
        write_table_i32(&mut game.nations, gold, NO_GOLD, ROUTINE);
        let once_flags = field_position::<NationText>(nation, ONCE_FLAGS_OFFSET);
        *table_byte_mut(&mut game.nation_texts, once_flags, ROUTINE) = NAME_ONCE_FLAGS_CLEARED;
    }
}

fn set_control(game: &mut Game, nation: i16, control: NationControl) {
    let position = field_position::<NationText>(nation, CONTROL_OFFSET);
    *table_byte_mut(&mut game.nation_texts, position, ROUTINE) = control.0 as u8;
}

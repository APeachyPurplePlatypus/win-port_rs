//! The signing of the Declaration of Independence: the player's leader's name written across
//! the document letter by letter, each letter drawn in ten frames.

use crate::control_chain::Controls;
use crate::desktop_backdrop::GAME_PALETTE_AT;
use crate::drawing::{Port, Sprite};
use crate::event_table::EventTable;
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::nation::NATION_TEXT_RECORD_BYTES;
use crate::record::table_byte;
use crate::screen_area::rect_width_1038_87fa;
use crate::super_window::{super_win_execute, super_win_go_away, super_win_init};
use crate::window_classes::{
    super_win_ctor_1038_879e, super_win_dtor, SuperWindowParts, GAME_COLOR_BYTES,
};
use crate::window_making::GameWindowParts;
use crate::window_object::{DialogWindow, GameWindow};
use crate::window_ref::{EventWindow, Screen, WindowRef};
use crate::window_system::{
    copy_all_to_screen_1038_8819, copy_rect_to_screen_1038_888e, msdo_all_tasks_1038_887b,
    mswait_ticks_1038_8927, show_window_1038_885c, win_center_1038_8837,
};

const ROUTINE: &str = "declaration_of_independence";

const PICTURE_SLOTS: usize = 800;
const FRAMES_PER_LETTER: usize = 10;
const LAST_FRAME: usize = FRAMES_PER_LETTER - 1;
const NAME_BUFFER_BYTES: usize = 0x50;

const SPACE_PICTURE: i16 = 0x1b61;
const FIRST_CAPITAL_PICTURE: i16 = 0x1388;
const FIRST_SMALL_LETTER_PICTURE: i16 = 0x1770;
const LINE_CUT_PICTURE: i16 = 0x1b58;

const LINE_START_ACROSS: i16 = 0x104;
const LINE_START_DOWN: i16 = 0x159;
const LAST_LETTER_EDGE: i16 = 0x1f4;
const LINE_END: i16 = 0x200;
const RISE_PER_LETTER: i16 = 4;
const TICKS_PER_FRAME: i16 = 1;

const DOCUMENT_PICTURE: i16 = 0x136;
const DOCUMENT_FIRST_COLOR: i16 = 10;
const DOCUMENT_COLOR_COUNT: i16 = 0xdc;

/// The character the original's class table treats as the end of the input, the last
/// byte read as a signed character that the table holds a class for.
const END_OF_INPUT: i8 = -1;

/// The original's `declaration_of_independence`: shows the Declaration of Independence and
/// writes the player's leader's name across it, a letter at a time, rising as it goes, then
/// waits until the window is sent away.
///
/// Panics where the name runs out of the leader names' table, is longer than the
/// original's buffer holds, or has a character from 0x80 to 0xfe, whose class the original
/// reads from before its class table.
pub fn declaration_of_independence(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing),
    controls: &Controls,
) {
    let mut window = new_window();
    let name = leader_name_of_the_player(game);
    let mut pictures = vec![Sprite::EMPTY; PICTURE_SLOTS];
    let places = load_letter_pictures(host, &name, &mut pictures);
    super_win_init(game, host, &mut window, WindowRef::ON_THE_STACK);
    show_the_document(host, controls, &mut window.window);
    sign_the_name(
        host,
        &window.window,
        &pictures[..places * FRAMES_PER_LETTER],
    );
    super_win_execute(game, host, controls, &mut window);
    super_win_go_away(host, &mut window);
    // BUG(1995) B91: the array of pictures is released as one picture.
    host.dispose_sprite(&mut pictures[0]);
    super_win_dtor(host, game, &mut window);
}

fn new_window() -> SuperWindowParts {
    let mut window = SuperWindowParts {
        window: GameWindowParts {
            port: Port::default(),
            screen: Screen::default(),
            table: EventTable::EMPTY,
            events: EventWindow::default(),
            dialog: DialogWindow::default(),
            game: GameWindow::default(),
        },
        backdrop_screen: Screen::default(),
        backdrop_table: EventTable::EMPTY,
        backdrop_events: EventWindow::default(),
        saved_colors: [0; GAME_COLOR_BYTES],
    };
    super_win_ctor_1038_879e(&mut window);
    window
}

/// The leader's name, read from the player's record of the leader names' table up to its
/// terminator, which may lie in the records after it.
fn leader_name_of_the_player(game: &Game) -> Vec<u8> {
    let record_bytes = NATION_TEXT_RECORD_BYTES as i32;
    let start = i32::from(game.header.player_nation()) * record_bytes;
    let name: Vec<u8> = (start..)
        .map(|position| table_byte(&game.nation_texts, position, ROUTINE))
        .take_while(|&byte| byte != 0)
        .collect();
    assert!(
        name.len() < NAME_BUFFER_BYTES,
        "{ROUTINE} copies a name of {} bytes and its terminator into a buffer of {NAME_BUFFER_BYTES}",
        name.len()
    );
    name
}

/// Loads each letter's frames into its place among the pictures, and gives how many places
/// the name takes. A letter that would start past the last letter's edge is left without
/// pictures, and where the line has reached its end, the mark that cuts it takes the next
/// place and the rest of the name is left out.
fn load_letter_pictures(host: &mut impl Drawing, name: &[u8], pictures: &mut [Sprite]) -> usize {
    host.init_sprite(&mut pictures[0], SPACE_PICTURE);
    let space_width = rect_width_1038_87fa(&pictures[0].bounds);
    let mut across = LINE_START_ACROSS;
    let mut places = 0;
    for &character in name {
        let first_frame = first_frame_of_letter(character);
        let fits = across.wrapping_add(space_width) < LAST_LETTER_EDGE;
        // BUG(1995) B92: a character that is not a letter takes a place and moves the line
        // on by nothing.
        if let (Some(first_frame), true) = (first_frame, fits) {
            load_frames(host, pictures, places, first_frame);
            let last_frame = &pictures[places * FRAMES_PER_LETTER + LAST_FRAME];
            across = across.wrapping_add(rect_width_1038_87fa(&last_frame.bounds));
        }
        places += 1;
        if across.wrapping_add(space_width) >= LINE_END {
            load_frames(host, pictures, places, LINE_CUT_PICTURE);
            return places + 1;
        }
    }
    places
}

/// The picture of the first frame of a letter's drawing, or none for a character that is
/// not a letter.
fn first_frame_of_letter(character: u8) -> Option<i16> {
    let as_read = character as i8;
    assert!(
        as_read >= END_OF_INPUT,
        "{ROUTINE} reads the class of character {character:#04x} from before the class table"
    );
    let frames_per_letter = FRAMES_PER_LETTER as i16;
    if character.is_ascii_uppercase() {
        let letter = i16::from(character - b'A');
        return Some(FIRST_CAPITAL_PICTURE + letter * frames_per_letter);
    }
    if character.is_ascii_lowercase() {
        let letter = i16::from(character - b'a');
        return Some(FIRST_SMALL_LETTER_PICTURE + letter * frames_per_letter);
    }
    None
}

/// Loads the ten frames that start at `first_frame` into the letter place `place`.
fn load_frames(host: &mut impl Drawing, pictures: &mut [Sprite], place: usize, first_frame: i16) {
    for frame in 0..FRAMES_PER_LETTER {
        let slot = place * FRAMES_PER_LETTER + frame;
        host.init_sprite(&mut pictures[slot], first_frame + frame as i16);
    }
}

fn show_the_document(
    host: &mut (impl WindowSystem + Drawing),
    controls: &Controls,
    shown: &mut GameWindowParts,
) {
    host.load_picture(
        &mut shown.port,
        DOCUMENT_PICTURE,
        DOCUMENT_FIRST_COLOR,
        DOCUMENT_COLOR_COUNT,
        GAME_PALETTE_AT,
    );
    copy_all_to_screen_1038_8819(host, &shown.port, &shown.screen);
    win_center_1038_8837(host, &shown.screen);
    show_window_1038_885c(host, controls, &shown.screen, &shown.dialog);
    msdo_all_tasks_1038_887b(host);
}

/// Draws each letter's frames in turn, a tick apart, the line rising as it goes across by
/// the width of each letter's last frame.
fn sign_the_name(
    host: &mut (impl WindowSystem + Drawing),
    shown: &GameWindowParts,
    pictures: &[Sprite],
) {
    let mut across = LINE_START_ACROSS;
    let mut down = LINE_START_DOWN;
    for frames in pictures.chunks(FRAMES_PER_LETTER) {
        for frame in frames {
            let drawn = host.draw_sprite(frame, &shown.port, across, down);
            copy_rect_to_screen_1038_888e(host, &shown.port, &shown.screen, Some(&drawn));
            mswait_ticks_1038_8927(host, TICKS_PER_FRAME);
        }
        down = down.wrapping_sub(RISE_PER_LETTER);
        across = across.wrapping_add(rect_width_1038_87fa(&frames[LAST_FRAME].bounds));
    }
}

//! The messages written on the colony screen and on Europe's screen, and the parts of
//! their pictures they show, are as in the original.
//!
//! The stored texts are the same for every case, as the oracle's group makes them: text
//! number n is two letters, a capital that goes round the alphabet with n and a small one
//! that counts the rounds.

use colonization_rules::child_window::{OwnMessage, OWN_MESSAGE_BYTES};
use colonization_rules::current::{set_colony, set_europe};
use colonization_rules::drawing::{Font, Port, Sprite};
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::game::Game;
use colonization_rules::heap::Heap;
use colonization_rules::host::Drawing;
use colonization_rules::row_wipe::WipePass;
use colonization_rules::screen_area::Rect;
use colonization_rules::screen_windows::{
    colony_win_colony_message, colony_win_update_colony, europe_win_europe_clear_big,
    europe_win_europe_message, europe_win_update_europe, ColonyWindow, EuropeWindow, ScreenPicture,
};
use colonization_rules::text::TextPool;
use colonization_rules::window_ref::{ColorTable, Screen, WindowRef};
use original_check::assert_matches_original;

const TEXT_COUNT: i16 = 64;
const LETTER_COUNT: i16 = 26;
/// Matches `oracle/groups/screen_windows.c`.
const COLONY_CURRENT_BEFORE: i16 = 1;
const NATION_CURRENT_BEFORE: i16 = 2;
const HEADER_COLONY_COUNT_OFFSET: usize = 30;

fn game_with_stored_texts() -> Game {
    let mut game = Game::blank();
    let bytes = (0..TEXT_COUNT)
        .flat_map(|number| {
            [
                b'A' + (number % LETTER_COUNT) as u8,
                b'a' + (number / LETTER_COUNT) as u8,
                0,
            ]
        })
        .collect();
    game.text_pool = TextPool {
        heap: Heap::locked_over(bytes),
        count: TEXT_COUNT,
        ..TextPool::empty()
    };
    game
}

fn own_message(text: &[u8]) -> OwnMessage {
    let mut message = OwnMessage {
        text: std::array::from_fn(|position| 0x80 | position as u8),
        is_active: true,
        kind: 0,
    };
    message.text[..text.len()].copy_from_slice(text);
    message.text[text.len()] = 0;
    message
}

/// Adds a word to the message of a screen that shows what it is told.
type WordRoutine = fn(&mut Game, i16, &mut OwnMessage, i16);

const WORD_ROUTINES: [(&str, WordRoutine); 2] = [
    ("ColonyWin_ColonyMessage", |game, colony, message, word| {
        colony_win_colony_message(game, &ColonyWindow { colony, panel: 0 }, message, word)
    }),
    ("EuropeWin_EuropeMessage", |game, nation, message, word| {
        europe_win_europe_message(game, &EuropeWindow { nation }, message, word)
    }),
];

/// An empty message and one with words on it; a screen that shows the first colony or
/// power, a later one, one past the colonies there are and nothing; the first word, one
/// in the middle and the last; with two colonies and four.
///
/// Left out: words outside the table of words, which the port refuses, as the tests after
/// this one show.
#[test]
fn the_screens_messages_match_the_original() {
    const MESSAGES: [&[u8]; 2] = [b"", b"Two words "];
    const SHOWN: [i16; 5] = [0, 1, 3, -1, 9];
    const WORDS: [(i16, i16); 3] = [(0, 7), (9, 40), (18, 63)];
    const OTHER_TEXT_NUMBER: i16 = 30;
    const COLONY_COUNTS: [i16; 2] = [2, 4];

    for (routine, ported_routine) in WORD_ROUTINES {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for text in MESSAGES {
            for shown in SHOWN {
                for (word, text_number) in WORDS {
                    for colony_count in COLONY_COUNTS {
                        let mut message = own_message(text);
                        oracle_input.extend(message.text);
                        for number in [shown, word, text_number, OTHER_TEXT_NUMBER, colony_count] {
                            oracle_input.extend(number.to_le_bytes());
                        }

                        let mut game = game_with_stored_texts();
                        game.colony_message_words.fill(OTHER_TEXT_NUMBER);
                        game.colony_message_words[word as usize] = text_number;
                        game.header.0[HEADER_COLONY_COUNT_OFFSET..HEADER_COLONY_COUNT_OFFSET + 2]
                            .copy_from_slice(&colony_count.to_le_bytes());
                        set_colony(&mut game, COLONY_CURRENT_BEFORE);
                        set_europe(&mut game, NATION_CURRENT_BEFORE);
                        ported_routine(&mut game, shown, &mut message, word);
                        ported_results.extend(message.text);
                        ported_results.extend(game.current.colony_requested.to_le_bytes());
                        ported_results.extend((game.current.colony_record as i16).to_le_bytes());
                        ported_results.extend(game.current.nation.to_le_bytes());
                    }
                }
            }
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

#[test]
#[should_panic(expected = "ColonyWin_ColonyMessage reads word 19 of a table of 19")]
fn a_colony_screen_word_past_the_table_is_refused() {
    let mut game = game_with_stored_texts();
    let mut message = own_message(b"");
    colony_win_colony_message(
        &mut game,
        &ColonyWindow {
            colony: 0,
            panel: 0,
        },
        &mut message,
        19,
    );
}

#[test]
#[should_panic(expected = "EuropeWin_EuropeMessage reads word -1 of a table of 19")]
fn a_europe_screen_word_before_the_table_is_refused() {
    let mut game = game_with_stored_texts();
    let mut message = own_message(b"");
    europe_win_europe_message(&mut game, &EuropeWindow { nation: 0 }, &mut message, -1);
}

#[test]
fn the_message_bytes_match_the_group() {
    assert_eq!(OWN_MESSAGE_BYTES, 0xa0);
}

/// Notes each copy from one port to another as the oracle's group writes it: the surface
/// copied from, the one copied onto, and the two areas.
#[derive(Default)]
struct NotedCopies {
    bytes: Vec<u8>,
    calls_made: i16,
}

fn area_bytes(area: &Rect) -> impl Iterator<Item = u8> {
    [area.left, area.top, area.right, area.bottom]
        .into_iter()
        .flat_map(i16::to_le_bytes)
}

impl Drawing for NotedCopies {
    fn set_clip(&mut self, _: &Port, _: &Rect) {
        panic!("no routine checked here clips a drawing port");
    }

    fn reset_clip(&mut self, _: &Port) {
        panic!("no routine checked here clips a drawing port");
    }

    fn fill_game_palette(&mut self, _: i16, _: i16, _: &[u8]) {
        panic!("no routine checked here sets the palette");
    }

    fn copy_palette_colors(&mut self, _: &ColorTable, _: i16, _: i16, _: &mut [u8]) {
        panic!("no routine checked here copies the palette");
    }

    fn set_game_palette_color(&mut self, _: i16, _: u8, _: u8, _: u8) {
        panic!("no routine checked here sets a colour of the palette");
    }

    fn open_curtain(
        &mut self,
        _: WindowRef,
        _: WindowRef,
        _: WindowRef,
        _: &Rect,
        _: (i16, i16),
        _: i16,
    ) {
        panic!("no routine checked here opens a curtain");
    }

    fn init_port(&mut self, _: &mut Port, _: Option<&Rect>) -> i16 {
        panic!("no routine checked here makes a drawing port anew");
    }

    fn lock_port(&mut self, _: &mut Port) {
        panic!("no routine checked here locks a drawing port's surface");
    }

    fn unlock_port(&mut self, _: &mut Port) {
        panic!("no routine checked here unlocks a drawing port's surface");
    }

    fn init_port_sized(&mut self, _: &mut Port, _: i16, _: i16) -> i16 {
        panic!("no routine checked here makes a drawing port anew");
    }

    fn load_picture(&mut self, _: &mut Port, _: i16, _: i16, _: i16, _: FarPointer) -> i16 {
        panic!("no routine checked here loads a picture");
    }

    fn sync_port_colors(&mut self, _: &mut Port, _: FarPointer) {
        panic!("no routine checked here has a drawing port take colours");
    }

    fn dispose_port(&mut self, _: &mut Port) {
        panic!("no routine checked here lets go of a drawing port");
    }

    fn extract_sprite(&mut self, _: &mut Sprite, _: &Port, _: u8, _: i16, _: i16, _: i16, _: i16) {
        panic!("no routine checked here cuts a picture out of a drawing port");
    }

    fn sprite_scale(&mut self) -> (i16, i16) {
        panic!("no routine checked here asks the scale pictures are drawn at");
    }

    fn fill_port(&mut self, _: &Port, _: i16) {
        panic!("no routine checked here fills a whole drawing port");
    }

    fn copy_sprite_onto(&mut self, _: &Sprite, _: &mut Sprite) {
        panic!("no routine checked here puts one picture over another");
    }

    fn copy_sprite_onto_at(&mut self, _: &Sprite, _: &mut Sprite, _: i16, _: i16) {
        panic!("no routine checked here puts one picture over another");
    }

    fn init_sprite(&mut self, _: &mut Sprite, _: i16) {
        panic!("no routine checked here loads a picture");
    }

    fn load_game_palette(&mut self, _: i16) {
        panic!("no routine checked here loads the game's palette");
    }

    fn init_sprite_sized(&mut self, _: &mut Sprite, _: i16, _: i16, _: u8) {
        panic!("no routine checked here makes a picture of its own");
    }

    fn dispose_sprite(&mut self, _: &mut Sprite) {
        panic!("no routine checked here makes a picture of its own");
    }

    fn change_sprite_color(&mut self, _: &mut Sprite, _: u8, _: u8) {
        panic!("no routine checked here changes a picture's colours");
    }

    fn set_hot_spot(&mut self, _: &mut Sprite, _: i16, _: i16) {
        panic!("no routine checked here sets a picture's hot spot");
    }

    fn clip(&mut self, _: &Port) -> Rect {
        panic!("no routine checked here asks a drawing port's clip");
    }

    fn make_palette(&mut self) -> u16 {
        panic!("no routine checked here makes a palette");
    }

    fn delete_palette(&mut self, _: u16) {
        panic!("no routine checked here lets go of a palette");
    }

    fn hot_spot(&mut self, _: &Sprite) -> (i16, i16) {
        panic!("no routine checked here asks a picture's hot spot");
    }

    fn wipe_rows_pass(&mut self, _: &WipePass) {
        panic!("no routine checked here wipes rows onto a port");
    }

    fn copy_to_screen(&mut self, _: &Port, _: &Screen, _: &Rect, _: &Rect) {
        panic!("no routine checked here copies onto a window");
    }

    fn copy_to_port(&mut self, from: &Port, onto: &Port, source: &Rect, destination: &Rect) {
        self.bytes.extend(from.window.0.to_le_bytes());
        self.bytes.extend(onto.window.0.to_le_bytes());
        self.bytes.extend(area_bytes(source));
        self.bytes.extend(area_bytes(destination));
        self.calls_made += 1;
    }

    fn set_text_color(&mut self, _: u8) {
        panic!("no routine checked here sets the colour of text");
    }

    fn draw_text(&mut self, _: &Port, _: &Font, _: &[u8], _: i16, _: i16, _: i16) {
        panic!("no routine checked here writes text");
    }

    fn fill_area(&mut self, _: &Port, _: &Rect, _: i16) {
        panic!("no routine checked here fills an area");
    }

    fn draw_line(&mut self, _: &Port, _: &Rect) {
        panic!("no routine checked here draws a line");
    }

    fn set_pixel(&mut self, _: &Port, _: i16, _: i16, _: i16) {
        panic!("no routine checked here sets a dot");
    }

    fn color_at(&mut self, _: &Port, _: i16, _: i16) -> u8 {
        panic!("no routine checked here reads a dot");
    }

    fn draw_sprite(&mut self, _: &Sprite, _: &Port, _: i16, _: i16) -> Rect {
        panic!("no routine checked here draws a picture");
    }

    fn draw_sprite_shape(&mut self, _: &Sprite, _: &Port, _: i16, _: i16, _: u8) -> Rect {
        panic!("no routine checked here draws a picture's shape");
    }

    fn frame_info_rect(&mut self, _: &Port, _: &Rect, _: i16, _: i16, _: i16) {
        panic!("no routine checked here draws a raised edge");
    }

    fn draw_rect(&mut self, _: &Port, _: &Rect) {
        panic!("no routine checked here draws an outline");
    }

    fn draw_raised_rect(&mut self, _: &Port, _: &Rect) {
        panic!("no routine checked here draws a raised outline");
    }

    fn draw_inset_rect(&mut self, _: &Port, _: &Rect) {
        panic!("no routine checked here draws a sunken outline");
    }

    fn set_sprite_scale(&mut self, _: i16, _: i16) {
        panic!("no routine checked here changes the size pictures are drawn at");
    }
}

/// Shows a part of a screen's picture.
type PictureRoutine = fn(&mut NotedCopies, &ScreenPicture, i16, i16, i16, i16);

const PICTURE_ROUTINES: [(&str, PictureRoutine); 2] = [
    (
        "ColonyWin_UpdateColony",
        |drawing, screen, x, y, width, height| {
            colony_win_update_colony(drawing, screen, x, y, width, height)
        },
    ),
    (
        "EuropeWin_UpdateEurope",
        |drawing, screen, x, y, width, height| {
            europe_win_update_europe(drawing, screen, x, y, width, height)
        },
    ),
];

/// A picture shown at the window's corner, inside it and above and left of it; parts at
/// the picture's corner, inside it and before it, of no size, of some size and of a
/// negative size. Each of the four numbers of a part and of where the picture is shown
/// differs from the others, so a number put in the wrong place shows.
///
/// Left out: parts and places whose sums leave 16 bits, where the oracle's wider
/// arithmetic is cut down to 16 bits only when the area is stored; the port wraps them.
#[test]
fn the_parts_of_the_pictures_shown_match_the_original() {
    const SHOWN_AT: [[i16; 4]; 3] = [[0, 0, 640, 480], [13, 29, 301, 217], [-7, -19, 100, 90]];
    const PARTS: [[i16; 4]; 5] = [
        [0, 0, 0, 0],
        [0, 0, 32, 48],
        [5, 11, 17, 23],
        [-3, -9, 40, 21],
        [50, 60, -8, -4],
    ];
    const WINDOW_SURFACE: u32 = 0x1234_5678;
    const PICTURE_SURFACE: u32 = 0x0bad_cafe;

    for (routine, ported_routine) in PICTURE_ROUTINES {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for shown_at in SHOWN_AT {
            for part in PARTS {
                oracle_input.extend(shown_at.into_iter().flat_map(i16::to_le_bytes));
                oracle_input.extend(WINDOW_SURFACE.to_le_bytes());
                oracle_input.extend(PICTURE_SURFACE.to_le_bytes());
                oracle_input.extend(part.into_iter().flat_map(i16::to_le_bytes));

                let window_port = Port {
                    window: WindowRef(WINDOW_SURFACE),
                    ..Port::default()
                };
                let picture = Port {
                    window: WindowRef(PICTURE_SURFACE),
                    ..Port::default()
                };
                let [left, top, right, bottom] = shown_at;
                let screen = ScreenPicture {
                    window_port: &window_port,
                    picture: &picture,
                    shown_at: &Rect {
                        left,
                        top,
                        right,
                        bottom,
                    },
                };
                let mut copies = NotedCopies::default();
                let [x, y, width, height] = part;
                ported_routine(&mut copies, &screen, x, y, width, height);
                ported_results.extend(&copies.bytes);
                ported_results.extend(copies.calls_made.to_le_bytes());
            }
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

/// A picture shown at the window's corner, inside it and above and left of it, each of
/// the four numbers differing from the others; each power, none and a number that is no
/// power's.
#[test]
fn europe_win_europe_clear_big_matches_the_original() {
    const SHOWN_AT: [[i16; 4]; 3] = [[0, 0, 640, 480], [13, 29, 301, 217], [-7, -19, 100, 90]];
    const NATIONS: [i16; 6] = [0, 1, 2, 3, -1, 9];
    const WINDOW_SURFACE: u32 = 0x1234_5678;
    const PICTURE_SURFACE: u32 = 0x0bad_cafe;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for shown_at in SHOWN_AT {
        for nation in NATIONS {
            oracle_input.extend(shown_at.into_iter().flat_map(i16::to_le_bytes));
            oracle_input.extend(nation.to_le_bytes());
            oracle_input.extend(WINDOW_SURFACE.to_le_bytes());
            oracle_input.extend(PICTURE_SURFACE.to_le_bytes());

            let window_port = Port {
                window: WindowRef(WINDOW_SURFACE),
                ..Port::default()
            };
            let picture = Port {
                window: WindowRef(PICTURE_SURFACE),
                ..Port::default()
            };
            let [left, top, right, bottom] = shown_at;
            let screen = ScreenPicture {
                window_port: &window_port,
                picture: &picture,
                shown_at: &Rect {
                    left,
                    top,
                    right,
                    bottom,
                },
            };
            let mut game = Game::blank();
            set_europe(&mut game, NATION_CURRENT_BEFORE);
            let mut copies = NotedCopies::default();
            europe_win_europe_clear_big(&mut game, &mut copies, &EuropeWindow { nation }, &screen);
            ported_results.extend(&copies.bytes);
            ported_results.extend(copies.calls_made.to_le_bytes());
            ported_results.extend(game.current.nation.to_le_bytes());
        }
    }
    assert_matches_original("EuropeWin_EuropeClearBig", &oracle_input, &ported_results);
}

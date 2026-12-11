//! Showing a woodcut: a picture over the whole screen that marks a moment of the game, with
//! its caption written in letters cut from wood on a bar beneath it.

use crate::control_chain::Controls;
use crate::desktop_backdrop::GAME_PALETTE_AT;
use crate::drawing::{sprite_width_1060_60c4, Port, Sprite};
use crate::event_table::EventTable;
use crate::game::Game;
use crate::host::{CdPlayer, Drawing, Resources, SoundPlayer, TickClock, WindowSystem};
use crate::music::{force_mood, force_music, new_mood, plays_only_event_music};
use crate::port_making::grport_ctor;
use crate::row_wipe::{do_fizzle, Wipe};
use crate::screen_area::Rect;
use crate::super_window::{super_win_execute, super_win_go_away, super_win_init};
use crate::text::text_close;
use crate::text_reader::{text_get, text_open, READER_BUFFER_BYTES};
use crate::window_classes::{
    super_win_ctor_1060_6068, super_win_dtor, SuperWindowParts, GAME_COLOR_BYTES,
};
use crate::window_making::GameWindowParts;
use crate::window_object::{DialogWindow, GameWindow};
use crate::window_ref::{EventWindow, Screen, WindowRef};
use crate::window_system::{
    copy_all_to_screen_1060_610c, msdo_all_tasks_1060_6149, show_window_1060_612a,
    win_center_1060_60e7,
};
use crate::woodcut::{woodcut_get, woodcut_set};

/// Where the port keeps the woodcut's window object, which the original keeps on its stack:
/// a segment far above those of the original's own data.
pub const WOODCUT_WINDOW: WindowRef = WindowRef(0x8200_0000);

const WOODCUT_TEXT: &[u8] = b"WOODCUT";
/// The bytes the original copies a caption into, its ending zero byte among them.
const CAPTION_BYTES: usize = 0x50;
const END_OF_CAPTION: u8 = 0;
const SPACE: u8 = b' ';
const FIRST_LETTER: u8 = b'A';

const LETTER_COUNT: usize = 26;
const FIRST_LETTER_PICTURE: i16 = 500;
const FRAME_PIECE_COUNT: usize = 3;
const FIRST_FRAME_PICTURE: i16 = 530;
const LEFT_PIECE: usize = 0;
const MIDDLE_PIECE: usize = 1;
const RIGHT_PIECE: usize = 2;

/// A picture to load into a drawing port, and which of the game's colours it sets.
struct PictureLoad {
    picture: i16,
    first_color: i16,
    color_count: i16,
}

const FRAME_PICTURE: PictureLoad = PictureLoad {
    picture: 0x519,
    first_color: 0xbb,
    color_count: 0x21,
};
const BACKGROUND_PICTURE: PictureLoad = PictureLoad {
    picture: 0x1c2,
    first_color: 10,
    color_count: 0x27,
};
const FIRST_WOODCUT_PICTURE: i16 = 0x18f;
const WOODCUT_FIRST_COLOR: i16 = 0x31;
const WOODCUT_COLOR_COUNT: i16 = 0x8a;

/// The caption is measured with a space this wide and a gap this wide after each letter,
/// and drawn with a space wider still and no gap.
const MEASURED_SPACE_WIDTH: i16 = 14;
const MEASURED_LETTER_GAP: i16 = 1;
const DRAWN_SPACE_WIDTH: i16 = 20;
/// The bar and the caption are centred on the middle of the screen, across.
const SCREEN_MIDDLE: i16 = 0x140;
const BAR_TOP: i16 = 0x186;
const CAPTION_TOP: i16 = 0x18d;

/// The woodcut comes onto the window over this area, 16 rows at a time.
const WOODCUT_WIPE: Wipe = Wipe {
    area: Rect {
        left: 0x83,
        top: 0x63,
        right: 0x1fb,
        bottom: 0x16c,
    },
    x: 0x83,
    y: 0x63,
    transparent_color: -1,
    rows_at_a_time: 0x10,
};

// A line the reader gives always fits the copy, with its ending.
const _: () = assert!(READER_BUFFER_BYTES <= CAPTION_BYTES);

/// A caption as the original copies it: its letters, then a zero byte.
struct Caption {
    bytes: [u8; CAPTION_BYTES],
    length: usize,
}

impl Caption {
    fn letters(&self) -> &[u8] {
        &self.bytes[..self.length]
    }

    /// The byte at a place of the copy; past the caption's ending, what the copy holds there.
    ///
    /// Panics past the copy, where the original reads its stack.
    fn byte_at(&self, place: usize) -> u8 {
        *self.bytes.get(place).unwrap_or_else(|| {
            panic!("woodcut_show reads byte {place} of a caption copied into {CAPTION_BYTES}")
        })
    }
}

/// The woodcuts, counted from nought, that bring music of their own.
const A_NEW_WORLD: i16 = 0;
const DISCOVERY_OF_THE_NEW_WORLD: i16 = 1;
const BUILDING_A_COLONY: i16 = 2;
const MEETING_THE_NATIVES: i16 = 3;
const THE_AZTEC_EMPIRE: i16 = 4;
const THE_INCA_NATION: i16 = 5;
const DISCOVERY_OF_THE_PACIFIC_OCEAN: i16 = 6;
const CARGO_FROM_THE_NEW_WORLD: i16 = 9;

const NEW_WORLD_MOOD: i16 = 2;
const MEETING_THE_NATIVES_TUNE: i16 = 0x33;
const THE_AZTEC_EMPIRE_TUNE: i16 = 0x35;
const THE_INCA_NATION_TUNE: i16 = 0x36;
const DISCOVERY_OF_THE_PACIFIC_OCEAN_TUNE: i16 = 0x39;

const IS_SHOWN: i16 = 1;

/// The original's `woodcut`: shows the woodcut numbered `index` with its music, once in a
/// game. A woodcut above nought that has been shown is not shown again; one of nought or
/// below is shown every time it is asked for.
///
/// The original returns a number that no caller reads.
pub fn woodcut(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing + Resources + CdPlayer + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &Controls,
    index: i16,
) {
    if index > 0 {
        if woodcut_get(game, index) != 0 {
            return;
        }
        woodcut_set(game, index, IS_SHOWN);
    }
    play_the_music_of_woodcut(game, host, clock, index);
    woodcut_show(game, host, controls, index);
}

fn play_the_music_of_woodcut(
    game: &mut Game,
    host: &mut (impl CdPlayer + SoundPlayer),
    clock: &mut dyn TickClock,
    index: i16,
) {
    match index {
        A_NEW_WORLD | DISCOVERY_OF_THE_NEW_WORLD => {
            if plays_only_event_music(game) {
                force_mood(game, host, clock, NEW_WORLD_MOOD);
            }
        }
        BUILDING_A_COLONY => new_mood(game, host, clock, NEW_WORLD_MOOD),
        MEETING_THE_NATIVES => force_music(game, host, clock, MEETING_THE_NATIVES_TUNE),
        THE_AZTEC_EMPIRE => force_music(game, host, clock, THE_AZTEC_EMPIRE_TUNE),
        THE_INCA_NATION => force_music(game, host, clock, THE_INCA_NATION_TUNE),
        DISCOVERY_OF_THE_PACIFIC_OCEAN => {
            force_music(game, host, clock, DISCOVERY_OF_THE_PACIFIC_OCEAN_TUNE)
        }
        CARGO_FROM_THE_NEW_WORLD => force_mood(game, host, clock, NEW_WORLD_MOOD),
        _ => {}
    }
}

/// The original's `woodcut_show`: shows the woodcut numbered `index`, with the line of the
/// same number of the WOODCUT text as its caption, brought onto the screen in a wipe, and
/// waits until it is sent away.
///
/// Panics for a number below nought, for which the original reads no line and copies
/// whatever it finds; for a caption with a character that is neither a capital letter nor
/// a space, whose picture the original reads from its stack; and where the bar's middle
/// piece has no width, so that the original would never finish covering the caption.
pub fn woodcut_show(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing + Resources),
    controls: &Controls,
    index: i16,
) {
    let mut window = new_window();
    let mut picture_port = Port::default();
    grport_ctor(&mut picture_port);
    let mut letters = [Sprite::EMPTY; LETTER_COUNT];
    let mut frame = [Sprite::EMPTY; FRAME_PIECE_COUNT];
    load_pictures(host, &mut letters, FIRST_LETTER_PICTURE);
    load_pictures(host, &mut frame, FIRST_FRAME_PICTURE);
    let piece_widths = frame.map(|piece| sprite_width_1060_60c4(&piece));
    let caption = read_caption(game, host, index);
    let caption_width = measured_width(&caption, &letters);
    let (bar_middle_width, middle_pieces) =
        middle_pieces_covering(caption_width, piece_widths[MIDDLE_PIECE]);
    load_picture(host, &mut picture_port, &FRAME_PICTURE);
    super_win_init(game, host, &mut window, WOODCUT_WINDOW);
    load_picture(host, &mut window.window.port, &BACKGROUND_PICTURE);
    let bar = Bar {
        width: bar_middle_width
            .wrapping_add(piece_widths[LEFT_PIECE])
            .wrapping_add(piece_widths[RIGHT_PIECE]),
        piece_widths,
        middle_pieces,
    };
    draw_bar(host, &window.window.port, &frame, &bar);
    draw_caption(host, &window.window.port, &caption, &letters, caption_width);
    let woodcut = PictureLoad {
        picture: FIRST_WOODCUT_PICTURE.wrapping_add(index),
        first_color: WOODCUT_FIRST_COLOR,
        color_count: WOODCUT_COLOR_COUNT,
    };
    load_picture(host, &mut picture_port, &woodcut);
    show_until_sent_away(game, host, controls, &mut window, &picture_port);
    for piece in frame.iter_mut().rev() {
        host.dispose_sprite(piece);
    }
    for letter in letters.iter_mut().rev() {
        host.dispose_sprite(letter);
    }
    host.dispose_port(&mut picture_port);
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
    super_win_ctor_1060_6068(&mut window);
    window
}

/// Loads pictures in turn, from the one numbered `first_picture` on.
fn load_pictures(host: &mut impl Drawing, pictures: &mut [Sprite], first_picture: i16) {
    for (picture, number) in pictures.iter_mut().zip(first_picture..) {
        host.init_sprite(picture, number);
    }
}

fn load_picture(host: &mut impl Drawing, port: &mut Port, load: &PictureLoad) {
    host.load_picture(
        port,
        load.picture,
        load.first_color,
        load.color_count,
        GAME_PALETTE_AT,
    );
}

/// The line numbered `index` of the WOODCUT text, counted from nought.
fn read_caption(game: &mut Game, resources: &mut impl Resources, index: i16) -> Caption {
    assert!(
        index >= 0,
        "woodcut_show reads no line for woodcut {index} and copies whatever it finds"
    );
    let reader = &mut game.text_reader;
    text_open(reader, resources, Some(WOODCUT_TEXT));
    for _ in 0..index {
        text_get(reader);
    }
    let line = text_get(reader);
    let mut caption = Caption {
        bytes: [END_OF_CAPTION; CAPTION_BYTES],
        length: line.len(),
    };
    caption.bytes[..line.len()].copy_from_slice(line);
    text_close();
    caption
}

/// How wide the caption is measured to be: each of its characters but the last, a space
/// at its own width and a letter at its picture's width and a gap.
// BUG(1995) B87: the last character is left out of the measure, but drawn.
fn measured_width(caption: &Caption, letters: &[Sprite; LETTER_COUNT]) -> i16 {
    let measured_count = (caption.length as u16).wrapping_sub(1);
    (0..usize::from(measured_count)).fold(0, |width: i16, place| {
        let character = caption.byte_at(place);
        let character_width = if character == SPACE {
            MEASURED_SPACE_WIDTH
        } else {
            sprite_width_1060_60c4(letter_for(letters, character)).wrapping_add(MEASURED_LETTER_GAP)
        };
        width.wrapping_add(character_width)
    })
}

/// The picture of a capital letter.
///
/// Panics for any other character, whose picture the original reads from its stack.
fn letter_for(letters: &[Sprite; LETTER_COUNT], character: u8) -> &Sprite {
    let place = i16::from(character as i8).wrapping_sub(i16::from(FIRST_LETTER));
    usize::try_from(place)
        .ok()
        .and_then(|place| letters.get(place))
        .unwrap_or_else(|| panic!("woodcut_show has no letter for the character {character:#04x}"))
}

/// How wide the bar's middle is with as many middle pieces as cover the caption, and how
/// many that is.
fn middle_pieces_covering(caption_width: i16, piece_width: i16) -> (i16, i16) {
    assert!(
        caption_width <= 0 || piece_width > 0,
        "woodcut_show would never cover a caption {caption_width} wide with pieces \
         {piece_width} wide"
    );
    let mut covered = 0i16;
    let mut pieces = 0i16;
    while covered < caption_width {
        covered = covered.wrapping_add(piece_width);
        pieces = pieces.wrapping_add(1);
    }
    (covered, pieces)
}

/// The bar the caption is written on: how wide it is, how wide each of its pieces is, and
/// how many middle pieces it has.
struct Bar {
    width: i16,
    piece_widths: [i16; FRAME_PIECE_COUNT],
    middle_pieces: i16,
}

/// Draws the bar centred across: its left piece, its middle pieces and its right piece.
fn draw_bar(host: &mut impl Drawing, port: &Port, frame: &[Sprite; FRAME_PIECE_COUNT], bar: &Bar) {
    let mut x = SCREEN_MIDDLE.wrapping_sub(bar.width >> 1);
    host.draw_sprite(&frame[LEFT_PIECE], port, x, BAR_TOP);
    x = x.wrapping_add(bar.piece_widths[LEFT_PIECE]);
    for _ in 0..bar.middle_pieces {
        host.draw_sprite(&frame[MIDDLE_PIECE], port, x, BAR_TOP);
        x = x.wrapping_add(bar.piece_widths[MIDDLE_PIECE]);
    }
    host.draw_sprite(&frame[RIGHT_PIECE], port, x, BAR_TOP);
}

/// Writes the caption in the letters' pictures, centred across on its measured width.
fn draw_caption(
    host: &mut impl Drawing,
    port: &Port,
    caption: &Caption,
    letters: &[Sprite; LETTER_COUNT],
    caption_width: i16,
) {
    let mut x = SCREEN_MIDDLE.wrapping_sub(caption_width >> 1);
    for &character in caption.letters() {
        if character == SPACE {
            x = x.wrapping_add(DRAWN_SPACE_WIDTH);
            continue;
        }
        let letter = letter_for(letters, character);
        host.draw_sprite(letter, port, x, CAPTION_TOP);
        x = x.wrapping_add(sprite_width_1060_60c4(letter));
    }
}

/// Centres and shows the window, brings the woodcut onto it in a wipe, waits until it is
/// sent away and sends it away.
fn show_until_sent_away(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing),
    controls: &Controls,
    window: &mut SuperWindowParts,
    picture_port: &Port,
) {
    let shown = &window.window;
    win_center_1060_60e7(host, &shown.screen);
    copy_all_to_screen_1060_610c(host, &shown.port, &shown.screen);
    show_window_1060_612a(host, controls, &shown.screen, &shown.dialog);
    msdo_all_tasks_1060_6149(host);
    do_fizzle(&mut game.random, host, picture_port, shown, &WOODCUT_WIPE);
    super_win_execute(game, host, controls, window);
    super_win_go_away(host, window);
}

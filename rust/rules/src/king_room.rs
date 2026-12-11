//! The king's three speeches at the end of the game: the player made viceroy, the war of
//! independence lost, and the war won. Each is a picture over the whole screen with the
//! speech written down its side, shown until it is clicked or a key is pressed.

use crate::control_chain::Controls;
use crate::desktop_backdrop::GAME_PALETTE_AT;
use crate::drawing::{Font, Port, Sprite};
use crate::event_table::{
    set_on_keydown_after_1008_da94, set_on_lclick_1008_da22, set_on_rclick_1008_da5b, EventTable,
};
use crate::game::Game;
use crate::host::{CdPlayer, Drawing, Resources, SoundPlayer, WindowSystem};
use crate::nation::EUROPEAN_NATION_COUNT;
use crate::port_making::grport_ctor;
use crate::screen_area::ScreenBox;
use crate::sound::sound_play;
use crate::system_objects::{font_ctor_1008_d9c4, font_dtor_1008_d4b5};
use crate::text::{append_text, say_string, terminated_text, text_close};
use crate::text_reader::{text_get, text_open, TextReader};
use crate::window_making::{
    game_win_ctor_1008_d8ee, game_win_dtor_1008_d965, game_win_init, EventWindowParts,
    GameWindowParts,
};
use crate::window_marks::{SET_DONE_FLAG_1008_B362, SET_DONE_FLAG_1008_B37C};
use crate::window_object::{DialogWindow, GameWindow, WindowMaking};
use crate::window_ref::{is_backdrop, EventWindow, Screen, WindowRef};
use crate::window_system::{
    msdo_all_tasks_1008_ce3f, msflush_input_1008_cefc, show_window_1008_d117, win_center_1008_dacd,
    win_hide_1008_d0bc,
};

const ROUTINE: &str = "KingRoom";

/// The scene and the mode of the viceroy's speech; any other mode of that scene is the
/// lost war's, and any other scene the won war's.
const SCENE_OF_THE_KINGS_ROOM: i16 = 1;
const MODE_OF_THE_VICEROY: i16 = 1;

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

/// The game's colours the speech may change, which are put back after it.
const FIRST_SAVED_COLOR: i16 = 10;
const SAVED_COLOR_COUNT: i16 = 0xec;
const SAVED_COLORS_BYTES: usize = 0x300;

const PICTURE_FIRST_COLOR: i16 = 10;
const PICTURE_COLOR_COUNT: i16 = 0xe3;
const SPEAKER_HEIGHT: i16 = 0x1e0;

const FONT_KIND: i16 = 0;
const FONT_HEIGHT: i16 = 0x10;
const LEFT_ALIGNED: i16 = 0;
const LINE_HEIGHT: i16 = 0x12;
const INDENT: i16 = 3;
/// The bytes the original copies a composed line into, its ending zero byte among them.
const LINE_BYTES: usize = 0x50;

const DUTCH: i16 = 3;
const SOUND_OF_MEETING_THE_KING: u16 = 0x3e;

/// The three speeches.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Speech {
    Viceroy,
    Defeat,
    Victory,
}

/// Who speaks, over which picture of the nation's own, and where the speech starts.
struct Scene {
    speaker_picture: i16,
    speaker_width: i16,
    first_room_picture: i16,
    first_line: Pen,
}

/// Where the next line is written.
#[derive(Clone, Copy)]
struct Pen {
    x: i16,
    y: i16,
}

const VICEROY_SCENE: Scene = Scene {
    speaker_picture: 0x518,
    speaker_width: 0x17c,
    first_room_picture: 0x514,
    first_line: Pen { x: 0x218, y: 0x4c },
};
const DEFEAT_SCENE: Scene = Scene {
    speaker_picture: 0x51b,
    speaker_width: 0x190,
    first_room_picture: 0x514,
    first_line: Pen { x: 0x218, y: 0x4c },
};
const VICTORY_SCENE: Scene = Scene {
    speaker_picture: 0x51a,
    speaker_width: 0x1f4,
    first_room_picture: 0x51c,
    first_line: Pen { x: 0x1ea, y: 0x136 },
};
const SPEAKER_TRANSPARENT_COLOR: u8 = 0xff;

const VICEROY_TEXT: &[u8] = b"VICEROY";
const DUTCH_VICEROY_TEXT: &[u8] = b"VICEROY2";
const DEFEAT_TEXT: &[u8] = b"KINGLOSE";
const VICTORY_TEXT: &[u8] = b"KINGWIN";
const KING_OF: &[u8] = b"The King of ";
const GLORY_OF: &[u8] = b"glory of ";
const THE: &[u8] = b"the ";
const COMMA: &[u8] = b",";
const WE: &[u8] = b"we ";
const FROM_MOTHER: &[u8] = b"from mother ";

/// The original's `KingRoom`: the king's speech of `scene` and `mode` to the player's
/// nation, over a window that opens over the backdrop where one is open and over the main
/// window otherwise. The game's colours are put back once the speech is sent away.
///
/// Panics for a player's nation that is not one of the four European powers, for which the
/// original adds the scene to a name it never set; for a composed line that does not fit
/// the original's line buffer; and where a backdrop is named but not open.
pub fn king_room(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing + Resources + CdPlayer + SoundPlayer),
    controls: &Controls,
    scene: i16,
    mode: i16,
) {
    let nation = speaking_nation(game);
    let mut window = new_window();
    let mut picture = Port::default();
    grport_ctor(&mut picture);
    let mut speaker = Sprite::EMPTY;
    let mut font = Font::UNLOADED;
    font_ctor_1008_d9c4(host, &mut font, FONT_KIND, FONT_HEIGHT);
    host.set_text_color(game.draw_color);
    game.is_dialog_done = false;
    let mut saved_colors = [0; SAVED_COLORS_BYTES];
    host.copy_palette_colors(
        &game.game_palette,
        FIRST_SAVED_COLOR,
        SAVED_COLOR_COUNT,
        &mut saved_colors,
    );
    let is_over_backdrop = open_window(game, host, &mut window);
    win_center_1008_dacd(host, &window.screen);
    host.set_text_color(game.draw_color);
    let speech = speech_of(scene, mode);
    let scene = scene_of(speech);
    if speech == Speech::Victory {
        text_open(&mut game.text_reader, host, Some(VICTORY_TEXT));
    }
    draw_scene(
        host,
        &mut picture,
        &mut speaker,
        &mut window.port,
        scene,
        nation,
    );
    let mut writing = Writing {
        port: &window.port,
        font: &font,
        pen: scene.first_line,
    };
    match speech {
        Speech::Viceroy => give_the_viceroy_speech(game, host, &mut writing, nation),
        Speech::Defeat => give_the_defeat_speech(game, host, &mut writing),
        Speech::Victory => give_the_victory_speech(game, host, &mut writing, nation),
    }
    msdo_all_tasks_1008_ce3f(host);
    sound_play(game, host, SOUND_OF_MEETING_THE_KING);
    text_close();
    wait_until_sent_away(game, host, controls, &mut window, is_over_backdrop);
    host.fill_game_palette(FIRST_SAVED_COLOR, SAVED_COLOR_COUNT, &saved_colors);
    font_dtor_1008_d4b5(host, &font);
    host.dispose_sprite(&mut speaker);
    host.dispose_port(&mut picture);
    game_win_dtor_1008_d965(host, &mut window);
}

/// The original's `KingHowdy`: the king's speech that makes the player viceroy. The
/// original also composes the speech's text name, which it hands to `KingRoom` unread.
pub fn king_howdy(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing + Resources + CdPlayer + SoundPlayer),
    controls: &Controls,
) {
    king_room(
        game,
        host,
        controls,
        SCENE_OF_THE_KINGS_ROOM,
        MODE_OF_THE_VICEROY,
    );
}

fn speaking_nation(game: &Game) -> i16 {
    let nation = game.header.player_nation();
    assert!(
        (0..i16::from(EUROPEAN_NATION_COUNT)).contains(&nation),
        "{ROUTINE} adds the scene to a name it never set for nation {nation}"
    );
    nation
}

fn speech_of(scene: i16, mode: i16) -> Speech {
    match (scene, mode) {
        (SCENE_OF_THE_KINGS_ROOM, MODE_OF_THE_VICEROY) => Speech::Viceroy,
        (SCENE_OF_THE_KINGS_ROOM, _) => Speech::Defeat,
        _ => Speech::Victory,
    }
}

fn scene_of(speech: Speech) -> &'static Scene {
    match speech {
        Speech::Viceroy => &VICEROY_SCENE,
        Speech::Defeat => &DEFEAT_SCENE,
        Speech::Victory => &VICTORY_SCENE,
    }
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
/// over the main window, and says which.
fn open_window(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing),
    window: &mut GameWindowParts,
) -> bool {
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
    is_over_backdrop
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

fn load_picture(host: &mut impl Drawing, port: &mut Port, picture: i16) {
    host.load_picture(
        port,
        picture,
        PICTURE_FIRST_COLOR,
        PICTURE_COLOR_COUNT,
        GAME_PALETTE_AT,
    );
}

/// Cuts the speaker out of the picture of the scene and draws him over the nation's own
/// picture in the window.
fn draw_scene(
    host: &mut impl Drawing,
    picture: &mut Port,
    speaker: &mut Sprite,
    shown: &mut Port,
    scene: &Scene,
    nation: i16,
) {
    load_picture(host, picture, scene.speaker_picture);
    host.extract_sprite(
        speaker,
        picture,
        SPEAKER_TRANSPARENT_COLOR,
        0,
        0,
        scene.speaker_width,
        SPEAKER_HEIGHT,
    );
    load_picture(host, shown, scene.first_room_picture.wrapping_add(nation));
    host.draw_sprite(speaker, shown, 0, 0);
}

/// Writes lines down the window, one under the other.
struct Writing<'a> {
    port: &'a Port,
    font: &'a Font,
    pen: Pen,
}

impl Writing<'_> {
    fn write(&self, host: &mut impl Drawing, text: &[u8]) {
        self.write_at(host, text, self.pen.x);
    }

    fn write_indented(&self, host: &mut impl Drawing, text: &[u8]) {
        self.write_at(host, text, self.pen.x.wrapping_add(INDENT));
    }

    fn write_at(&self, host: &mut impl Drawing, text: &[u8], x: i16) {
        host.draw_text(self.port, self.font, text, x, self.pen.y, LEFT_ALIGNED);
    }

    fn next_line(&mut self) {
        self.pen.y = self.pen.y.wrapping_add(LINE_HEIGHT);
    }

    /// Leaves a line empty.
    fn next_paragraph(&mut self) {
        self.next_line();
        self.next_line();
    }

    /// Writes the text's lines one under another until an empty line.
    fn pour(&mut self, host: &mut impl Drawing, reader: &mut TextReader) {
        loop {
            let line = text_get(reader);
            if line.is_empty() {
                return;
            }
            self.write(host, line);
            self.next_line();
        }
    }
}

/// A line buffer as the original's, holding `start`.
fn line_starting(start: &[u8]) -> [u8; LINE_BYTES] {
    let mut line = [0; LINE_BYTES];
    append_text(&mut line, start, ROUTINE);
    line
}

fn text_of(line: &[u8; LINE_BYTES]) -> &[u8] {
    terminated_text(line, 0, ROUTINE)
}

/// The Dutch read a text of their own, with the king's title in it, and are the glory of
/// "the" Netherlands; the others are given the king's title here, and the line of their
/// glory is indented.
fn give_the_viceroy_speech(
    game: &mut Game,
    host: &mut (impl Drawing + Resources),
    writing: &mut Writing,
    nation: i16,
) {
    let is_dutch = nation == DUTCH;
    let name = game.nation_names[nation as usize];
    let reader = &mut game.text_reader;
    let text = if is_dutch {
        DUTCH_VICEROY_TEXT
    } else {
        VICEROY_TEXT
    };
    text_open(reader, host, Some(text));
    writing.write(host, text_get(reader));
    writing.next_line();
    writing.write(host, text_get(reader));
    writing.next_paragraph();
    text_get(reader);
    writing.write(host, text_get(reader));
    writing.next_line();
    if is_dutch {
        writing.write(host, text_get(reader));
    } else {
        let mut line = line_starting(KING_OF);
        say_string(&mut line, &game.text_pool, name);
        writing.write(host, text_of(&line));
        text_get(reader);
    }
    writing.next_paragraph();
    text_get(reader);
    writing.write(host, text_get(reader));
    writing.next_line();
    let mut line = line_starting(GLORY_OF);
    if is_dutch {
        append_text(&mut line, THE, ROUTINE);
    }
    say_string(&mut line, &game.text_pool, name);
    append_text(&mut line, COMMA, ROUTINE);
    if is_dutch {
        writing.write(host, text_of(&line));
    } else {
        writing.write_indented(host, text_of(&line));
    }
    writing.next_line();
    text_get(reader);
    let mut line = line_starting(WE);
    append_text(&mut line, text_get(reader), ROUTINE);
    writing.write_indented(host, text_of(&line));
    writing.next_line();
    writing.pour(host, reader);
}

fn give_the_defeat_speech(
    game: &mut Game,
    host: &mut (impl Drawing + Resources),
    writing: &mut Writing,
) {
    let reader = &mut game.text_reader;
    text_open(reader, host, Some(DEFEAT_TEXT));
    writing.pour(host, reader);
}

/// The text is opened before the scene is drawn.
fn give_the_victory_speech(
    game: &mut Game,
    host: &mut impl Drawing,
    writing: &mut Writing,
    nation: i16,
) {
    let reader = &mut game.text_reader;
    writing.write(host, text_get(reader));
    writing.next_line();
    writing.write(host, text_get(reader));
    writing.next_line();
    let mut line = line_starting(FROM_MOTHER);
    say_string(
        &mut line,
        &game.text_pool,
        game.nation_names[nation as usize],
    );
    writing.write(host, text_of(&line));
    writing.next_line();
    text_get(reader);
    writing.pour(host, reader);
}

/// Has a click or a key on the window, or on the backdrop it opened over, send the window
/// away, shows it and waits until it is sent away, then hides it.
fn wait_until_sent_away(
    game: &mut Game,
    host: &mut impl WindowSystem,
    controls: &Controls,
    window: &mut GameWindowParts,
    is_over_backdrop: bool,
) {
    msflush_input_1008_cefc(host);
    if is_over_backdrop {
        send_away_on_click_or_key(&mut open_backdrop(game).table);
    }
    send_away_on_click_or_key(&mut window.table);
    show_window_1008_d117(host, controls, &window.screen, &window.dialog);
    while !game.is_dialog_done {
        host.do_dialog_task(game, &window.table);
    }
    win_hide_1008_d0bc(host, &window.screen);
    msdo_all_tasks_1008_ce3f(host);
}

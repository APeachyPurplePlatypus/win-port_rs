//! The table of the best games played, which the game keeps in a file of its own and shows
//! in a window of its own.

use crate::control_chain::Controls;
use crate::desktop_backdrop::GAME_PALETTE_AT;
use crate::drawing::{font_height_1050_9106, port_height_1050_8ba9, port_width_1050_8b8a, Port};
use crate::event_table::{set_on_lbutton_down_1050_8eb9, EventTable, Handler};
use crate::files::{
    disk_file_dtor, file_mscreate_file_1050_9174, file_msopen_file_1050_9096,
    msclose_file_1050_90e6, read_file_1050_90bc, write_file_1050_919a, DiskFile,
};
use crate::game::{Game, DIFFICULTY_LEVEL_COUNT};
use crate::host::{Drawing, FileSystem, Resources, WindowSystem};
use crate::modal_loop::event_win_modal;
use crate::nation_words::get_true_adjective;
use crate::record::{read_i16, table_byte, write_i16, Record};
use crate::screen_area::ScreenBox;
use crate::text::{
    append_text, colon_string, comma_string, percent_string, period_string, say_number, say_string,
    space_string, strings, terminated_text,
};
use crate::text_reader::text_search;
use crate::window_making::{dialog_part_of, game_win_init, GameWindowParts};
use crate::window_making_copies::{game_win_ctor_1050_84a8, game_win_dtor_1050_8044};
use crate::window_object::{DialogWindow, GameWindow, WindowMaking};
use crate::window_ref::{EventWindow, Screen, WindowRef};
use crate::window_release::win_release_1050_9148;
use crate::window_system::{
    copy_all_to_screen_1050_843b, mshide_window_of_1050_8cd8, show_window_1050_8bc8,
    win_center_1050_851f, win_show_and_focus_1050_911f,
};

pub const FAME_ENTRY_BYTES: usize = 0x2a;
const NATION_OFFSET: usize = 0x18;
const INDEPENDENCE_DECLARED_OFFSET: usize = 0x1a;
const INDEPENDENCE_GRANTED_OFFSET: usize = 0x1c;
const YEAR_OFFSET: usize = 0x1e;
const SEASON_OFFSET: usize = 0x20;
const DIFFICULTY_OFFSET: usize = 0x22;
const RAW_SCORE_OFFSET: usize = 0x24;
const RATING_OFFSET: usize = 0x26;

/// One game in the table: who played it, how it ended and its score. The name is the
/// record's first bytes, ended by a zero byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FameEntry(pub [u8; FAME_ENTRY_BYTES]);

impl Record for FameEntry {
    const BYTE_COUNT: usize = FAME_ENTRY_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl FameEntry {
    /// The player's nation; below nought for a place in the table that holds no game.
    pub fn nation(&self) -> i16 {
        read_i16(&self.0, NATION_OFFSET)
    }

    pub fn is_independence_declared(&self) -> bool {
        read_i16(&self.0, INDEPENDENCE_DECLARED_OFFSET) != 0
    }

    pub fn is_independence_granted(&self) -> bool {
        read_i16(&self.0, INDEPENDENCE_GRANTED_OFFSET) != 0
    }

    pub fn year(&self) -> i16 {
        read_i16(&self.0, YEAR_OFFSET)
    }

    pub fn difficulty(&self) -> i16 {
        read_i16(&self.0, DIFFICULTY_OFFSET)
    }

    pub fn raw_score(&self) -> i16 {
        read_i16(&self.0, RAW_SCORE_OFFSET)
    }

    /// The score the table is ordered by, as a share of the best there could be.
    pub fn rating(&self) -> i16 {
        read_i16(&self.0, RATING_OFFSET)
    }

    /// Marks the place as holding no game. The rest of the name, and the rank, are left
    /// as they are.
    fn clear(&mut self) {
        self.0[0] = 0;
        write_i16(&mut self.0, NATION_OFFSET, NO_GAME);
        write_i16(&mut self.0, RAW_SCORE_OFFSET, NO_GAME);
        write_i16(&mut self.0, RATING_OFFSET, NO_GAME);
        for offset in [
            DIFFICULTY_OFFSET,
            YEAR_OFFSET,
            SEASON_OFFSET,
            INDEPENDENCE_DECLARED_OFFSET,
            INDEPENDENCE_GRANTED_OFFSET,
        ] {
            write_i16(&mut self.0, offset, 0);
        }
    }
}

const NO_GAME: i16 = -1;
/// How many games the file keeps and the window shows.
const KEPT_GAMES: usize = 5;
const FILE_BYTES: usize = KEPT_GAMES * FAME_ENTRY_BYTES;
/// The games read, and a place after them where a game too poor for the table lands.
type FameTable = [FameEntry; KEPT_GAMES + 1];
const LANDING_PLACE: usize = KEPT_GAMES;
const HALL_OF_FAME_FILE: &[u8] = b"HALLFAME.DAT";
const FILE_OPENED: i8 = 1;
const FILE_NOT_MADE: i8 = 0;

/// Where the port keeps the hall of fame's window object, which the original keeps on its
/// stack: a segment far above those of the original's own data.
pub const HALL_OF_FAME_WINDOW: WindowRef = WindowRef(0x8200_0000);
/// Where the original keeps [`crate::window_marks::fame_on_lmouse_down`].
pub const FAME_ON_LMOUSE_DOWN: Handler = Handler(0x1050_780d);

const WINDOW_LOOK: WindowMaking = WindowMaking {
    title: b"",
    style: 0x800,
    place: ScreenBox {
        x: 0,
        y: 0,
        width: 0x280,
        height: 0x1e0,
    },
};
const BACKGROUND_PICTURE: i16 = 0xca;
const BACKGROUND_FIRST_COLOR: i16 = 0x10;
const BACKGROUND_COLOR_COUNT: i16 = 0x18;
const HEADING_COLOR: u8 = 0xc;
const TEXT_COLOR: u8 = 0xfa;
const HEADING_DOWN: i16 = 0x14;
const FIRST_GAME_DOWN: i16 = 0x32;
const GAME_GAP: i16 = 4;
const LINE_GAP: i16 = 2;
const GAME_ACROSS: i16 = 0x1e;
const SECOND_LINE_INDENT: i16 = 0xf;
const CENTERED: i16 = 0;
const FROM_THE_LEFT: i16 = 1;
const LINE_BYTES: usize = 0x100;
const NO_ENTRIES: &[u8] = b"No Entries Available";
const INDEPENDENT_NAMES: &[u8] = b"INDEPENDENT";

const MISC_OF_THE: usize = 19;
const MISC_COLONIES: usize = 95;
const MISC_FREE: usize = 191;
const MISC_COLONIZATION_HALL_OF_FAME: usize = 192;
const MISC_TO: usize = 193;
const MISC_A_D: usize = 194;
const MISC_PRESIDENT: usize = 195;
const MISC_GENERAL_CONTINENTAL_ARMY: usize = 196;
const MISC_LEADER: usize = 197;
const MISC_SCORE: usize = 198;
const MISC_COLONIZATION_RATING: usize = 199;

const ROUTINE: &str = "HallOfFame";

/// The original's `HallOfFame`: reads the table of the best games from its file, puts
/// `entry` in it in the place its rating earns, shows the table in a window until it is
/// clicked, and writes the table back to the file. The window opens over the backdrop when
/// one is open or `show` is not nought, and over the main window otherwise.
///
/// Panics when the window is to open over a backdrop that is not open, where the original
/// would read through a pointer to nothing; for a game whose difficulty is not one of the
/// game's levels; and for a name that does not end within the table.
pub fn hall_of_fame(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing + FileSystem + Resources),
    controls: &Controls,
    entry: Option<&FameEntry>,
    show: i8,
) {
    let mut window = new_window();
    let mut file = DiskFile::default();
    let mut table = read_table(host, &mut file);
    let entry_place = entry.map(|entry| place_entry(&mut table, entry));
    open_window(game, host, &mut window, show);
    draw_table(game, host, &window, &table, entry_place);
    wait_for_a_click(game, host, controls, &mut window);
    write_table(host, &mut file, &table);
    game_win_dtor_1050_8044(host, &mut window);
    disk_file_dtor(host, &mut file);
}

/// The `show` that has [`hall_of_fame`] open its window over the backdrop only where one
/// is open.
const OVER_THE_BACKDROP_IF_OPEN: i8 = 0;

/// The original's `ShowHallOfFame`: shows the table of the best games, adding none.
pub fn show_hall_of_fame(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing + FileSystem + Resources),
    controls: &Controls,
) {
    hall_of_fame(game, host, controls, None, OVER_THE_BACKDROP_IF_OPEN);
}

/// The original's `hall_of_fame_with_entry`: puts `entry`, where there is one, in the
/// table of the best games and shows the table.
pub fn hall_of_fame_with_entry(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing + FileSystem + Resources),
    controls: &Controls,
    entry: Option<&FameEntry>,
) {
    hall_of_fame(game, host, controls, entry, OVER_THE_BACKDROP_IF_OPEN);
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
    game_win_ctor_1050_84a8(&mut window);
    window
}

/// The games the file holds, every place marked empty where it could not be read, and the
/// landing place marked empty whatever was read.
// BUG(1995) B85: what the original never sets in an empty place is left from its stack.
fn read_table(host: &mut impl FileSystem, file: &mut DiskFile) -> FameTable {
    let mut table = [FameEntry([0; FAME_ENTRY_BYTES]); KEPT_GAMES + 1];
    let mut is_read = false;
    if file_msopen_file_1050_9096(host, file, HALL_OF_FAME_FILE) as i8 == FILE_OPENED {
        let mut bytes = [0; FILE_BYTES];
        is_read = read_file_1050_90bc(host, file, &mut bytes) != 0;
        for (entry, entry_bytes) in table.iter_mut().zip(bytes.chunks(FAME_ENTRY_BYTES)) {
            entry.0.copy_from_slice(entry_bytes);
        }
        msclose_file_1050_90e6(host, file);
    }
    for (place, entry) in table.iter_mut().enumerate() {
        if !is_read || place == LANDING_PLACE {
            entry.clear();
        }
    }
    table
}

/// Puts `entry` before the first game rated lower, or in the landing place, moving the
/// games after it down one, and gives the place it took.
fn place_entry(table: &mut FameTable, entry: &FameEntry) -> usize {
    let place = (0..LANDING_PLACE)
        .find(|place| table[*place].rating() < entry.rating())
        .unwrap_or(LANDING_PLACE);
    table.copy_within(place..LANDING_PLACE, place + 1);
    table[place] = *entry;
    place
}

fn open_window(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing),
    window: &mut GameWindowParts,
    show: i8,
) {
    let owner = owner_of_the_window(game, show);
    let colors = game.game_palette;
    game_win_init(
        host,
        window,
        HALL_OF_FAME_WINDOW,
        &WINDOW_LOOK,
        GAME_PALETTE_AT,
        &colors,
        &owner,
    );
    host.load_picture(
        &mut window.port,
        BACKGROUND_PICTURE,
        BACKGROUND_FIRST_COLOR,
        BACKGROUND_COLOR_COUNT,
        GAME_PALETTE_AT,
    );
    copy_all_to_screen_1050_843b(host, &window.port, &window.screen);
    win_center_1050_851f(host, &window.screen);
}

fn owner_of_the_window(game: &Game, show: i8) -> Screen {
    if show == 0 && game.backdrop_window == WindowRef::NONE {
        return game.main_window;
    }
    let backdrop = game
        .backdrop
        .as_ref()
        .unwrap_or_else(|| panic!("{ROUTINE} opens its window over a backdrop that is not open"));
    backdrop.screen
}

fn draw_table(
    game: &mut Game,
    host: &mut (impl Drawing + Resources),
    window: &GameWindowParts,
    table: &FameTable,
    entry_place: Option<usize>,
) {
    let port = &window.port;
    let middle = port_width_1050_8b8a(port) / 2;
    host.set_text_color(HEADING_COLOR);
    let heading = strings(
        &game.text_pool,
        game.misc_words[MISC_COLONIZATION_HALL_OF_FAME],
    );
    host.draw_text(
        port,
        &game.fonts.report,
        heading,
        middle,
        HEADING_DOWN,
        CENTERED,
    );
    let mut down = FIRST_GAME_DOWN;
    let mut is_any_shown = false;
    for place in 0..KEPT_GAMES {
        if table[place].nation() < 0 {
            continue;
        }
        is_any_shown = true;
        down += GAME_GAP;
        let number = shown_number(place, entry_place);
        down = draw_game(game, host, window, table, place, number, down);
    }
    if !is_any_shown {
        host.set_text_color(TEXT_COLOR);
        let font = game.fonts.small;
        host.draw_text(
            port,
            &font,
            NO_ENTRIES,
            middle,
            port_height_1050_8ba9(port) / 2,
            CENTERED,
        );
    }
}

/// The number shown against the game in `place`, counted from one. The last place shown
/// is numbered six when the entry landed after the table.
// BUG(1995) B86: a game too poor for the table is shown as a sixth place.
fn shown_number(place: usize, entry_place: Option<usize>) -> i16 {
    let numbered_as = if place == KEPT_GAMES - 1 && entry_place == Some(LANDING_PLACE) {
        LANDING_PLACE
    } else {
        place
    };
    numbered_as as i16 + 1
}

/// Draws the three lines of the game in `place` from `down`, and gives where the next
/// line goes.
fn draw_game(
    game: &mut Game,
    host: &mut (impl Drawing + Resources),
    window: &GameWindowParts,
    table: &FameTable,
    place: usize,
    number: i16,
    down: i16,
) -> i16 {
    let entry = &table[place];
    let mut line = [0u8; LINE_BYTES];
    describe_player(game, table, place, number, &mut line);
    let down = draw_line(game, host, window, &line, GAME_ACROSS, down);

    line[0] = 0;
    describe_how_it_ended(game, host, entry, &mut line);
    let across = GAME_ACROSS + SECOND_LINE_INDENT;
    let down = draw_line(game, host, window, &line, across, down);

    line[0] = 0;
    describe_rating(game, entry, &mut line);
    host.set_text_color(TEXT_COLOR);
    let font = game.fonts.small;
    let text = terminated_text(&line, 0, ROUTINE);
    let middle = port_width_1050_8b8a(&window.port) / 2;
    host.draw_text(&window.port, &font, text, middle, down, CENTERED);
    down + font_height_1050_9106(&font) + LINE_GAP
}

fn draw_line(
    game: &Game,
    host: &mut impl Drawing,
    window: &GameWindowParts,
    line: &[u8],
    across: i16,
    down: i16,
) -> i16 {
    host.set_text_color(TEXT_COLOR);
    let font = game.fonts.small;
    let text = terminated_text(line, 0, ROUTINE);
    host.draw_text(&window.port, &font, text, across, down, FROM_THE_LEFT);
    down + font_height_1050_9106(&font) + LINE_GAP
}

/// "1. Conquistador Name of the Free Dutch": the place, the difficulty, the player's name
/// and the nation.
fn describe_player(game: &Game, table: &FameTable, place: usize, number: i16, line: &mut [u8]) {
    let entry = &table[place];
    let pool = &game.text_pool;
    say_number(line, number);
    period_string(line);
    say_string(line, pool, difficulty_word(game, entry.difficulty()));
    space_string(line);
    append_text(line, &name_in_table(table, place), ROUTINE);
    space_string(line);
    say_string(line, pool, game.misc_words[MISC_OF_THE]);
    space_string(line);
    if entry.is_independence_declared() {
        say_string(line, pool, game.misc_words[MISC_FREE]);
        space_string(line);
    }
    say_string(line, pool, get_true_adjective(game, entry.nation()));
}

fn difficulty_word(game: &Game, difficulty: i16) -> i16 {
    let level = usize::try_from(difficulty)
        .ok()
        .filter(|level| *level < DIFFICULTY_LEVEL_COUNT)
        .unwrap_or_else(|| {
            panic!(
                "{ROUTINE} reads the word of difficulty {difficulty} of a table that holds \
                 {DIFFICULTY_LEVEL_COUNT}"
            )
        });
    game.difficulty_words[level]
}

/// The name of the game in `place`: its bytes up to a zero byte, which the original looks
/// for past the name's field where it has to.
fn name_in_table(table: &FameTable, place: usize) -> Vec<u8> {
    let start = (place * FAME_ENTRY_BYTES) as i32;
    (start..)
        .map(|position| table_byte(table, position, ROUTINE))
        .take_while(|byte| *byte != 0)
        .collect()
}

/// "President, Independent Republic to A.D. 1800. Score: 345": what the player became,
/// the year the game ended and its score.
fn describe_how_it_ended(
    game: &mut Game,
    host: &mut impl Resources,
    entry: &FameEntry,
    line: &mut [u8],
) {
    let word = |game: &Game, misc_word: usize| game.misc_words[misc_word];
    if entry.is_independence_granted() {
        say_string(line, &game.text_pool, word(game, MISC_PRESIDENT));
        comma_string(line);
        text_search(
            &mut game.text_reader,
            host,
            Some(INDEPENDENT_NAMES),
            entry.nation(),
        );
        let name = terminated_text(&game.text_reader.line, 0, ROUTINE);
        append_text(line, name, ROUTINE);
    } else if entry.is_independence_declared() {
        let general = word(game, MISC_GENERAL_CONTINENTAL_ARMY);
        say_string(line, &game.text_pool, general);
    } else {
        let pool = &game.text_pool;
        say_string(line, pool, word(game, MISC_LEADER));
        comma_string(line);
        say_string(line, pool, get_true_adjective(game, entry.nation()));
        space_string(line);
        say_string(line, pool, word(game, MISC_COLONIES));
    }
    let pool = &game.text_pool;
    space_string(line);
    say_string(line, pool, word(game, MISC_TO));
    space_string(line);
    say_string(line, pool, word(game, MISC_A_D));
    space_string(line);
    say_number(line, entry.year());
    period_string(line);
    say_string(line, pool, word(game, MISC_SCORE));
    colon_string(line);
    say_number(line, entry.raw_score());
}

/// "--- Colonization Rating: 85% ---".
fn describe_rating(game: &Game, entry: &FameEntry, line: &mut [u8]) {
    append_text(line, b"--- ", ROUTINE);
    say_string(
        line,
        &game.text_pool,
        game.misc_words[MISC_COLONIZATION_RATING],
    );
    colon_string(line);
    say_number(line, entry.rating());
    percent_string(line);
    append_text(line, b" ---", ROUTINE);
}

fn wait_for_a_click(
    game: &mut Game,
    host: &mut (impl WindowSystem + Drawing),
    controls: &Controls,
    window: &mut GameWindowParts,
) {
    show_window_1050_8bc8(host, controls, &window.screen, &window.dialog);
    win_show_and_focus_1050_911f(host, controls, &window.screen, &window.dialog);
    set_on_lbutton_down_1050_8eb9(&mut window.table, FAME_ON_LMOUSE_DOWN);
    copy_all_to_screen_1050_843b(host, &window.port, &window.screen);
    event_win_modal(game, host, window, dialog_part_of(HALL_OF_FAME_WINDOW));
    mshide_window_of_1050_8cd8(host, &window.screen);
    win_release_1050_9148(host, &mut window.port, &mut window.screen);
}

/// Writes the games kept back to the file, whether or not anything changed, and closes it
/// only where it could be made.
fn write_table(host: &mut impl FileSystem, file: &mut DiskFile, table: &FameTable) {
    if file_mscreate_file_1050_9174(host, file, HALL_OF_FAME_FILE) as i8 == FILE_NOT_MADE {
        return;
    }
    let bytes: Vec<u8> = table[..KEPT_GAMES]
        .iter()
        .flat_map(|entry| entry.0)
        .collect();
    write_file_1050_919a(host, file, &bytes);
    msclose_file_1050_90e6(host, file);
}

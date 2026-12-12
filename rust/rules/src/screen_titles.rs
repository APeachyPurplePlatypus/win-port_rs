//! The lines the Europe and colony screens show on their title bars.

use crate::colony::{Colony, NAME_OFFSET, NATION_OFFSET, X_OFFSET, Y_OFFSET};
use crate::current::{set_colony, set_europe};
use crate::drawn_text::MISC_LOCATION;
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::map_planes::land_region_at;
use crate::nation::{european_controls, is_played_by_human, Nation, TAX_OFFSET};
use crate::record::{field_position, table_byte};
use crate::regions::REGION_COUNT;
use crate::screen_windows::{ColonyWindow, EuropeWindow};
use crate::text::{
    append_text, colon_string, comma_string, percent_string, period_string, say_binary, say_number,
    say_string, space_string, strings, terminated_text, TERMINATOR,
};
use crate::treasury::say_my_bucks;
use crate::window_caption::{game_win_set_text_1010_e756, win_set_caption_1048_d48b, TitledWindow};

const EUROPE_TITLE: &str = "EuropeWin_DrawTitle";
const COLONY_TITLE: &str = "ColonyWin_DrawTitle";

/// How many bytes a screen's title line is built in, its end included.
const TITLE_LINE_BYTES: usize = 0x50;

/// What a title bar's message timer holds while the bar shows no message.
const NO_MESSAGE_TIMER: i16 = -1;

/// The colony screen's titles, by their place among its words.
const GOLD_TITLE: usize = 1;
const TAX_TITLE: usize = 9;

/// The original's `EuropeWin_DrawTitle`: makes the power whose Europe the screen shows
/// current, and gives the screen its title: the power's port and country, the season and
/// year, its tax rate and its gold. A title bar showing a message is left as it is.
pub fn europe_win_draw_title(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    window: TitledWindow,
    europe_window: &EuropeWindow,
) {
    if window.child.message_timer != NO_MESSAGE_TIMER {
        return;
    }
    set_europe(game, europe_window.nation);
    let line = europe_title_line(game);
    let title = terminated_text(&line, 0, EUROPE_TITLE);
    win_set_caption_1048_d48b(game, host, window, title);
}

fn europe_title_line(game: &Game) -> [u8; TITLE_LINE_BYTES] {
    let nation = game.current.nation;
    let words = &game.data_words;
    let pool = &game.text_pool;
    let mut line = [TERMINATOR; TITLE_LINE_BYTES];
    let home_port = word_of(&words.home_ports, nation, EUROPE_TITLE);
    append_text(&mut line, strings(pool, home_port), EUROPE_TITLE);
    comma_string(&mut line);
    let country = word_of(&game.nation_names, nation, EUROPE_TITLE);
    append_text(&mut line, strings(pool, country), EUROPE_TITLE);
    period_string(&mut line);
    let season = word_of(&words.seasons, game.header.season(), EUROPE_TITLE);
    append_text(&mut line, strings(pool, season), EUROPE_TITLE);
    comma_string(&mut line);
    say_number(&mut line, game.header.year());
    period_string(&mut line);
    say_string(&mut line, pool, words.colony_titles[TAX_TITLE]);
    say_number(&mut line, i16::from(tax_rate(game, nation)));
    percent_string(&mut line);
    space_string(&mut line);
    space_string(&mut line);
    say_string(&mut line, pool, words.colony_titles[GOLD_TITLE]);
    space_string(&mut line);
    say_my_bucks(&game.nations, nation, &mut line);
    line
}

/// What the computer keeps on how it runs a colony: a byte of flags, and four signed
/// bytes of which the second is the goods the colony wants.
const PLANNING_FLAGS_OFFSET: usize = 27;
const PLANNING_COUNTS_OFFSET: usize = 140;
const PLANNING_COUNTS: usize = 4;
const WANTED_GOODS_PLACE: usize = 1;
const NO_GOODS_WANTED: i16 = -1;

/// The original's `ColonyWin_DrawTitle`: makes the colony the screen shows current, and
/// gives the screen its title: the colony's name, the season and year, and its owner's
/// gold. For a colony no human plays, unless a scout is visiting or the game is being
/// debugged, the name and date give way to what the computer keeps on running it. A title
/// bar showing a message is left as it is.
pub fn colony_win_draw_title(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    window: TitledWindow,
    colony_window: &ColonyWindow,
) {
    if window.child.message_timer != NO_MESSAGE_TIMER {
        return;
    }
    let colony = colony_window.colony;
    set_colony(game, colony);
    let line = colony_title_line(game, colony);
    let title = terminated_text(&line, 0, COLONY_TITLE);
    game_win_set_text_1010_e756(game, host, window, title);
}

/// The original's `colony_window_draw_status`: `ColonyWin_DrawTitle` on the game's colony
/// window.
pub fn colony_window_draw_status(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    window: TitledWindow,
    colony_window: &ColonyWindow,
) {
    colony_win_draw_title(game, host, window, colony_window);
}

/// The original's `europe_redraw_status`: `EuropeWin_DrawTitle` on the game's Europe
/// screen.
pub fn europe_redraw_status(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    window: TitledWindow,
    europe_window: &EuropeWindow,
) {
    europe_win_draw_title(game, host, window, europe_window);
}

fn colony_title_line(game: &Game, colony: i16) -> [u8; TITLE_LINE_BYTES] {
    let owner = colony_byte(game, colony, NATION_OFFSET);
    let is_owner_human = is_played_by_human(owner, &european_controls(&game.nation_texts));
    let mut line = [TERMINATOR; TITLE_LINE_BYTES];
    if !is_owner_human && game.scout_visit == 0 && game.debug_mode == 0 {
        write_planning(game, colony, owner, &mut line);
    } else {
        write_name_and_date(game, colony, &mut line);
    }
    let gold_title = game.data_words.colony_titles[GOLD_TITLE];
    say_string(&mut line, &game.text_pool, gold_title);
    space_string(&mut line);
    say_my_bucks(&game.nations, i16::from(owner), &mut line);
    line
}

fn write_name_and_date(game: &Game, colony: i16, line: &mut [u8]) {
    let name = terminated_text(&game.colonies[colony as usize].0, NAME_OFFSET, COLONY_TITLE);
    append_text(line, name, COLONY_TITLE);
    period_string(line);
    space_string(line);
    let season = word_of(&game.data_words.seasons, game.header.season(), COLONY_TITLE);
    say_string(line, &game.text_pool, season);
    comma_string(line);
    say_number(line, game.header.year());
    period_string(line);
}

fn write_planning(game: &Game, colony: i16, owner: u8, line: &mut [u8]) {
    let pool = &game.text_pool;
    say_binary(
        line,
        i16::from(colony_byte(game, colony, PLANNING_FLAGS_OFFSET)),
    );
    space_string(line);
    for place in 0..PLANNING_COUNTS {
        let count = i16::from(colony_byte(game, colony, PLANNING_COUNTS_OFFSET + place) as i8);
        if place == WANTED_GOODS_PLACE {
            say_string(line, pool, goods_name_word(game, count));
        } else {
            say_number(line, count);
        }
        space_string(line);
    }
    say_string(line, pool, game.misc_words[MISC_LOCATION]);
    space_string(line);
    let column = i16::from(colony_byte(game, colony, X_OFFSET));
    let row = i16::from(colony_byte(game, colony, Y_OFFSET));
    let region = land_region_at(game, column, row);
    say_number(line, region);
    colon_string(line);
    say_number(line, i16::from(region_state(game, owner, region)));
}

/// The word for a kind of goods.
fn goods_name_word(game: &Game, goods: i16) -> i16 {
    if goods == NO_GOODS_WANTED {
        // BUG(1995) B77: no goods wanted reads the word before the goods' words.
        let [.., low, high] = game.data_tables.resource_values;
        return i16::from_le_bytes([low, high]);
    }
    word_of(&game.goods_name_words, goods, COLONY_TITLE)
}

fn colony_byte(game: &Game, colony: i16, offset: usize) -> u8 {
    let position = field_position::<Colony>(colony, offset);
    table_byte(&game.colonies, position, COLONY_TITLE)
}

/// The owner's state on a body of land, read by its place in the whole table as the original
/// reads it, so that a body of -1, the sea's, reads the end of the row before.
fn region_state(game: &Game, owner: u8, region: i16) -> u8 {
    let states = game.region_states.as_flattened();
    let position = i32::from(owner) * REGION_COUNT as i32 + i32::from(region);
    let state = usize::try_from(position)
        .ok()
        .and_then(|position| states.get(position));
    *state.unwrap_or_else(|| {
        panic!(
            "{COLONY_TITLE} reads byte {position} of a table that holds {}",
            states.len()
        )
    })
}

fn tax_rate(game: &Game, nation: i16) -> i8 {
    let position = field_position::<Nation>(nation, TAX_OFFSET);
    table_byte(&game.nations, position, EUROPE_TITLE) as i8
}

/// Panics, naming `routine`, for an entry outside the table: the original would read the
/// tables that lie beside it, and no routine has been shown to ask for one.
pub(crate) fn word_of(words: &[i16], entry: i16, routine: &str) -> i16 {
    let word = usize::try_from(entry)
        .ok()
        .and_then(|entry| words.get(entry));
    *word.unwrap_or_else(|| {
        panic!(
            "{routine} reads word {entry} of a table that holds {}",
            words.len()
        )
    })
}

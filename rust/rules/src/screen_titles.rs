//! The lines the Europe screen shows on its title bar.

use crate::current::set_europe;
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::nation::{Nation, TAX_OFFSET};
use crate::record::{field_position, table_byte};
use crate::screen_windows::EuropeWindow;
use crate::text::{
    append_text, comma_string, percent_string, period_string, say_number, say_string, space_string,
    strings, terminated_text, TERMINATOR,
};
use crate::treasury::say_my_bucks;
use crate::window_caption::{win_set_caption_1048_d48b, TitledWindow};

const EUROPE_TITLE: &str = "EuropeWin_DrawTitle";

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

fn tax_rate(game: &Game, nation: i16) -> i8 {
    let position = field_position::<Nation>(nation, TAX_OFFSET);
    table_byte(&game.nations, position, EUROPE_TITLE) as i8
}

/// Panics, naming `routine`, for an entry outside the table: the original would read the
/// tables that lie beside it, and no routine has been shown to ask for one.
fn word_of(words: &[i16], entry: i16, routine: &str) -> i16 {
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

//! Says where a square is, for a message: the European power whose place in Europe it is,
//! the high seas, the colony on it, or its column and row.

use crate::colony;
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map::on_map;
use crate::map_planes::{terrain_at, SEA_LANE};
use crate::map_searches::find_colony;
use crate::nation::EUROPEAN_NATION_COUNT;
use crate::numbered_units::EUROPE_SQUARE_OFFSET;
use crate::popup_text::PopupFonts;
use crate::stack_placing::Square;
use crate::text::{
    append_text, close_string, comma_string, open_string, say_number, say_string, terminated_text,
    TERMINATOR,
};
use crate::window_classes::ReportWindowParts;

const MISC_HIGH_SEAS: usize = 60;

/// Who is asking where a square is, and whether a sea lane is to be named as that power's
/// way to Europe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Asker {
    pub nation: i16,
    pub names_sea_lanes: bool,
}

/// The original's `say_where`: adds to the line where a square is. Off the map, that is
/// the asking power's place in Europe when the square's column, as a byte, is that place's,
/// and otherwise the high seas. A sea lane is the asking power's way to Europe when asked to
/// name sea lanes. Anywhere else the line is replaced by the name of the colony on the
/// square, or has the square's column and row added in parentheses; the colony found, or
/// -1, becomes the colony last asked for.
#[allow(clippy::too_many_arguments)]
pub fn say_where(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    line: &mut [u8],
    square: Square,
    asker: Asker,
    fonts: PopupFonts,
) {
    let Square { x, y } = square;
    if !on_map(game.map_size, x, y) {
        let word = match is_place_in_europe_of(asker.nation, x) {
            true => home_port_word(game, asker.nation),
            false => game.misc_words[MISC_HIGH_SEAS],
        };
        say_string(line, &game.text_pool, word);
        return;
    }
    if terrain_at(game, x, y) == i16::from(SEA_LANE) && asker.names_sea_lanes {
        let word = home_port_word(game, asker.nation);
        say_string(line, &game.text_pool, word);
        return;
    }
    let colony_found = find_colony(game, host, controls, report, x, y, fonts);
    game.current.colony_requested = colony_found;
    if colony_found >= 0 {
        let colony_record = &game.colonies[colony_found as usize];
        let name = terminated_text(&colony_record.0, colony::NAME_OFFSET, "say_where");
        line[0] = TERMINATOR;
        append_text(line, name, "say_where");
        return;
    }
    open_string(line);
    say_number(line, x);
    comma_string(line);
    say_number(line, y);
    close_string(line);
}

/// Only the low bytes of the column and of the power's place are compared.
fn is_place_in_europe_of(nation: i16, x: i16) -> bool {
    nation >= 0 && nation.wrapping_sub(EUROPE_SQUARE_OFFSET) as u8 == x as u8
}

fn home_port_word(game: &Game, nation: i16) -> i16 {
    assert!(
        (0..i16::from(EUROPEAN_NATION_COUNT)).contains(&nation),
        "say_where reads the home port of nation {nation} in a table that holds \
         {EUROPEAN_NATION_COUNT}"
    );
    game.data_words.home_ports[nation as usize]
}

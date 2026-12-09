//! The colony screen's menu of what the colony can build.

use crate::arithmetic::max_int_1010_e632;
use crate::colony::{Colony, HAMMERS_OFFSET};
use crate::colony_facts::{
    get_production_class, get_production_cost, get_production_name, has_building, ProductionClass,
};
use crate::game::Game;
use crate::host::WindowSystem;
use crate::popup::Popup;
use crate::popup_lists::popup_item;
use crate::record::{field_position, table_i16};
use crate::screen_windows::ColonyWindow;
use crate::text::{
    append_text, close_string, open_string, say_number, say_string, space_string, strings,
    terminated_text, TERMINATOR,
};

const ROUTINE: &str = "ColonyWin_build_list_add";

/// The construction item that stands for building nothing.
const NO_CONSTRUCTION: i16 = -1;
const LINE_BYTES: usize = 0x50;
const BEFORE_THE_COST: &[u8] = b"    ";
const NO_PRODUCTION_TITLE: usize = 5;
const MISC_COMPLETE: usize = 127;
const TOOLS: usize = 14;
const HAMMERS: usize = 16;

fn hammers_put_in(game: &Game, colony: i16) -> i16 {
    let position = field_position::<Colony>(colony, HAMMERS_OFFSET);
    table_i16(&game.colonies, position, ROUTINE)
}

fn capitalise(line: &mut [u8]) {
    let length = terminated_text(line, 0, ROUTINE).len();
    line[..length].make_ascii_uppercase();
}

fn append_amount(line: &mut [u8], game: &Game, amount: i16, goods_name: usize) {
    say_number(line, amount);
    space_string(line);
    say_string(line, &game.text_pool, game.goods_name_words[goods_name]);
}

/// A construction item's line: its name in capitals, then in brackets the hammers still to
/// put in, or that a building the colony has is complete, then in brackets any tools it
/// takes.
fn construction_line(game: &Game, colony: i16, item: i16) -> [u8; LINE_BYTES] {
    let class = get_production_class(item).class;
    let cost = get_production_cost(game, item);
    let mut line = [TERMINATOR; LINE_BYTES];
    append_text(&mut line, get_production_name(game, item), ROUTINE);
    capitalise(&mut line);
    space_string(&mut line);
    append_text(&mut line, BEFORE_THE_COST, ROUTINE);

    open_string(&mut line);
    let hammers_left =
        max_int_1010_e632(0, cost.hammers.wrapping_sub(hammers_put_in(game, colony)));
    let mut tools = cost.tools;
    if class == ProductionClass::Building && has_building(game, item) != 0 {
        say_string(&mut line, &game.text_pool, game.misc_words[MISC_COMPLETE]);
        tools = 0;
    } else {
        append_amount(&mut line, game, hammers_left, HAMMERS);
    }
    close_string(&mut line);

    if tools != 0 {
        open_string(&mut line);
        append_amount(&mut line, game, tools, TOOLS);
        close_string(&mut line);
    }
    line
}

/// The original's `ColonyWin_build_list_add`: adds a construction item to the colony
/// screen's menu of what to build, numbered one above the item, in the popup's font.
pub fn colony_win_build_list_add(
    game: &Game,
    system: &mut impl WindowSystem,
    colony_window: &ColonyWindow,
    popup: &mut Popup,
    item: i16,
) {
    let id = item.wrapping_add(1);
    let font = popup.font;
    if item == NO_CONSTRUCTION {
        let title_word = game.data_words.colony_titles[NO_PRODUCTION_TITLE];
        popup_item(
            system,
            popup,
            &font,
            strings(&game.text_pool, title_word),
            id,
        );
        return;
    }
    let line = construction_line(game, colony_window.colony, item);
    popup_item(system, popup, &font, terminated_text(&line, 0, ROUTINE), id);
}

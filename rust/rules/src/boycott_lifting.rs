//! Parliament's boycott of a good, lifted when the arrears are paid.

use crate::arithmetic::shift_left_in_sixteen_bits;
use crate::control_chain::Controls;
use crate::europe_keys::EuropeScreenParts;
use crate::europe_screen_redraw::europe_change_mode;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::market::europe_ask_price;
use crate::message_arguments::{popup_say, set_text_arg_i_1048_db6a, set_text_arg_l_1048_db8e};
use crate::nation::{
    is_played_by_a_person, Nation, BOYCOTTED_GOODS_OFFSET, GOLD_OFFSET, ROYAL_GOLD_OFFSET,
};
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_i16, table_i32, write_table_i16, write_table_i32};

use crate::text_dialogs::popm;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "free_boycott";

/// The arrears are this many times the price Europe asks for one unit of the goods.
const ARREARS_PER_PRICE: i16 = 500;

const NOTICE_TEXT: &[u8] = b"KISSUP";
const CANNOT_PAY_TEXT: &[u8] = b"KISSSORRY";
/// The figure that gives both messages.
const PARLIAMENT_FIGURE: i16 = 2;
/// The answer to the notice that pays the arrears.
const PAYING_ANSWER: i16 = 2;

const GOODS_SLOT: i16 = 0;
const NATION_SLOT: i16 = 1;
const AMOUNT_NUMBER: i16 = 0;

/// The original's `free_boycott`: lifts the current power's boycott of `goods`. A power the
/// computer plays has every boycott lifted at once, and is told it may go on. A person is
/// told the arrears and asked to pay them; paid, they leave the treasury for the crown's war
/// chest, the boycott of the goods is lifted and the Europe screen is drawn again. Either
/// way a person is told not to go on.
///
/// Panics, naming the routine, for a power past the four whose records the original writes.
#[allow(clippy::too_many_arguments)]
pub fn free_boycott(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    parts: EuropeScreenParts,
    fonts: PopupFonts,
    goods: i16,
) -> bool {
    let nation = game.current.nation;
    if !is_played_by_a_person(&game.nation_texts, nation, ROUTINE) {
        write_table_i16(&mut game.nations, boycott_position(nation), 0, ROUTINE);
        return true;
    }
    popup_say(game, GOODS_SLOT, game.goods_name_words[goods as usize]);
    popup_say(
        game,
        NATION_SLOT,
        game.data_words.home_ports[nation as usize],
    );
    let arrears = europe_ask_price(game, goods).wrapping_mul(ARREARS_PER_PRICE);
    set_text_arg_i_1048_db6a(&mut game.message_arguments, AMOUNT_NUMBER, arrears);
    let answer = popm(
        game,
        host,
        controls,
        report,
        NOTICE_TEXT,
        PARLIAMENT_FIGURE,
        fonts,
    );
    if answer != PAYING_ANSWER {
        return false;
    }
    let gold = table_i32(&game.nations, gold_position(nation), ROUTINE);
    if i32::from(arrears) > gold {
        set_text_arg_l_1048_db8e(&mut game.message_arguments, AMOUNT_NUMBER, gold);
        popm(
            game,
            host,
            controls,
            report,
            CANNOT_PAY_TEXT,
            PARLIAMENT_FIGURE,
            fonts,
        );
        return false;
    }
    pay_arrears(game, nation, goods, arrears);
    europe_change_mode(
        game,
        host,
        controls,
        report,
        parts.title,
        parts.view,
        parts.picture,
        parts.screen,
        fonts,
    );
    false
}

/// Moves the arrears from the power's treasury to the crown's war chest, with nothing to
/// keep either within any limit, and lifts the boycott of the goods.
fn pay_arrears(game: &mut Game, nation: i16, goods: i16, arrears: i16) {
    let arrears = i32::from(arrears);
    let gold = table_i32(&game.nations, gold_position(nation), ROUTINE);
    write_table_i32(
        &mut game.nations,
        gold_position(nation),
        gold.wrapping_sub(arrears),
        ROUTINE,
    );
    let war_chest_position = field_position::<Nation>(nation, ROYAL_GOLD_OFFSET);
    let war_chest = table_i32(&game.nations, war_chest_position, ROUTINE);
    write_table_i32(
        &mut game.nations,
        war_chest_position,
        war_chest.wrapping_add(arrears),
        ROUTINE,
    );
    let boycotted_goods = table_i16(&game.nations, boycott_position(nation), ROUTINE);
    let goods_bit = shift_left_in_sixteen_bits(1, goods) as i16;
    write_table_i16(
        &mut game.nations,
        boycott_position(nation),
        boycotted_goods & !goods_bit,
        ROUTINE,
    );
}

fn boycott_position(nation: i16) -> i32 {
    field_position::<Nation>(nation, BOYCOTTED_GOODS_OFFSET)
}

fn gold_position(nation: i16) -> i32 {
    field_position::<Nation>(nation, GOLD_OFFSET)
}

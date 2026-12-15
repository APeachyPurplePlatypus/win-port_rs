//! A treasure train brought home: cashed whole after independence, and before it carried
//! by the crown for a cut, if the power will pay it.

use crate::arithmetic::{max_int_1020_a887, min_int_1020_a8ad};
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::message_arguments::{
    popup_say, set_name_slot_1020_a94a, set_text_arg_char_1020_a973, set_text_arg_i_1020_a926,
    set_text_arg_u_1020_a9de,
};
use crate::named_lines::popup_country;
use crate::nation::{
    has_father, leader_name, Nation, GOLD_OFFSET, NET_TAKE_OFFSET, ROYAL_GOLD_OFFSET, TAX_OFFSET,
};
use crate::nation_words::get_adjective;
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_byte, table_i32, write_table_i32};
use crate::screen_titles::word_of;
use crate::shared_host::new_mood_with_one_host;
use crate::sound::{sound_play, MEETING_THE_KING};
use crate::text_dialogs::{popm, show_text_dialog_1020_aa02};
use crate::unit_facts::unit_record;
use crate::unit_removal::delete_unit;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "free_galleon2";

const GOLD_PER_TREASURE_POINT: u16 = 100;
const HERNAN_CORTES: i16 = 10;
const MOOD_OF_TREASURE: i16 = 2;
const TREASURE_FIGURE: i16 = 2;

const CASHED_TEXT: &[u8] = b"CASHTREASURE";
const OFFER_TEXT: &[u8] = b"KINGGALLEON2";
const OFFER_WITH_CORTES_TEXT: &[u8] = b"KINGGALLEON3";
const CARRIED_TEXT: &[u8] = b"LOOTCASH";

const OFFER_ACCEPTED: i16 = 1;

/// Without Cortes the crown asks twice the tax, and never less than this and the cut per
/// level of difficulty; with him the bare tax. Either way no more than the most.
const LEAST_CUT: i16 = 50;
const CUT_PER_LEVEL: i16 = 5;
const MOST_CUT: i16 = 90;
const PERCENT: i32 = 100;

const DIFFICULTY_SLOT: i16 = 0;
const LEADER_SLOT: i16 = 1;
const COUNTRY_SLOT: i16 = 2;
const ADJECTIVE_SLOT: i16 = 0;
const HOME_PORT_SLOT: i16 = 1;
const TAX_NUMBER: i16 = 0;
const TREASURE_NUMBER: i16 = 0;
const CUT_NUMBER: i16 = 1;
const KEPT_NUMBER: i16 = 2;

fn treasure_of(game: &Game, unit: i16) -> u16 {
    let points = unit_record(game, unit).specialty().0 as u8;
    u16::from(points).wrapping_mul(GOLD_PER_TREASURE_POINT)
}

fn add_to(game: &mut Game, nation: i16, offset: usize, amount: i32) {
    let position = field_position::<Nation>(nation, offset);
    let sum = table_i32(&game.nations, position, ROUTINE).wrapping_add(amount);
    write_table_i32(&mut game.nations, position, sum, ROUTINE);
}

fn tax_of(game: &Game, nation: i16) -> i8 {
    let position = field_position::<Nation>(nation, TAX_OFFSET);
    table_byte(&game.nations, position, ROUTINE) as i8
}

/// The crown's cut in percent.
fn cut(tax: i8, difficulty: i16, has_cortes: bool) -> i16 {
    let mut cut = i16::from(tax);
    if !has_cortes {
        cut = cut.wrapping_mul(2);
        cut = max_int_1020_a887(difficulty * CUT_PER_LEVEL + LEAST_CUT, cut);
    }
    min_int_1020_a8ad(MOST_CUT, cut)
}

/// Puts the crown's offer, and gives whether the power takes it.
fn is_offer_taken(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    nation: i16,
    has_cortes: bool,
    fonts: PopupFonts,
) -> bool {
    let difficulty = i16::from(game.header.difficulty());
    let difficulty_word = word_of(&game.difficulty_words, difficulty, ROUTINE);
    popup_say(game, DIFFICULTY_SLOT, difficulty_word);
    let leader = leader_name(&game.nation_texts, nation, ROUTINE);
    set_name_slot_1020_a94a(&mut game.message_arguments, LEADER_SLOT, &leader);
    popup_country(game, COUNTRY_SLOT, 0, nation);
    let tax = tax_of(game, nation);
    set_text_arg_char_1020_a973(&mut game.message_arguments, TAX_NUMBER, tax);
    let offer = if has_cortes {
        OFFER_WITH_CORTES_TEXT
    } else {
        OFFER_TEXT
    };
    sound_play(game, host, MEETING_THE_KING);
    show_text_dialog_1020_aa02(game, host, controls, report, offer, fonts) == OFFER_ACCEPTED
}

/// The original's `free_galleon2`: brings a treasure train's gold home, a hundred for each
/// point it carries, and removes the train. After independence it is cashed whole. Before
/// it the crown offers to carry it for its cut, and a power that turns the offer down keeps
/// the train standing; the cut goes to the crown's war chest.
#[allow(clippy::too_many_arguments)]
pub fn free_galleon2(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit: i16,
    nation: i16,
    fonts: PopupFonts,
) {
    let mut treasure = treasure_of(game, unit);
    if game.header.is_independence_declared() {
        set_text_arg_u_1020_a9de(&mut game.message_arguments, TREASURE_NUMBER, treasure);
        popm(
            game,
            host,
            controls,
            report,
            CASHED_TEXT,
            TREASURE_FIGURE,
            fonts,
        );
        new_mood_with_one_host(game, host, MOOD_OF_TREASURE);
    } else {
        let has_cortes = has_father(&game.nations, nation, HERNAN_CORTES);
        if !is_offer_taken(game, host, controls, report, nation, has_cortes, fonts) {
            return;
        }
        let difficulty = i16::from(game.header.difficulty());
        let cut = cut(tax_of(game, nation), difficulty, has_cortes);
        let carried = i32::from(treasure) * i32::from(cut) / PERCENT;
        set_text_arg_u_1020_a9de(&mut game.message_arguments, TREASURE_NUMBER, treasure);
        set_text_arg_i_1020_a926(&mut game.message_arguments, CUT_NUMBER, cut);
        treasure = treasure.wrapping_sub(carried as u16);
        set_text_arg_u_1020_a9de(&mut game.message_arguments, KEPT_NUMBER, treasure);
        let adjective = get_adjective(game, nation);
        popup_say(game, ADJECTIVE_SLOT, adjective);
        let home_port = word_of(&game.data_words.home_ports, nation, ROUTINE);
        popup_say(game, HOME_PORT_SLOT, home_port);
        new_mood_with_one_host(game, host, MOOD_OF_TREASURE);
        popm(
            game,
            host,
            controls,
            report,
            CARRIED_TEXT,
            TREASURE_FIGURE,
            fonts,
        );
        add_to(game, nation, ROYAL_GOLD_OFFSET, carried);
    }
    add_to(game, nation, GOLD_OFFSET, i32::from(treasure));
    add_to(game, nation, NET_TAKE_OFFSET, i32::from(treasure));
    delete_unit(game, unit);
}

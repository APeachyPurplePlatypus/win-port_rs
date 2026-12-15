//! The crown's grants of gold, each paid for with a rise in the tax.

use crate::arithmetic::max_int_1048_dd61;
use crate::control_chain::Controls;
use crate::europe_keys::EuropeScreenParts;
use crate::europe_screen_redraw::europe_change_mode;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::message_arguments::set_text_arg_i_1048_db6a;
use crate::nation::{is_played_by_a_person, Nation, GOLD_OFFSET, GRANTS_TAKEN_OFFSET, TAX_OFFSET};
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_byte, table_byte_mut, table_i32, write_table_i32};
use crate::tax_raising::raise_taxes;
use crate::text_dialogs::ask_text_resource;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "king_grant_funds";

/// The crown grants nothing to a power taxed at this rate or more.
const LEAST_TAX_REFUSED: i16 = 60;

const REFUSAL_TEXT: &[u8] = b"KINGNO";
const OFFER_TEXT: &[u8] = b"KINGFUND";
const TAX_TEXT: &[u8] = b"KINGTAX";
/// The answer to the offer that takes the grant.
const ACCEPTING_ANSWER: i16 = 1;
const AMOUNT_ARGUMENT: i16 = 0;

/// A grant is this many hundreds of gold, less the difficulty for a person and half the
/// grants taken, rounded up, and never less than one hundred.
const MOST_HUNDREDS_GRANTED: i16 = 6;
const LEAST_HUNDREDS_GRANTED: i16 = 1;
const GOLD_PER_HUNDRED: i16 = 100;
/// Each grant raises the tax by this, half the difficulty and the grants taken before.
const TAX_RISE_PER_GRANT: i16 = 5;

/// The original's `king_grant_funds`: the crown offers the current power gold, unless its
/// tax is already 60 or more, which a person is told. A person may refuse the offer; taken,
/// the gold goes to the treasury with nothing to keep it within any limit, the tax is raised
/// and the grant counted, and a person's Europe screen is drawn again.
pub fn king_grant_funds(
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
    parts: EuropeScreenParts,
    fonts: PopupFonts,
) {
    let nation = game.current.nation;
    let is_person = is_played_by_a_person(&game.nation_texts, nation, ROUTINE);
    if tax_rate(game, nation) >= LEAST_TAX_REFUSED {
        if is_person {
            ask_text_resource(game, host, controls, report, REFUSAL_TEXT, fonts);
        }
        return;
    }
    let grants_taken = i16::from(grants_taken(game, nation));
    let grant = grant_offered(game, is_person, grants_taken);
    set_text_arg_i_1048_db6a(&mut game.message_arguments, AMOUNT_ARGUMENT, grant);
    if is_person
        && ask_text_resource(game, host, controls, report, OFFER_TEXT, fonts) != ACCEPTING_ANSWER
    {
        return;
    }
    add_to_treasury(game, nation, grant);
    let half_the_difficulty = i16::from(game.header.difficulty() >> 1);
    let tax_rise = half_the_difficulty + grants_taken + TAX_RISE_PER_GRANT;
    raise_taxes(game, host, controls, report, TAX_TEXT, tax_rise, fonts);
    count_the_grant(game, nation);
    if is_person {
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
    }
}

/// The gold the crown offers, less for a person at a harder level and for each two grants
/// taken.
fn grant_offered(game: &Game, is_person: bool, grants_taken: i16) -> i16 {
    let difficulty = if is_person {
        i16::from(game.header.difficulty())
    } else {
        0
    };
    let hundreds = MOST_HUNDREDS_GRANTED - (difficulty + ((grants_taken + 1) >> 1));
    max_int_1048_dd61(LEAST_HUNDREDS_GRANTED, hundreds) * GOLD_PER_HUNDRED
}

fn tax_rate(game: &Game, nation: i16) -> i16 {
    let position = field_position::<Nation>(nation, TAX_OFFSET);
    i16::from(table_byte(&game.nations, position, ROUTINE) as i8)
}

fn grants_taken(game: &Game, nation: i16) -> u8 {
    let position = field_position::<Nation>(nation, GRANTS_TAKEN_OFFSET);
    table_byte(&game.nations, position, ROUTINE)
}

fn count_the_grant(game: &mut Game, nation: i16) {
    let position = field_position::<Nation>(nation, GRANTS_TAKEN_OFFSET);
    let grants_taken = table_byte_mut(&mut game.nations, position, ROUTINE);
    *grants_taken = grants_taken.wrapping_add(1);
}

fn add_to_treasury(game: &mut Game, nation: i16, grant: i16) {
    let position = field_position::<Nation>(nation, GOLD_OFFSET);
    let gold = table_i32(&game.nations, position, ROUTINE);
    write_table_i32(
        &mut game.nations,
        position,
        gold.wrapping_add(i32::from(grant)),
        ROUTINE,
    );
}

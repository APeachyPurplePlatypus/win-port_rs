//! A tribe making peace with a European power, and telling a person's power of it.

use crate::control_chain::Controls;
use crate::diplomacy::treaty_on;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::message_arguments::popup_say;
use crate::nation::{is_played_by_a_person, EUROPEAN_NATION_COUNT};
use crate::nation_words::{get_adjective, get_name};
use crate::popup_text::PopupFonts;
use crate::record::table_i16;
use crate::settlement::{SETTLEMENT_RECORD_BYTES, SETTLEMENT_TABLE_CAPACITY};
use crate::text_dialogs::popi;
use crate::tribe::{anger_position, CONTENT_BELOW};
use crate::window_classes::ReportWindowParts;

const PEACE_TERMS: i16 = 0x40;
const TRIBE_SLOT: i16 = 0;
const POWER_SLOT: i16 = 1;
const PEACE_MADE: &[u8] = b"INDIANPEACE";
const TRIBE_COMING: &[u8] = b"INDIANCOME";
const ROUTINE: &str = "indian_make_peace";

/// The original's `indian_make_peace`: `nation` and `tribe` add peace to the treaty each
/// holds with the other. A power played by a person is told so and, when the tribe is
/// content, that its people will come. Returns the power's treaty as it now is.
pub fn indian_make_peace(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    nation: i16,
    tribe: i16,
    fonts: PopupFonts,
) -> i16 {
    let treaty = treaty_on(
        &mut game.nations,
        &mut game.tribes,
        nation,
        tribe,
        PEACE_TERMS,
    );
    if !is_played_by_a_person(&game.nation_texts, nation, ROUTINE) {
        return treaty;
    }
    let tribe_index = tribe.wrapping_sub(i16::from(EUROPEAN_NATION_COUNT));
    popup_say(game, TRIBE_SLOT, get_name(game, tribe));
    popup_say(game, POWER_SLOT, get_name(game, nation));
    popi(game, host, controls, report, PEACE_MADE, tribe_index, fonts);
    // BUG(1995) B7: the anger looked up is that of the record numbered by the power with the
    // power numbered by the tribe, before the tribe table.
    if anger_read_with_the_arguments_reversed(game, nation, tribe) < CONTENT_BELOW {
        popup_say(game, TRIBE_SLOT, get_adjective(game, tribe));
        popi(
            game,
            host,
            controls,
            report,
            TRIBE_COMING,
            tribe_index,
            fonts,
        );
    }
    treaty
}

/// The word `pissed` reads when asked for the tribe record numbered by the power and its anger
/// with the power numbered by the tribe. Where that lies before the tribe table, it is read
/// from the end of the settlement table, which the original lays out just before it.
fn anger_read_with_the_arguments_reversed(game: &Game, nation: i16, tribe: i16) -> i16 {
    let record_named_by_the_power = nation.wrapping_sub(i16::from(EUROPEAN_NATION_COUNT));
    let position = anger_position(record_named_by_the_power, tribe);
    if position >= 0 {
        return table_i16(&game.tribes, position, ROUTINE);
    }
    let settlement_table_bytes = (SETTLEMENT_TABLE_CAPACITY * SETTLEMENT_RECORD_BYTES) as i32;
    table_i16(
        &game.settlements,
        settlement_table_bytes + position,
        ROUTINE,
    )
}

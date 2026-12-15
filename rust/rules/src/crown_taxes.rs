//! The crown's yearly move on a power's tax.

use crate::control_chain::Controls;
use crate::game::{Game, GameHeader};
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::nation::{Nation, TAX_OFFSET};
use crate::popup_text::PopupFonts;
use crate::random::rand_range;
use crate::record::{field_position, table_byte};
use crate::tax_raising::raise_taxes;
use crate::text_dialogs::ask_text_resource;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "king_adjust_tax";

const RAISE_TEXT: &[u8] = b"KINGRAISE";
const CUT_TEXT: &[u8] = b"KINGLOWER";
const NO_CHANGE_TEXT: &[u8] = b"KINGNOTHING";

/// A tax no higher than this is always raised.
const HIGHEST_TAX_ALWAYS_RAISED: i16 = 1;
/// The limit grows by a step every this many turns.
const TURNS_PER_LIMIT_STEP: i16 = 400;
/// A tax must stand this far above the limit before the crown leaves it be.
const MARGIN_ABOVE_THE_LIMIT: i16 = 5;
/// The largest cut, at the easiest level, is one less than this.
const CUT_CEILING: i16 = 5;

/// The original's `king_adjust_tax`: raises the current power's tax while it is low for the
/// turn and the level; above that, now and then cuts it, and otherwise says that nothing
/// changes.
pub fn king_adjust_tax(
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
    fonts: PopupFonts,
) {
    let difficulty = i16::from(game.header.difficulty());
    let tax = i16::from(current_tax(game));
    let limit = tax_limit(&game.header);
    if tax <= HIGHEST_TAX_ALWAYS_RAISED || tax <= as_tax(limit.wrapping_add(MARGIN_ABOVE_THE_LIMIT))
    {
        let raise = rand_range(&mut game.random, 1, difficulty).wrapping_mul(2);
        raise_taxes(game, host, controls, report, RAISE_TEXT, raise, fonts);
        return;
    }
    let is_cut =
        tax > as_tax(limit) && rand_range(&mut game.random, 1, difficulty.wrapping_add(1)) == 1;
    if !is_cut {
        ask_text_resource(game, host, controls, report, NO_CHANGE_TEXT, fonts);
        return;
    }
    let cut = rand_range(&mut game.random, 1, CUT_CEILING.wrapping_sub(difficulty)).wrapping_neg();
    raise_taxes(game, host, controls, report, CUT_TEXT, cut, fonts);
}

fn current_tax(game: &Game) -> i8 {
    let position = field_position::<Nation>(game.current.nation, TAX_OFFSET);
    table_byte(&game.nations, position, ROUTINE) as i8
}

/// The tax the crown counts as low: a step that grows with every second level of
/// difficulty, once for each span of `TURNS_PER_LIMIT_STEP` turns begun.
fn tax_limit(header: &GameHeader) -> i16 {
    let spans_begun = (header.turn_counter() / TURNS_PER_LIMIT_STEP).wrapping_add(1);
    let step = ((i16::from(header.difficulty()) >> 1) + 1) << 2;
    spans_begun.wrapping_mul(step)
}

/// The original compares the tax with the limit cut to a tax's byte.
fn as_tax(limit: i16) -> i16 {
    i16::from(limit as i8)
}

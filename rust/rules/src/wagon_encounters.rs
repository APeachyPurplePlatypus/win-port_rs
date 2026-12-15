//! A tribe meeting a wagon train: it may destroy the wagons, turn them away, or trade.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::message_arguments::popup_say;
use crate::nation_words::get_adjective;
use crate::popup_text::PopupFonts;
use crate::random::rand_range;
use crate::text_dialogs::{popi, popm};
use crate::tribe::pissed;
use crate::unit_removal::delete_unit;
use crate::village_trade::tribe_trade;
use crate::window_classes::ReportWindowParts;

/// The roll against the tribe's anger runs from nought to this.
const HIGHEST_ROLL: i16 = 500;
const TRIBE_SLOT: i16 = 0;
const KILLED: &[u8] = b"KILLWAGONS";
const KILLED_FIGURE: i16 = 3;
const SENT_AWAY: &[u8] = b"MADATWAGONS";
const GRUDGING: &[u8] = b"GRUDGEWAGONS";

/// The original's `tribe_hostile`: a wagon train of `nation` meets the current tribe. A
/// roll up to its anger with the nation destroys the wagons; up to twice its anger sends
/// them away; past that the tribe trades, grudgingly. Whether the wagons were destroyed.
#[allow(clippy::too_many_arguments)]
pub fn tribe_hostile(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit: i16,
    settlement: i16,
    nation: i16,
    tribe_nation: i16,
    fonts: PopupFonts,
) -> bool {
    let tribe = game.current.tribe_requested;
    let anger = pissed(&game.tribes, tribe, nation);
    let roll = rand_range(&mut game.random, 0, HIGHEST_ROLL);
    popup_say(game, TRIBE_SLOT, get_adjective(game, tribe_nation));
    if roll <= anger {
        popm(game, host, controls, report, KILLED, KILLED_FIGURE, fonts);
        delete_unit(game, unit);
        return true;
    }
    if anger.wrapping_mul(2) >= roll {
        popi(game, host, controls, report, SENT_AWAY, tribe, fonts);
        return false;
    }
    popi(game, host, controls, report, GRUDGING, tribe, fonts);
    tribe_trade(
        game,
        host,
        controls,
        report,
        unit,
        settlement,
        nation,
        tribe_nation,
        fonts,
    );
    false
}

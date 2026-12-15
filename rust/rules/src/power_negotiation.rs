//! Two computer-played European powers deciding between peace and war.

use crate::control_chain::Controls;
use crate::diplomacy::{get_treaty, is_enemy, treaty_off, treaty_on};
use crate::fortification::unfortify;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::message_arguments::popup_say;
use crate::nation_words::get_adjective;
use crate::popup_text::PopupFonts;
use crate::text_dialogs::popm;
use crate::window_classes::ReportWindowParts;

const AT_WAR: i16 = 0x20;
const AT_PEACE: i16 = 0x40;
/// A treaty mark that keeps two powers from talking at all.
const NOT_TALKING: i16 = 0x02;
/// Powers at war talk again one turn in this many, as the sum of the two powers and the
/// turn falls.
const TURNS_BETWEEN_TALKS_IN_WAR: i16 = 3;
const FIRST_SLOT: i16 = 0;
const SECOND_SLOT: i16 = 1;
const ANNOUNCER_FIGURE: i16 = 2;
const PEACE_SIGNED: &[u8] = b"SIGNTREATY";
const PEACE_CANCELLED: &[u8] = b"CANCELPEACE";
const WAR_DECLARED: &[u8] = b"DECLAREWAR";

/// The original's `negotiate_ai`: two European powers played by the computer meet. Before
/// independence, and unless they are at war and this is not a turn to talk, or either
/// refuses to talk, they make peace where neither would break with the other, and otherwise
/// end their peace or declare war. Each change is announced.
pub fn negotiate_ai(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    nation: i16,
    other_nation: i16,
    fonts: PopupFonts,
) {
    if game.header.is_independence_declared() {
        return;
    }
    let sum = nation
        .wrapping_add(other_nation)
        .wrapping_add(game.header.turn_counter());
    let is_a_turn_to_talk = sum % TURNS_BETWEEN_TALKS_IN_WAR == 0;
    if !is_a_turn_to_talk && treaty(game, nation, other_nation) & AT_WAR != 0 {
        return;
    }
    if treaty(game, nation, other_nation) & NOT_TALKING != 0
        || treaty(game, other_nation, nation) & NOT_TALKING != 0
    {
        return;
    }
    popup_say(game, FIRST_SLOT, get_adjective(game, nation));
    popup_say(game, SECOND_SLOT, get_adjective(game, other_nation));
    let wants_war = is_enemy(game, nation, other_nation) || is_enemy(game, other_nation, nation);
    if wants_war {
        end_the_peace(game, host, controls, report, nation, other_nation, fonts);
    } else {
        make_peace(game, host, controls, report, nation, other_nation, fonts);
    }
}

fn treaty(game: &Game, holder: i16, other_nation: i16) -> i16 {
    get_treaty(&game.nations, &game.tribes, holder, other_nation)
}

fn make_peace(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    nation: i16,
    other_nation: i16,
    fonts: PopupFonts,
) {
    let is_at_peace = treaty(game, nation, other_nation) & AT_PEACE != 0
        || treaty(game, other_nation, nation) & AT_PEACE != 0;
    if is_at_peace {
        return;
    }
    popm(
        game,
        host,
        controls,
        report,
        PEACE_SIGNED,
        ANNOUNCER_FIGURE,
        fonts,
    );
    treaty_on(
        &mut game.nations,
        &mut game.tribes,
        nation,
        other_nation,
        AT_PEACE,
    );
    unfortify(game, nation, other_nation);
    unfortify(game, other_nation, nation);
}

/// Only the first power's treaty is read: war already declared on one side stands.
fn end_the_peace(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    nation: i16,
    other_nation: i16,
    fonts: PopupFonts,
) {
    let is_at_peace = treaty(game, nation, other_nation) & AT_PEACE != 0;
    let is_at_war = treaty(game, nation, other_nation) & AT_WAR != 0;
    if is_at_war && !is_at_peace {
        return;
    }
    let announcement = if is_at_peace {
        PEACE_CANCELLED
    } else {
        WAR_DECLARED
    };
    popm(
        game,
        host,
        controls,
        report,
        announcement,
        ANNOUNCER_FIGURE,
        fonts,
    );
    treaty_off(
        &mut game.nations,
        &mut game.tribes,
        nation,
        other_nation,
        AT_PEACE,
    );
}

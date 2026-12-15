//! The command that finds a colony by the name the player types and centres the map on it.

use crate::colony;
use crate::control_chain::Controls;
use crate::current::set_colony;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_planes::site_get;
use crate::map_redraw::{game_brains_set_view_mode, set_center};
use crate::message_arguments::set_name_slot_1048_de36;
use crate::mini_map_highlight::MiniMapPicture;
use crate::nation::EUROPEAN_NATION_COUNT;
use crate::popup_asking::popup_ask;
use crate::popup_text::{PopupFonts, PopupText};
use crate::text::terminated_text;
use crate::text_dialogs::ask_text_resource;
use crate::window_classes::ReportWindowParts;
use crate::window_object::Menu;

const ROUTINE: &str = "find_city";
const ASKING_THE_NAME: &[u8] = b"FINDCITY";
const NO_SUCH_COLONY: &[u8] = b"NOCITY";
/// The longest name the player may type.
const LONGEST_NAME: i16 = 0x17;
const NAME_OFFERED: &[u8] = b"";
/// What the popup gives when the player names a colony rather than cancelling.
const NAMED: i16 = 0;
/// The bit of a square's site byte that says the first European nation has seen it; the
/// others follow it.
const SEEN_BY_THE_FIRST_NATION: u8 = 0x10;
const NAME_SLOT_OF_THE_TYPED_NAME: i16 = 0;
const CURSOR_LEFT_IN_PLACE: bool = false;

/// The original's `find_city`: asks the player for a colony's name and, for the first colony
/// of that name, ignoring case, that the viewing player may know of, views the map centred
/// on it; tells the player when there is none.
#[allow(clippy::too_many_arguments)]
pub fn find_city(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    mini_map: &MiniMapPicture,
    menu_owner: &Menu,
    fonts: PopupFonts,
) {
    let text = PopupText {
        name: ASKING_THE_NAME,
        chosen: LONGEST_NAME,
        typed: Some(NAME_OFFERED),
    };
    if popup_ask(game, host, controls, report, text, fonts) != NAMED {
        return;
    }
    let typed_name = terminated_text(&game.message_arguments.names, 0, ROUTINE).to_vec();
    if is_known_colony_found(game, &typed_name) {
        let (x, y) = current_colony_square(game);
        game_brains_set_view_mode(game, host, controls, report, mini_map, menu_owner, fonts);
        set_center(
            game,
            host,
            controls,
            report,
            x,
            y,
            CURSOR_LEFT_IN_PLACE,
            fonts,
        );
    } else {
        set_name_slot_1048_de36(
            &mut game.message_arguments,
            NAME_SLOT_OF_THE_TYPED_NAME,
            &typed_name,
        );
        ask_text_resource(game, host, controls, report, NO_SUCH_COLONY, fonts);
    }
}

/// Makes each colony current in turn until one of the name, known to the viewing player, is
/// found; whether one was.
fn is_known_colony_found(game: &mut Game, name: &[u8]) -> bool {
    for colony in 0..game.header.colony_count() {
        set_colony(game, colony);
        let record = &game.colonies[game.current.colony_record];
        let colony_name = terminated_text(&record.0, colony::NAME_OFFSET, ROUTINE);
        if colony_name.eq_ignore_ascii_case(name) && is_current_colony_known(game) {
            return true;
        }
    }
    false
}

/// Whether the viewing player may know of the current colony: a viewer that is no European
/// nation knows of every colony, a European one of those on squares it has seen, and every
/// viewer of all of them while the whole map is shown.
fn is_current_colony_known(game: &Game) -> bool {
    let viewer = game.header.view_nation();
    if viewer >= i16::from(EUROPEAN_NATION_COUNT) {
        return true;
    }
    let (x, y) = current_colony_square(game);
    let seen_bit = shifted_seen_bit(viewer);
    site_get(game, x, y) & seen_bit != 0 || game.header.is_whole_map_shown()
}

/// The bit of the site byte that says `viewer` has seen a square, as the original's 16-bit
/// shift on a 386 gives it: the count is taken modulo 32, and the byte keeps only the low
/// eight bits.
fn shifted_seen_bit(viewer: i16) -> u8 {
    let shift = u32::from(viewer as u16) % u32::BITS;
    (u32::from(SEEN_BY_THE_FIRST_NATION) << shift) as u8
}

fn current_colony_square(game: &Game) -> (i16, i16) {
    let record = &game.colonies[game.current.colony_record];
    (i16::from(record.x()), i16::from(record.y()))
}

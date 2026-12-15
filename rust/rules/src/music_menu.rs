//! The music menu, from which a person picks the tune to play.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::popup::Popup;
use crate::popup_closing::popup_dtor;
use crate::popup_lists::popup_hilite;
use crate::popup_making::popup_ctor;
use crate::popup_running::popup_run_thunk_1048_de13;
use crate::popup_text::PopupFonts;
use crate::sound::sound_play;
use crate::text_dialogs::{ask_text_resource, win_draw_text_default};
use crate::window_classes::ReportWindowParts;

const MUSIC_POPUP_BYTES: u16 = 0x800;
const MUSIC_MENU_TEXT: &[u8] = b"PICKMUSIC";
const NO_ITEM: i16 = 0;
const NO_TUNE: i16 = 0;
const NO_ANSWER: i16 = 0;

/// The tunes the menu lists one to an item, in the order of the items from the first.
const TUNES_OF_SINGLE_ITEMS: [i16; 11] = [
    0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x39, 0x38, 0x3b,
];

/// An item of the menu that asks for one of a group of tunes in a menu of its own.
struct TuneGroup {
    item: i16,
    text: &'static [u8],
    /// The tune before the one the group's first answer picks.
    tune_before_first: i16,
    /// The answers after which the group passes over one tune.
    answers_before_gap: i16,
    /// The tunes that, playing, mark the group's item as the one playing.
    tunes_marking_it: &'static [i16],
}

const NO_GAP: i16 = i16::MAX;

/// The groups of tunes: of independence, of war and of the natives. The natives' pass over
/// tune 0x34, which marks no item.
const TUNE_GROUPS: [TuneGroup; 3] = [
    TuneGroup {
        item: 12,
        text: b"PICKINDEPENDENCE",
        tune_before_first: 0x28,
        answers_before_gap: NO_GAP,
        tunes_marking_it: &[0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d],
    },
    TuneGroup {
        item: 13,
        text: b"PICKMILITARY",
        tune_before_first: 0x2d,
        answers_before_gap: NO_GAP,
        tunes_marking_it: &[0x2e, 0x2f, 0x30, 0x31],
    },
    TuneGroup {
        item: 14,
        text: b"PICKINDIAN",
        tune_before_first: 0x31,
        answers_before_gap: 2,
        tunes_marking_it: &[0x32, 0x33, 0x35, 0x36],
    },
];

/// The menu item that stands for the tune, or none.
fn menu_item_of_tune(tune: i16) -> i16 {
    if let Some(index) = TUNES_OF_SINGLE_ITEMS
        .iter()
        .position(|&single| single == tune)
    {
        return index as i16 + 1;
    }
    TUNE_GROUPS
        .iter()
        .find(|group| group.tunes_marking_it.contains(&tune))
        .map_or(NO_ITEM, |group| group.item)
}

/// The tune a group's answer picks, or none for no answer. A cancelled menu answers below
/// nought, and picks the tune that many before the group's first.
fn tune_of_group_answer(group: &TuneGroup, answer: i16) -> i16 {
    if answer == NO_ANSWER {
        return NO_TUNE;
    }
    let passed_over = i16::from(answer > group.answers_before_gap);
    answer
        .wrapping_add(passed_over)
        .wrapping_add(group.tune_before_first)
}

/// The tune the menu item picks, asking for it in the group's menu where the item is a
/// group's; none for an item past the last.
fn tune_of_item(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    item: i16,
    fonts: PopupFonts,
) -> i16 {
    if let Some(&tune) = TUNES_OF_SINGLE_ITEMS.get(item as usize - 1) {
        return tune;
    }
    let Some(group) = TUNE_GROUPS.iter().find(|group| group.item == item) else {
        return NO_TUNE;
    };
    let answer = ask_text_resource(game, host, controls, report, group.text, fonts);
    tune_of_group_answer(group, answer)
}

/// The original's `game_menu_music`: lists the tunes with the one playing marked, and
/// plays the one the person picks, from a further menu where the item is a group of tunes.
pub fn game_menu_music(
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
    let mut popup = Popup::default();
    popup_ctor(
        host,
        &mut popup,
        MUSIC_POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    let item_playing = menu_item_of_tune(game.current_tune);
    win_draw_text_default(
        game,
        host,
        controls,
        report,
        &mut popup,
        MUSIC_MENU_TEXT,
        item_playing - 1,
        fonts,
    );
    if item_playing != NO_ITEM {
        popup_hilite(&mut popup, item_playing, 1);
    }
    let item = popup_run_thunk_1048_de13(game, host, controls, &mut popup, report);
    if item > 0 {
        let tune = tune_of_item(game, host, controls, report, item, fonts);
        if tune != NO_TUNE {
            game.current_tune = tune;
            sound_play(game, host, tune as u16);
        }
    }
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
}

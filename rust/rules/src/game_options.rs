//! The game's options, its sound and the debugging displays a person turns on and off.

use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::music::{load_tray, sound_queue};
use crate::popup::Popup;
use crate::popup_closing::popup_dtor;
use crate::popup_lists::{popup_get_check, popup_set_check};
use crate::popup_making::popup_ctor;
use crate::popup_running::popup_run_thunk_1048_de13;
use crate::popup_text::PopupFonts;
use crate::sound::{sound_play, STOP_MUSIC};
use crate::text_dialogs::show_text_dialog_1048_e35c;
use crate::window_classes::ReportWindowParts;

const OPTIONS_POPUP_BYTES: u16 = 0x800;
const GAME_OPTIONS_TEXT: &[u8] = b"GAMEOPTIONS";
const DEBUG_OPTIONS_TEXT: &[u8] = b"DEBUGOPTIONS";
const SOUND_OPTIONS_TEXT: &[u8] = b"SOUNDOPTIONS";

/// A game flag a check box shows: checked while the flag is set, or, for a flag that turns
/// something off, while it is clear.
#[derive(Clone, Copy)]
struct FlagBox {
    flag: u16,
    is_checked_while_clear: bool,
}

impl FlagBox {
    const fn set(flag: u16) -> FlagBox {
        FlagBox {
            flag,
            is_checked_while_clear: false,
        }
    }

    const fn clear(flag: u16) -> FlagBox {
        FlagBox {
            flag,
            is_checked_while_clear: true,
        }
    }

    fn is_checked(self, flags: u16) -> bool {
        (flags & self.flag != 0) != self.is_checked_while_clear
    }
}

/// The game flag each check box shows, in the order of the boxes: the natives' moves shown,
/// the foreign powers' moves shown, fast piece slides, end of turn, autosave, combat
/// analysis, the water's colours cycling, and the tutorial.
const FLAG_OF_EACH_BOX: [FlagBox; 8] = [
    FlagBox::set(0x8000),
    FlagBox::set(0x4000),
    FlagBox::set(0x1000),
    FlagBox::set(0x0800),
    FlagBox::set(0x0400),
    FlagBox::set(0x0200),
    FlagBox::clear(0x0100),
    FlagBox::set(0x0080),
];
const EVERY_OPTION_FLAG: u16 = 0xdf80;
const DEBUG_DISPLAYS: i16 = 7;

/// The original's `game_menu_options`: shows the game's options as check boxes, and sets
/// the game flags from the boxes as the person leaves them.
pub fn game_menu_options(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let mut popup = start_options_popup(game, host, controls, report, GAME_OPTIONS_TEXT, fonts);
    let flags_before = game.header.game_flags() as u16;
    for (check_box, flag_box) in (0..).zip(FLAG_OF_EACH_BOX) {
        let is_checked = flag_box.is_checked(flags_before);
        popup_set_check(&mut popup, check_box, i16::from(is_checked));
    }
    popup_run_thunk_1048_de13(game, host, controls, &mut popup, report);
    let mut flags = game.header.game_flags() as u16 & !EVERY_OPTION_FLAG;
    for (check_box, flag_box) in (0..).zip(FLAG_OF_EACH_BOX) {
        let is_checked = popup_get_check(&popup, check_box) != 0;
        if is_checked != flag_box.is_checked_while_clear {
            flags |= flag_box.flag;
        }
    }
    game.header.set_game_flags(flags as i16);
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
}

/// A sound setting a check box shows, and the hint flag the game keeps it in as well.
struct SoundBox {
    setting: fn(&mut Game) -> &mut i16,
    hint_flag: i16,
}

/// The sound settings in the order of their boxes: tunes, the music of events, and sounds.
const SOUND_BOXES: [SoundBox; 3] = [
    SoundBox {
        setting: |game| &mut game.background_music_on,
        hint_flag: 0x2,
    },
    SoundBox {
        setting: |game| &mut game.event_music_on,
        hint_flag: 0x4,
    },
    SoundBox {
        setting: |game| &mut game.sound_effects_on,
        hint_flag: 0x8,
    },
];

/// The original's `game_menu_sound`: shows the three sound settings as check boxes and
/// keeps them as the person leaves them, in the hint flags as well. Tunes turned on start
/// the game's disc where it was not noted in the drive; any setting off stops the music.
pub fn game_menu_sound(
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
    let mut popup = start_options_popup(game, host, controls, report, SOUND_OPTIONS_TEXT, fonts);
    for (check_box, sound_box) in (0..).zip(&SOUND_BOXES) {
        popup_set_check(&mut popup, check_box, *(sound_box.setting)(game));
    }
    popup_run_thunk_1048_de13(game, host, controls, &mut popup, report);
    let mut hint_flags = game.header.hint_flags();
    for (check_box, sound_box) in (0..).zip(&SOUND_BOXES) {
        let is_on = popup_get_check(&popup, check_box);
        *(sound_box.setting)(game) = is_on;
        hint_flags &= !sound_box.hint_flag;
        if is_on != 0 {
            hint_flags |= sound_box.hint_flag;
        }
    }
    game.header.set_hint_flags(hint_flags);
    if game.background_music_on != 0 && sound_queue(game) == 0 {
        load_tray(game);
    }
    let is_any_sound_off = SOUND_BOXES
        .iter()
        .any(|sound_box| *(sound_box.setting)(game) == 0);
    if is_any_sound_off {
        sound_play(game, host, STOP_MUSIC);
    }
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
}

/// The original's `game_menu_debug`: shows the seven debugging displays as check boxes,
/// and turns on just those whose boxes the person leaves checked.
pub fn game_menu_debug(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let mut popup = start_options_popup(game, host, controls, report, DEBUG_OPTIONS_TEXT, fonts);
    for display in 0..DEBUG_DISPLAYS {
        popup_set_check(&mut popup, display, (1 << display) & game.debug_flags);
    }
    popup_run_thunk_1048_de13(game, host, controls, &mut popup, report);
    game.debug_flags = 0;
    for display in 0..DEBUG_DISPLAYS {
        if popup_get_check(&popup, display) != 0 {
            game.debug_flags |= 1 << display;
        }
    }
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
}

fn start_options_popup(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    text: &[u8],
    fonts: PopupFonts,
) -> Popup {
    let mut popup = Popup::default();
    popup_ctor(
        host,
        &mut popup,
        OPTIONS_POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    show_text_dialog_1048_e35c(game, host, controls, report, &mut popup, text, fonts);
    popup
}

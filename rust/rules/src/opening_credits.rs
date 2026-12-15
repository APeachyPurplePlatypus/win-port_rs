//! The credits of the opening, each brought up on the lower band of the scene when the
//! scroll reaches its start and taken down when it reaches its end.

use crate::drawing::Sprite;
use crate::host::Drawing;
use crate::opening::Opening;
use crate::screen_area::Rect;

/// When a credit comes up and goes, by the opening's scroll.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CreditCue {
    pub start: i16,
    pub end: i16,
}

/// The start that marks the end of the credits.
pub const END_OF_CREDITS: i16 = -1;

const SHOWN: i8 = 1;
const NOT_SHOWN: i8 = 0;

/// The lower band of the window, on which a credit is shown.
pub(crate) const CREDIT_BAND: Rect = Rect {
    left: 0,
    top: 0x17c,
    right: 0x280,
    bottom: 0x1e0,
};
/// The part of the scene that keeps the lower band with no credit on it.
pub(crate) const BAND_WITHOUT_CREDIT: Rect = Rect {
    left: 0x500,
    top: 0x17c,
    right: 0x780,
    bottom: 0x1e0,
};
const BANNER_X: i16 = 0x140;
const BANNER_Y: i16 = 0x1bd;

/// The original's `Opening_DoCredits`: when no credit is up and the scroll has reached the
/// next credit's start, draws its banner on the scene's lower band and shows the band.
///
/// Panics for a credit past those the game lists, or past the banners, which the original
/// reads from whatever follows them.
pub fn opening_do_credits(opening: &mut Opening, host: &mut impl Drawing) {
    const ROUTINE: &str = "Opening_DoCredits";
    let cue = credit_cue(opening, ROUTINE);
    if cue.start == END_OF_CREDITS || opening.credit_shown != NOT_SHOWN {
        return;
    }
    if cue.start != opening.scroll {
        return;
    }
    opening.credit_shown = SHOWN;
    host.draw_sprite(
        credit_banner(opening, ROUTINE),
        &opening.scene,
        BANNER_X,
        BANNER_Y,
    );
    host.copy_to_screen(
        &opening.scene,
        &opening.window.screen,
        &CREDIT_BAND,
        &CREDIT_BAND,
    );
    host.copy_to_port(
        &opening.scene,
        &opening.window.port,
        &CREDIT_BAND,
        &CREDIT_BAND,
    );
}

/// The original's `Opening_UnDoCredits`: when a credit is up and the scroll has reached its
/// end, puts the lower band back without it, shows the band and counts on to the next.
///
/// Panics for a credit past those the game lists, which the original reads from whatever
/// follows them.
pub fn opening_un_do_credits(opening: &mut Opening, host: &mut impl Drawing) {
    if opening.credit_shown != SHOWN {
        return;
    }
    if credit_cue(opening, "Opening_UnDoCredits").end != opening.scroll {
        return;
    }
    host.copy_to_port(
        &opening.scene,
        &opening.scene,
        &BAND_WITHOUT_CREDIT,
        &CREDIT_BAND,
    );
    host.copy_to_port(
        &opening.scene,
        &opening.window.port,
        &CREDIT_BAND,
        &CREDIT_BAND,
    );
    host.copy_to_screen(
        &opening.scene,
        &opening.window.screen,
        &CREDIT_BAND,
        &CREDIT_BAND,
    );
    opening.credit_shown = NOT_SHOWN;
    opening.credit_index = opening.credit_index.wrapping_add(1);
}

fn credit_cue(opening: &Opening, routine: &str) -> CreditCue {
    usize::try_from(opening.credit_index)
        .ok()
        .and_then(|index| opening.credit_cues.get(index))
        .copied()
        .unwrap_or_else(|| {
            panic!(
                "{routine} reads credit {} of the {} the game lists",
                opening.credit_index,
                opening.credit_cues.len()
            )
        })
}

fn credit_banner<'a>(opening: &'a Opening, routine: &str) -> &'a Sprite {
    usize::try_from(opening.credit_index)
        .ok()
        .and_then(|index| opening.credit_banners.get(index))
        .unwrap_or_else(|| {
            panic!(
                "{routine} draws banner {} of the {} the opening has",
                opening.credit_index,
                opening.credit_banners.len()
            )
        })
}

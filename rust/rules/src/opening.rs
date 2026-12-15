//! The opening animation's window, and redrawing it.

use crate::drawing::{Port, Sprite};
use crate::game::Game;
use crate::host::{CdPlayer, Drawing, SoundPlayer};
use crate::opening_credits::CreditCue;
use crate::opening_monsters::{MonsterEvent, MonsterSlot};
use crate::screen_area::{Point, Rect};
use crate::sound::sound_play;
use crate::system_resources::ResourceRef;
use crate::window_making::GameWindowParts;
use crate::window_ref::ColorTable;

pub const MONSTER_SLOT_COUNT: usize = 7;
pub const TIMED_MONSTER_FRAMES: usize = 8;
pub const MONSTER1_FRAMES: usize = 0xd;
pub const MONSTER2_FRAMES: usize = 0x10;
pub const MONSTER3_FRAMES: usize = 0xe;
pub const MONSTER4_FRAMES: usize = 0x16;
pub const MONSTER5_FRAMES: usize = 0xb;
pub const MONSTER6_FRAMES: usize = 0xd;
pub const CREDIT_BANNER_COUNT: usize = 0x15;
pub const SAILING_FRAMES: usize = 8;
pub const STOPPING_FRAMES: usize = 0x12;
pub const ANCHORED_FRAMES: usize = 0x36;

/// The parts of the opening window that its routines use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opening {
    /// The window: its own port, which the scene is copied onto, and its screen part, onto
    /// which the scene is copied while it pans.
    pub window: GameWindowParts,
    /// The port the scene is drawn on.
    pub scene: Port,
    /// What the ship last covered on the scene, kept to be put back.
    pub behind_ship: Port,
    /// The area of `behind_ship` that holds what the ship covered.
    pub behind_ship_area: Rect,
    /// The area of the scene the ship covered.
    pub ship_area: Rect,
    /// When each credit comes up and goes, as the game's resource lists them, the last with
    /// a start of [`END_OF_CREDITS`](crate::opening_credits::END_OF_CREDITS).
    pub credit_cues: Vec<CreditCue>,
    pub credit_banners: [Sprite; CREDIT_BANNER_COUNT],
    /// The credit that is up, or the next to come up.
    pub credit_index: i16,
    /// Set while a credit is up.
    pub credit_shown: i8,
    /// The places the ship sails through, as the game's resource lists them, the last
    /// with a place across below nought.
    pub ship_path: Vec<Point>,
    /// The frame of the ship's picture drawn next.
    pub frame: i16,
    /// Where the ship stops at the end of its path.
    pub ship_stopped_at: Point,
    /// The ticks at which the finished title screen ends the opening.
    pub title_deadline: i32,
    pub logo: Sprite,
    pub sailing_frames: [Sprite; SAILING_FRAMES],
    pub stopping_frames: [Sprite; STOPPING_FRAMES],
    pub anchored_frames: [Sprite; ANCHORED_FRAMES],
    /// The events as the game's resource lists them, the last with a time of
    /// [`END_OF_EVENTS`](crate::opening_monsters::END_OF_EVENTS).
    pub monster_events: Vec<MonsterEvent>,
    pub scroll: i16,
    pub monster_slots: [MonsterSlot; MONSTER_SLOT_COUNT],
    pub timed_monster: [Sprite; TIMED_MONSTER_FRAMES],
    pub monster1: [Sprite; MONSTER1_FRAMES],
    pub monster2: [Sprite; MONSTER2_FRAMES],
    pub monster3: [Sprite; MONSTER3_FRAMES],
    pub monster4: [Sprite; MONSTER4_FRAMES],
    pub monster5: [Sprite; MONSTER5_FRAMES],
    pub monster6: [Sprite; MONSTER6_FRAMES],
    /// Which part of the opening is playing: [`NOT_STARTED`] while the window is made,
    /// then the ship's voyage, up to [`LAST_SCENE`].
    pub state: i16,
    /// Set when the player asks to skip the opening.
    pub skip: i8,
    /// Set when the opening has ended.
    pub sequence_done: i8,
    /// The ship's picture last drawn, where there is one.
    pub ship_sprite: Option<Sprite>,
    pub ship_x: i16,
    pub ship_y: i16,
    pub sound_played: bool,
    /// The colours the scene's picture was loaded with.
    pub colors: ColorTable,
    /// The game's resources the window holds while it is open.
    pub resources: OpeningResources,
}

/// The game's resources the opening holds: the tables of the ship's path, of the credits'
/// times and places, and of the creatures' events.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpeningResources {
    pub ship_path: ResourceRef,
    pub credit_times: ResourceRef,
    pub credit_spots: ResourceRef,
    pub monster_events: ResourceRef,
}

/// The opening's state while its window is still being made.
pub const NOT_STARTED: i16 = -1;
/// The opening's state once the title screen is put together, after the ship's voyage.
pub const TITLE_SCREEN_SCENE: i16 = 3;
/// The opening's state once the ship has arrived.
pub const LAST_SCENE: i16 = 4;
pub(crate) const SET: i8 = 1;

/// The scroll at which the title band has come fully into view.
const SCROLL_IN_VIEW: i16 = 0x500;
const BANDS_LEFT: i16 = 0;
const BANDS_WIDTH: i16 = 0x280;
const TITLE_BAND_TOP: i16 = 0x38;
const LOWER_BAND_TOP: i16 = 0x17b;
const LOWER_BAND_BOTTOM: i16 = 0x1e0;
const TITLE_BAND: Rect = Rect {
    left: BANDS_LEFT,
    top: TITLE_BAND_TOP,
    right: BANDS_WIDTH,
    bottom: LOWER_BAND_TOP,
};
const LOWER_BAND: Rect = Rect {
    left: BANDS_LEFT,
    top: LOWER_BAND_TOP,
    right: BANDS_WIDTH,
    bottom: LOWER_BAND_BOTTOM,
};
pub(crate) const OPENING_TUNE: u16 = 0x25;
/// How far the scene scrolls each time it pans.
const PAN_STEP: i16 = 2;

/// How far the scene is still to scroll before the title band is in view.
fn scroll_left(opening: &Opening) -> i16 {
    if opening.scroll <= SCROLL_IN_VIEW {
        SCROLL_IN_VIEW.wrapping_sub(opening.scroll)
    } else {
        0
    }
}

/// The title band of the scene, `shift` across.
fn title_band_scrolled_by(shift: i16) -> Rect {
    Rect {
        left: shift,
        right: shift.wrapping_add(BANDS_WIDTH),
        ..TITLE_BAND
    }
}

/// The original's `Opening_DoPan`: until the title screen is put together, copies the
/// title band, as far as it has scrolled, onto the window; then scrolls the scene on.
pub fn opening_do_pan(opening: &mut Opening, host: &mut impl Drawing) {
    if opening.state < TITLE_SCREEN_SCENE {
        let title_band_scrolled = title_band_scrolled_by(scroll_left(opening));
        host.copy_to_screen(
            &opening.scene,
            &opening.window.screen,
            &title_band_scrolled,
            &TITLE_BAND,
        );
    }
    opening.scroll = opening.scroll.wrapping_add(PAN_STEP);
}

/// The original's `Opening_UnDoShip`: puts back on the scene what the ship last covered.
pub fn opening_un_do_ship(opening: &Opening, host: &mut impl Drawing) {
    host.copy_to_port(
        &opening.behind_ship,
        &opening.scene,
        &opening.behind_ship_area,
        &opening.ship_area,
    );
}

/// The original's `Opening_RefreshUpdatePort`: copies the title band, as far as it has
/// scrolled, and the lower band onto the window, draws the ship over them where there is
/// one, and plays the opening's tune unless it has been played.
pub fn opening_refresh_update_port(
    game: &mut Game,
    opening: &Opening,
    host: &mut (impl Drawing + CdPlayer + SoundPlayer),
) {
    let shift = scroll_left(opening);
    host.copy_to_port(
        &opening.scene,
        &opening.window.port,
        &title_band_scrolled_by(shift),
        &TITLE_BAND,
    );
    host.copy_to_port(
        &opening.scene,
        &opening.window.port,
        &LOWER_BAND,
        &LOWER_BAND,
    );
    if let Some(ship) = &opening.ship_sprite {
        host.draw_sprite(
            ship,
            &opening.window.port,
            opening.ship_x.wrapping_sub(shift),
            opening.ship_y,
        );
    }
    if !opening.sound_played {
        sound_play(game, host, OPENING_TUNE);
    }
}

/// A key or a click during the opening: ends it in its last scene, and otherwise skips to
/// that scene, redrawing the window at once.
fn skip_or_end_opening(
    game: &mut Game,
    opening: &mut Opening,
    host: &mut (impl Drawing + CdPlayer + SoundPlayer),
) {
    match opening.state {
        NOT_STARTED => {}
        LAST_SCENE => opening.sequence_done = SET,
        _ => {
            opening.skip = SET;
            opening_refresh_update_port(game, opening, host);
        }
    }
}

/// The original's `Opening_OpeningKeys`: a key pressed during the opening skips it, or
/// ends it in its last scene.
pub fn opening_opening_keys(
    game: &mut Game,
    opening: &mut Opening,
    host: &mut (impl Drawing + CdPlayer + SoundPlayer),
) {
    skip_or_end_opening(game, opening, host);
}

/// The original's `Opening_OpeningMouse`: a click during the opening skips it, or ends it
/// in its last scene.
pub fn opening_opening_mouse(
    game: &mut Game,
    opening: &mut Opening,
    host: &mut (impl Drawing + CdPlayer + SoundPlayer),
) {
    skip_or_end_opening(game, opening, host);
}

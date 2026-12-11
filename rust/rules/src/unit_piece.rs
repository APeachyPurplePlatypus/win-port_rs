//! A unit's picture with its flag, the letter on the flag telling the unit's state.

use crate::drawing::Port;
use crate::drawn_icons::{draw_sprite_with_shadow, icon, WITH_PICTURE, WITH_SHADOW};
use crate::game::{Game, FLAG_ART_COUNT};
use crate::host::Drawing;
use crate::icon::pick_ship_in_chain;
use crate::map::on_map;
use crate::map_window::map_draw_unit_marks;
use crate::nation::{NationControl, EUROPEAN_NATION_COUNT};
use crate::unit::{Orders, Unit, UnitKind};
use crate::unit_facts::{is_ship, unit_record};
use crate::unit_type::{unit_type_byte, DEFENCE_OFFSET};

const ROUTINE: &str = "PieceDraw";
const NO_PORT_ROUTINE: &str = "PieceDraw_noport";

/// Asks for the first ship on the unit's square to be shown in its place.
const SHIP_WANTED: i16 = 0x40;
/// A picture drawn whole, as the original's sprites are by default.
const WHOLE_SIZE: (i16, i16) = (1, 1);
const BOYCOTT_SCALE: (i16, i16) = (7, 8);

/// The colour the scratch port is cleared to, and left out of the picture cut from it.
const SCRATCH_BACKGROUND: u8 = 0x31;
/// The colour of a flag that becomes the nation's colour.
const FLAG_COLOR_TO_REPLACE: u8 = 0x51;
/// A hidden privateer flies a black flag.
const HIDDEN_FLAG_COLOR: u8 = 0;
/// Where the unit stands in the scratch port, and how much of the port is cut out.
const UNIT_ACROSS: i16 = 0x10;
const PIECE_SIZE: i16 = 0x20;
const FLAG_WIDTH: i16 = 12;
const FLAG_HEIGHT: i16 = 13;

/// A part `draw_sprite_with_shadow` does not draw: these pictures get no shadow.
const NO_PART: i16 = 8;
const PICTURES_WITHOUT_SHADOW: [i16; 3] = [6, 0xf, 0x10];

const PIECE_WITH_BOYCOTT: i16 = 0x64;
const BOYCOTT_PICTURE: i16 = 56;
const BOYCOTT_DOWN: i16 = 4;

const HIDDEN_LETTER: u8 = b'X';
const UNKNOWN_MISSION_LETTER: u8 = b'E';
const LONG_REPAIR_LETTER: u8 = b'+';

/// The original's `PieceInit`: makes the flag a unit's picture is drawn with, in the
/// scratch port's background colour, and the port the picture is put together in.
pub fn piece_init(game: &mut Game, host: &mut impl Drawing) {
    host.init_sprite_sized(
        &mut game.flag_sprite,
        FLAG_WIDTH,
        FLAG_HEIGHT,
        SCRATCH_BACKGROUND,
    );
    host.init_port_sized(&mut game.icon_port, PIECE_SIZE, PIECE_SIZE);
}
/// From this many turns on, a repair is shown as `+` rather than its count.
const LONG_REPAIR_TURNS: i16 = 10;
/// A mission byte from this value on is shown as `E`.
const FIRST_UNKNOWN_MISSION: u8 = 0x80;
/// The debug option that shows the mission a computer nation's unit is on.
const SHOW_COMPUTER_MISSIONS: i16 = 0x08;

/// The letters with a flag of their own, by the number of the flag. Any other letter
/// flies flag nought.
const FLAG_LETTERS: [u8; FLAG_ART_COUNT] = *b"-STGLFBPR+X0123456";

/// What the flag says about a unit, and whether the unit hides its nation.
struct Status {
    letter: u8,
    is_hidden: bool,
}

/// A unit's picture with its flag, put together in the scratch port and cut out into the
/// game's icon sprite.
struct ComposedPiece {
    /// The picture of the unit shown, drawn under the piece for its shadow.
    unit_picture: i16,
    is_damaged: bool,
}

/// The original's `PieceDraw`: draws a unit's picture with its flag on a drawing port.
///
/// The original also takes a width to centre the picture in; what it worked out from it
/// was replaced before it was used.
#[allow(clippy::too_many_arguments)]
pub fn piece_draw(
    game: &mut Game,
    drawing: &mut impl Drawing,
    port: &Port,
    unit_index: i16,
    flags: i16,
    x: i16,
    y: i16,
    mode: i16,
) {
    let scale_before = drawing.sprite_scale();
    drawing.set_sprite_scale(WHOLE_SIZE.0, WHOLE_SIZE.1);
    let piece = compose_piece(game, drawing, unit_index, flags, ROUTINE);
    drawing.set_sprite_scale(scale_before.0, scale_before.1);

    let unit_picture = icon(game, piece.unit_picture, ROUTINE);
    let shadow = shadow_parts(piece.unit_picture);
    draw_sprite_with_shadow(game, drawing, port, unit_picture, x, y, shadow);
    draw_sprite_with_shadow(game, drawing, port, &game.icon_sprite, x, y, WITH_PICTURE);
    if piece.is_damaged && mode == PIECE_WITH_BOYCOTT {
        draw_boycott_mark(game, drawing, port, x, y);
    }
}

/// The original's `PieceDraw_noport`: draws a unit's picture with its flag on the map
/// window, at the scale the map is drawn at.
///
/// The original also takes a width to centre the picture in and a mode; it does nothing
/// with either.
pub fn piece_draw_noport(
    game: &mut Game,
    drawing: &mut impl Drawing,
    unit_index: i16,
    flags: i16,
    x: i16,
    y: i16,
) {
    let scale_before = drawing.sprite_scale();
    drawing.set_sprite_scale(WHOLE_SIZE.0, WHOLE_SIZE.1);
    let piece = compose_piece(game, drawing, unit_index, flags, NO_PORT_ROUTINE);

    let unit_picture = icon(game, piece.unit_picture, NO_PORT_ROUTINE);
    let shadow = shadow_parts(piece.unit_picture);
    map_draw_unit_marks(game, drawing, unit_picture, x, y, shadow);
    map_draw_unit_marks(game, drawing, &game.icon_sprite, x, y, WITH_PICTURE);
    drawing.set_sprite_scale(scale_before.0, scale_before.1);
}

/// Puts a unit's picture together with its flag in the scratch port, and cuts the piece
/// out into the game's icon sprite. `flags` may ask for the first ship on the unit's
/// square to be shown in its place.
fn compose_piece(
    game: &mut Game,
    drawing: &mut impl Drawing,
    unit_index: i16,
    flags: i16,
    routine: &str,
) -> ComposedPiece {
    drawing.fill_port(&game.icon_port, i16::from(SCRATCH_BACKGROUND));
    let shown = pick_ship_in_chain(game, unit_index, flags & SHIP_WANTED != 0);
    let unit = *unit_record(game, shown.unit_index);
    let status = status_of(game, &unit, routine);
    let color_of_nation = nation_color(game, unit.owner_nation(), routine);
    let flag_color = if status.is_hidden {
        HIDDEN_FLAG_COLOR
    } else {
        color_of_nation
    };

    let flag = &game.flag_art[flag_number(status.letter)];
    drawing.copy_sprite_onto(flag, &mut game.flag_sprite);
    drawing.change_sprite_color(&mut game.flag_sprite, FLAG_COLOR_TO_REPLACE, flag_color);
    let (flag_across, flag_down) = flag_place(unit.kind());
    drawing.draw_sprite(&game.flag_sprite, &game.icon_port, flag_across, flag_down);
    let unit_picture = icon(game, shown.icon, routine);
    drawing.draw_sprite(unit_picture, &game.icon_port, UNIT_ACROSS, 0);
    cut_piece_out(game, drawing);
    ComposedPiece {
        unit_picture: shown.icon,
        is_damaged: is_damaged(&unit),
    }
}

/// The parts of the unit's own picture drawn under the piece: its shadow, or for a few
/// pictures nothing.
fn shadow_parts(unit_picture: i16) -> i16 {
    if PICTURES_WITHOUT_SHADOW.contains(&unit_picture) {
        NO_PART
    } else {
        WITH_SHADOW
    }
}

/// Whether the unit is damaged in a way that is being repaired: artillery's damage is not.
fn is_damaged(unit: &Unit) -> bool {
    unit.is_damaged() && unit.kind() != UnitKind::ARTILLERY
}

fn cut_piece_out(game: &mut Game, drawing: &mut impl Drawing) {
    let piece = &mut game.icon_sprite;
    drawing.extract_sprite(
        piece,
        &game.icon_port,
        SCRATCH_BACKGROUND,
        0,
        0,
        PIECE_SIZE,
        PIECE_SIZE,
    );
    drawing.set_hot_spot(piece, -UNIT_ACROSS, 0);
}

fn draw_boycott_mark(game: &Game, drawing: &mut impl Drawing, port: &Port, x: i16, y: i16) {
    drawing.set_sprite_scale(BOYCOTT_SCALE.0, BOYCOTT_SCALE.1);
    let mark = icon(game, BOYCOTT_PICTURE, ROUTINE);
    drawing.draw_sprite(mark, port, x, y.wrapping_add(BOYCOTT_DOWN));
    drawing.set_sprite_scale(WHOLE_SIZE.0, WHOLE_SIZE.1);
}

/// The letter on a unit's flag: its orders; for a foreign ship, how much it carries; for a
/// computer nation's unit while its missions are shown, the mission; for a damaged unit,
/// the turns its repair has left.
fn status_of(game: &Game, unit: &Unit, routine: &str) -> Status {
    let nation = unit.owner_nation();
    let is_european = nation < EUROPEAN_NATION_COUNT;
    let orders = if is_european {
        unit.orders()
    } else {
        Orders::NONE
    };
    let mut status = Status {
        letter: order_letter(game, orders, routine),
        is_hidden: false,
    };
    if is_ship(unit.kind()) && game.header.view_nation() != i16::from(nation) {
        status.letter = unit.cargo_count().wrapping_add(b'0');
        if unit.kind() == UnitKind::PRIVATEER && !game.header.is_whole_map_shown() {
            status = Status {
                letter: HIDDEN_LETTER,
                is_hidden: true,
            };
        }
    }
    if is_european && are_missions_shown(game, nation) {
        let mission = unit.mission() as u8;
        status.letter = if mission >= FIRST_UNKNOWN_MISSION {
            UNKNOWN_MISSION_LETTER
        } else {
            mission
        };
    }
    if is_damaged(unit) {
        status.letter = repair_letter(game, unit, routine);
    }
    status
}

fn are_missions_shown(game: &Game, nation: u8) -> bool {
    game.nation_texts[nation as usize].control() != NationControl::HUMAN
        && game.header.is_cheat_menu_shown()
        && game.debug_options & SHOW_COMPUTER_MISSIONS != 0
}

/// The turns a damaged unit's repair has left, as a digit, or `+` when it is ten or more.
/// On the map a repair goes twice as fast.
fn repair_letter(game: &Game, unit: &Unit, routine: &str) -> u8 {
    let defence = unit_type_byte(&game.unit_types, unit.kind(), DEFENCE_OFFSET, routine);
    let mut turns_left = i16::from(defence) - i16::from(unit.counter());
    if on_map(game.map_size, i16::from(unit.x()), i16::from(unit.y())) {
        turns_left = (turns_left + 1) >> 1;
    }
    if turns_left < LONG_REPAIR_TURNS {
        (turns_left as u8).wrapping_add(b'0')
    } else {
        LONG_REPAIR_LETTER
    }
}

fn order_letter(game: &Game, orders: Orders, routine: &str) -> u8 {
    let letters = &game.data_tables.order_letters;
    *letters.get(usize::from(orders.0)).unwrap_or_else(|| {
        panic!(
            "{routine} reads the letter of orders {}, past the {} there are",
            orders.0,
            letters.len()
        )
    })
}

fn flag_number(letter: u8) -> usize {
    FLAG_LETTERS
        .iter()
        .position(|flag_letter| *flag_letter == letter)
        .unwrap_or(0)
}

/// A European nation's colour, or a tribe's: the tribes' colours are read as if the
/// table went on from the powers'.
fn nation_color(game: &Game, nation: u8, routine: &str) -> u8 {
    if nation < EUROPEAN_NATION_COUNT {
        return game.nation_colours[usize::from(nation)];
    }
    let tribe = usize::from(nation - EUROPEAN_NATION_COUNT);
    let colours = &game.data_tables.tribe_colours;
    *colours.get(tribe).unwrap_or_else(|| {
        panic!(
            "{routine} reads the colour of nation {nation}, past the {} tribes",
            colours.len()
        )
    })
}

/// Where a unit's flag goes beside it in the scratch port.
fn flag_place(kind: UnitKind) -> (i16, i16) {
    const TOP_LEFT: (i16, i16) = (0, 0);
    const TOP_MIDDLE: (i16, i16) = (0xa, 0);
    const TOP_RIGHT: (i16, i16) = (0x14, 0);
    const BOTTOM_RIGHT: (i16, i16) = (0x14, 0x13);
    match kind {
        UnitKind::GALLEON | UnitKind::PRIVATEER | UnitKind::FRIGATE | UnitKind::MAN_O_WAR => {
            TOP_RIGHT
        }
        kind if is_ship(kind) => TOP_LEFT,
        UnitKind::MOUNTED_BRAVES
        | UnitKind::MOUNTED_WARRIORS
        | UnitKind::SCOUTS
        | UnitKind::DRAGOONS
        | UnitKind::CONTINENTAL_CAVALRY
        | UnitKind::CAVALRY => TOP_LEFT,
        UnitKind::WAGON_TRAIN | UnitKind::TREASURE_TRAIN | UnitKind::ARTILLERY => TOP_MIDDLE,
        _ => BOTTOM_RIGHT,
    }
}

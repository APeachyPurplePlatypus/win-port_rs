//! The colony screen's map of the colony's work squares: what stands on each square, what it
//! makes and who works it.

use crate::colony_fields::get_field;
use crate::colony_people::get_job;
use crate::control_chain::Controls;
use crate::current::set_colony;
use crate::drawing::Port;
use crate::drawn_icons::{draw_icon_row, icon, piece_icon_draw, WITH_PICTURE, WITH_SHADOW};
use crate::field_yield::compute_yield;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::icon::get_icon;
use crate::icon_row::IconRowPlace;
use crate::map_searches::top_unit_in_square;
use crate::popup_text::PopupFonts;
use crate::screen_area::Rect;
use crate::screen_windows::ColonyWindow;
use crate::unit_chain::next_unit;
use crate::unit_piece::piece_draw;
use crate::unit_type::{unit_type_byte, ATTACK_OFFSET};
use crate::window_classes::ReportWindowParts;
use crate::window_ref::Screen;
use crate::window_system::copy_rect_to_screen_1010_e6a4;

const ROUTINE: &str = "ColonyWin_DrawColonyMap";

/// Where the map is in the colony window, and how big: the terrain picture's own size.
const MAP_LEFT: i16 = 0x1a8;
const MAP_TOP: i16 = 0x24;
const MAP_SIDE: i16 = 0xc0;
const FRAME_COLOR: u8 = 0;
const FRAME_THICKNESS: i16 = 3;

/// The squares drawn, by column and by row of the colony's map, which keeps a ring of
/// squares more around them; the middle one is the colony's own.
const DRAWN_SQUARES: std::ops::Range<i16> = 1..4;
const MIDDLE_SQUARE: i16 = 2;
const SQUARE_SIDE: i16 = 0x40;

/// The marks the colony keeps on a square of its map.
const OUTLINED_MARK: u8 = 0x40;
const ARMED_UNIT_MARK: u8 = 0x80;
const COLONY_SQUARE_MARK: u8 = 8;
const OUTLINE_COLOR: u8 = 0xf9;

const CLAIM_PICTURE: i16 = 109;
const CLAIM_PLACE: (i16, i16) = (0x20, 0x10);

/// A unit that attacks harder than this is drawn on its square.
const UNARMED_ATTACK: u8 = 1;
const ARMED_UNIT_PLACE: (i16, i16) = (0x30, 0x20);
const ARMED_UNIT_FLAGS: i16 = 0xe0;
const PIECE_WITH_BOYCOTT: i16 = 0x64;

const FIRST_GOODS_PICTURE: i16 = 0x17;
const FISH_PICTURE: i16 = 0x3a;
const FISHERMAN: i16 = 8;
const GOODS_ROW_ACROSS: i16 = 0x10;
const SECOND_GOODS_ROW_DOWN: i16 = 0x1a;
const GOODS_ROW_SPAN: i16 = 0x36;
const CLOSE_ROW_SPAN: i16 = 0x20;
const WIDE_ROW_SPAN: i16 = 0x40;
/// Rows of more goods than this are packed into the narrower span.
const MOST_IN_A_WIDE_ROW: i16 = 2;
const PLAIN_ROW_STYLE: i16 = 0;
const NONE_MARKED: i16 = 0;

/// Goods a worked square does not make are shown framed, here.
const IDLE_GOODS_PLACE: (i16, i16) = (0x14, 1);
const IDLE_FRAME_PICTURE: i16 = 65;
const WORKER_PLACE: (i16, i16) = (0x30, 0x20);

/// The original's `ColonyWin_DrawColonyMap`: draws the colony screen's map of the colony's
/// nine work squares: the terrain in a black frame, then square by square its outline, a
/// tribe's claim, an armed unit standing there, the colony's own crops, what the square
/// makes and the colonist working it, and a box around the chosen colonist's square unless
/// a scout is visiting. Counts are written over the rows of goods as the game shows them.
/// With `is_shown_at_once`, the map is copied to the screen.
#[allow(clippy::too_many_arguments)]
pub fn colony_win_draw_colony_map(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    port: &Port,
    frame: &Rect,
    terrain: &Port,
    screen: &Screen,
    window: &ColonyWindow,
    is_shown_at_once: bool,
    fonts: PopupFonts,
) {
    set_colony(game, window.colony);
    draw_terrain(host, port, frame, terrain);
    game.draw_labels = i16::from(game.show_icon_counts);
    for row in DRAWN_SQUARES {
        for column in DRAWN_SQUARES {
            let square = WorkSquare {
                column,
                row,
                left: frame
                    .left
                    .wrapping_add(MAP_LEFT)
                    .wrapping_add((column - DRAWN_SQUARES.start) * SQUARE_SIDE),
                top: frame
                    .top
                    .wrapping_add(MAP_TOP)
                    .wrapping_add((row - DRAWN_SQUARES.start) * SQUARE_SIDE),
            };
            draw_what_stands_on(game, host, controls, report, port, window, &square, fonts);
            let worker = draw_what_is_made(game, host, port, &square);
            if game.scout_visit != 0 {
                continue;
            }
            if i16::from(worker) == game.selected_colonist {
                host.set_text_color(game.text_color);
                host.draw_rect(port, &square.outline());
            }
        }
    }
    game.draw_labels = 0;
    if is_shown_at_once {
        let margin = FRAME_THICKNESS - 1;
        let map_with_frame = Rect {
            left: frame.left.wrapping_add(MAP_LEFT - margin),
            top: frame.top.wrapping_add(MAP_TOP - margin),
            right: frame.left.wrapping_add(MAP_LEFT + MAP_SIDE + margin),
            bottom: frame.top.wrapping_add(MAP_TOP + MAP_SIDE + margin),
        };
        copy_rect_to_screen_1010_e6a4(host, port, screen, Some(&map_with_frame));
    }
}

/// A square of the map: its column and row, and where it is drawn.
struct WorkSquare {
    column: i16,
    row: i16,
    left: i16,
    top: i16,
}

impl WorkSquare {
    fn outline(&self) -> Rect {
        Rect {
            left: self.left,
            top: self.top,
            right: self.left.wrapping_add(SQUARE_SIDE),
            bottom: self.top.wrapping_add(SQUARE_SIDE),
        }
    }

    fn at(&self, (across, down): (i16, i16)) -> (i16, i16) {
        (self.left.wrapping_add(across), self.top.wrapping_add(down))
    }

    fn column_index(&self) -> usize {
        self.column as usize
    }

    fn row_index(&self) -> usize {
        self.row as usize
    }
}

fn draw_terrain(drawing: &mut impl Drawing, port: &Port, frame: &Rect, terrain: &Port) {
    let whole_terrain = Rect {
        left: 0,
        top: 0,
        right: MAP_SIDE,
        bottom: MAP_SIDE,
    };
    let left = frame.left.wrapping_add(MAP_LEFT);
    let top = frame.top.wrapping_add(MAP_TOP);
    let map = Rect {
        left,
        top,
        right: left.wrapping_add(MAP_SIDE),
        bottom: top.wrapping_add(MAP_SIDE),
    };
    drawing.copy_to_port(terrain, port, &whole_terrain, &map);
    drawing.set_text_color(FRAME_COLOR);
    for grown in 0..FRAME_THICKNESS {
        let line = Rect {
            left: map.left.wrapping_sub(grown),
            top: map.top.wrapping_sub(grown),
            right: map.right.wrapping_add(grown),
            bottom: map.bottom.wrapping_add(grown),
        };
        drawing.draw_rect(port, &line);
    }
}

/// The square's outline, a tribe's claim on it, an armed unit standing there, and on the
/// colony's own square the crops it gives.
#[allow(clippy::too_many_arguments)]
fn draw_what_stands_on(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    port: &Port,
    window: &ColonyWindow,
    square: &WorkSquare,
    fonts: PopupFonts,
) {
    let mark = game.grid_marks[square.column_index()][square.row_index()] as u8;
    if mark & OUTLINED_MARK != 0 {
        host.set_text_color(OUTLINE_COLOR);
        host.draw_rect(port, &square.outline());
    }
    let is_claimed = game.land_claims[square.column_index()][square.row_index()] >= 0;
    if mark == 0 && is_claimed {
        let (x, y) = square.at(CLAIM_PLACE);
        host.draw_sprite(icon(game, CLAIM_PICTURE, ROUTINE), port, x, y);
    }
    if mark & ARMED_UNIT_MARK != 0 {
        let unit = first_armed_unit_on(game, host, controls, report, window, square, fonts);
        if unit >= 0 {
            let (x, y) = square.at(ARMED_UNIT_PLACE);
            piece_draw(
                game,
                host,
                port,
                unit,
                ARMED_UNIT_FLAGS,
                x,
                y,
                PIECE_WITH_BOYCOTT,
            );
        }
    }
    if mark & COLONY_SQUARE_MARK != 0 {
        draw_crops_of_the_colony_square(game, host, port, square);
    }
}

fn first_armed_unit_on(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    window: &ColonyWindow,
    square: &WorkSquare,
    fonts: PopupFonts,
) -> i16 {
    let colony = usize::try_from(window.colony)
        .ok()
        .and_then(|colony| game.colonies.get(colony))
        .unwrap_or_else(|| panic!("{ROUTINE} reads the square of colony {}", window.colony));
    let x = i16::from(colony.x())
        .wrapping_add(square.column)
        .wrapping_sub(MIDDLE_SQUARE);
    let y = i16::from(colony.y())
        .wrapping_add(square.row)
        .wrapping_sub(MIDDLE_SQUARE);
    let mut unit = top_unit_in_square(game, host, controls, report, x, y, fonts);
    while unit >= 0 && attack_of(game, unit) <= UNARMED_ATTACK {
        unit = next_unit(&game.units, unit);
    }
    unit
}

fn attack_of(game: &Game, unit: i16) -> u8 {
    let record = usize::try_from(unit)
        .ok()
        .and_then(|unit| game.units.records.get(unit))
        .unwrap_or_else(|| panic!("{ROUTINE} reads unit {unit}"));
    unit_type_byte(&game.unit_types, record.kind(), ATTACK_OFFSET, ROUTINE)
}

fn draw_crops_of_the_colony_square(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    square: &WorkSquare,
) {
    let food = i16::from(game.center_food);
    let start = square.at((GOODS_ROW_ACROSS, 0));
    draw_goods_row(
        game,
        host,
        port,
        FIRST_GOODS_PICTURE,
        food,
        start,
        CLOSE_ROW_SPAN,
    );
    if game.center_goods < 0 {
        return;
    }
    let picture = i16::from(game.center_goods).wrapping_add(FIRST_GOODS_PICTURE);
    let amount = i16::from(game.center_amount);
    let start = square.at((GOODS_ROW_ACROSS, SECOND_GOODS_ROW_DOWN));
    draw_goods_row(game, host, port, picture, amount, start, CLOSE_ROW_SPAN);
}

fn draw_goods_row(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    picture: i16,
    count: i16,
    start: (i16, i16),
    centred_in: i16,
) {
    let place = IconRowPlace {
        span: GOODS_ROW_SPAN,
        wider_span: centred_in,
        style: PLAIN_ROW_STYLE,
    };
    draw_icon_row(
        game,
        host,
        port,
        picture,
        count,
        count,
        start,
        place,
        NONE_MARKED,
    );
}

/// What the square makes, or the goods it would make framed when it makes none, and the
/// colonist working it; gives the colonist, or a negative number for nobody.
fn draw_what_is_made(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    square: &WorkSquare,
) -> i8 {
    let made = compute_yield(game, square.column, square.row, true);
    let worker = get_field(game, square.column, square.row);
    let picture = if get_job(game, i16::from(worker)) == FISHERMAN {
        FISH_PICTURE
    } else {
        made.kind.wrapping_add(FIRST_GOODS_PICTURE)
    };
    if made.amount > 0 {
        let centred_in = if made.amount > MOST_IN_A_WIDE_ROW {
            CLOSE_ROW_SPAN
        } else {
            WIDE_ROW_SPAN
        };
        let start = square.at((GOODS_ROW_ACROSS, 0));
        draw_goods_row(game, host, port, picture, made.amount, start, centred_in);
    } else if made.kind >= 0 {
        let (x, y) = square.at(IDLE_GOODS_PLACE);
        host.draw_sprite(icon(game, picture, ROUTINE), port, x, y);
        host.draw_sprite(icon(game, IDLE_FRAME_PICTURE, ROUTINE), port, x, y);
    }
    if made.kind >= 0 {
        let (x, y) = square.at(WORKER_PLACE);
        let worker_picture = get_icon(game, i16::from(worker));
        piece_icon_draw(
            game,
            host,
            port,
            worker_picture,
            x,
            y,
            WITH_SHADOW | WITH_PICTURE,
        );
    }
    worker
}

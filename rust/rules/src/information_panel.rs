//! The information panel: the date and the treasury, then what the square under the cursor
//! holds, written down the panel a line at a time.

use crate::arithmetic::{max_int_1058_c226, min_int_1058_be68, sort_16x16};
use crate::carried_goods_row::info_cargo;
use crate::colony::{self, Colony};
use crate::colony_facts::can_see;
use crate::colony_icon::fort_draw;
use crate::control_chain::Controls;
use crate::current::set_tribe;
use crate::drawing::{font_height_1058_be4f, sprite_width_1058_c203, Font, Port, Sprite};
use crate::drawn_text::{info_terrain, info_terrain2};
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_planes::{
    continent_at, feature_get, lost_city_at, map_get, owner_of, site_get, terrain_at,
    terrain_is_ocean, OCEAN, ROAD_FEATURE, SETTLEMENT_FEATURE,
};
use crate::map_searches::{find_colony, top_unit_in_square};
use crate::named_lines::say_special;
use crate::nation::{Nation, EUROPEAN_NATION_COUNT, TAX_OFFSET};
use crate::nation_words::{get_adjective, get_america_name, get_name};
use crate::nearest::find_village;
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_byte};
use crate::resources::resource_at;
use crate::route::get_unit_route;
use crate::screen_area::{rect_height_1058_bd4c, rect_width_1058_bd2d, Rect};
use crate::screen_titles::word_of;
use crate::square_names::{say_where, Asker};
use crate::stack_order::sort_stack_by_class;
use crate::stack_placing::Square;
use crate::text::{
    append_text, close_string, comma_string, open_string, percent_string, say_bucks, say_number,
    say_string, space_string, strings, terminated_text, TERMINATOR,
};
use crate::treasury::check_gold;
use crate::tribe::pissed;
use crate::unit::{Orders, Specialty, Unit, UnitKind};
use crate::unit_chain::{next_unit, top_unit};
use crate::unit_facts::{job_of_unit, move_rate};
use crate::unit_piece::piece_draw;
use crate::unit_type::{kind_name, unit_type_byte, HOLDS_OFFSET};
use crate::village_chief::settlement_word_of_level;
use crate::village_icon::teepee_draw;
use crate::village_threat::village_anger;
use crate::window_caption::{set_window_caption, TitledWindow};
use crate::window_classes::ReportWindowParts;
use crate::window_ref::{get_event_window, WindowRef};
use crate::window_system::{
    col_child_is_small_desktop, copy_rect_to_screen_1058_c340, msget_text_length_1058_be29,
};

const ROUTINE: &str = "StatWin_Stats";
const REPAINT_ROUTINE: &str = "UpdateStats";

/// Where the original keeps the information window's window object, as
/// `import/addresses.json` records it: the number of its segment above its place in that
/// segment.
pub const INFORMATION_WINDOW_OBJECT: WindowRef = WindowRef((20 << 16) | 5516);

const LINE_BYTES: usize = 0x50;
type Line = [u8; LINE_BYTES];

const PANEL_ALIGNMENT: i16 = 5;
const HEADING_COLOR: u8 = 0xfa;
const DETAIL_COLOR: u8 = 0xfb;
const CUT_OFF_COLOR: u8 = 0xf9;

/// Where the first line starts, from the panel's left and top.
const MARGIN: i16 = 1;
const LINE_GAP: i16 = 2;
const GAP_AFTER_TREASURY: i16 = 6;
const GAP_BEFORE_SETTLEMENTS: i16 = 8;
const GAP_BEFORE_TRIBE_ALARMS: i16 = 0x11;

/// The letters of the small desktop's font are narrower; the pictures shrink with them.
const SMALL_FONT_SHAPE: FontShape = FontShape {
    width: 6,
    height: 8,
};
const LARGE_FONT_SHAPE: FontShape = FontShape {
    width: 8,
    height: 8,
};
const PICTURE_SIZE: f64 = 32.0;

const MISC_END_OF_TURN: usize = 2;
const MISC_EXPERT: usize = 4;
const MISC_LOST_CITY_RUMOR: usize = 15;
const MISC_WILDERNESS: usize = 17;
const MISC_LAND: usize = 18;
const MISC_MISSION: usize = 27;
const MISC_ROAD: usize = 31;
const MISC_ALARMED_BY: usize = 39;
const MISC_ASK: usize = 68;
const MISC_PLOWED: usize = 83;

const TITLE_GOLD: usize = 1;
const TITLE_TAX: usize = 9;
const LABEL_MOVES: usize = 0;
const LABEL_LOCATION: usize = 1;
const LABEL_WITH: usize = 2;
const LABEL_GOODS_WITH: usize = 3;

const INFO_WINDOW_CAPTION: &[u8] = b"Info Window";

const TOOLS: i16 = 14;
const MUSKETS: i16 = 15;
const HORSES: i16 = 8;
const CIGARS: i16 = 10;
const GOODS_KINDS: usize = 16;

/// A unit drawn as its own nation sees it, and the size it is drawn in.
const PLAIN_PIECE: i16 = 0;
const FOREIGN_PIECE: i16 = 0xa0;
const PIECE_MODE: i16 = 0x64;

/// The unit's picture goes before its lines, and the lines after it.
const SELECTED_PIECE_INDENT: i16 = 0x14;
const SELECTED_PIECE_RAISE: i16 = 3;
const SELECTED_LINES_INDENT: i16 = 0x2a;
const STACK_PIECE_INDENT: i16 = 0x10;
const STACK_LINES_INDENT: i16 = 0x22;
const FOREIGN_LINES_INDENT: i16 = 0x24;
const STACK_GAP: f64 = 4.0;
const FOREIGN_GAP: f64 = 2.0;
const SELECTED_GAP: f64 = 6.0;
const CARGO_RAISE: i16 = 7;
const CARGO_SIZE: f64 = 33.0;
const LABEL_TO_PICTURES: i16 = 0xa;

/// Where the name of a colony or tribe goes beside its picture.
const SITE_NAME_INDENT: i16 = 0x24;
const FORT_INDENT: i16 = 2;
const COLONY_NAME_DROP: i16 = 0xa;
const FIRST_LINE_DROP: i16 = 4;
const SECOND_LINE_DROP: i16 = 0x13;
const COLONY_GAP: f64 = 1.0 + 8.0;
const SETTLEMENT_GAP: f64 = 16.0 + 1.0;
const GOODS_GAP: f64 = 1.0;

/// The terrain words for a square never explored, and for a minor and a major river.
const UNEXPLORED_WORD: i16 = 4;
const MAJOR_RIVER_WORD: i16 = 2;
const MINOR_RIVER_WORD: i16 = 3;
const RIVER_BIT: u8 = 0x40;
const MAJOR_RIVER_BIT: u8 = 0x80;
const PLOWED_FEATURE: u8 = 0x40;
/// Ocean that is not part of the high seas is a lake.
const HIGH_SEAS_REGION: u8 = 1;
const LAKE: i16 = -1;
const NO_RESOURCE: i16 = -1;

/// The low four bits of a square's site byte say which European power has seen it.
const SEEN_BY_FIRST_POWER: u16 = 0x10;
/// Shift counts the processor keeps: only the low five bits of the count.
const SHIFT_COUNT_MASK: u16 = 0x1f;

const PICTURES_FOR_A_HUNDRED: i16 = 0x17;
const PICTURES_FOR_LESS: i16 = 0x27;
const A_HUNDRED: i16 = 100;
const MOST_GOODS_SHOWN: i16 = 5;
const GOODS_PICTURE_GAP: i16 = 5;
const GOODS_AFTER_PICTURE: i16 = 1;
const GOODS_ROW_MARGIN: i16 = 0xa;
const GOODS_PICTURE_RAISE: i16 = 4;
const WHOLE: i16 = 8;
const HORSES_SHOWN_FROM: i16 = 0x96;
const EXPORT_LABEL_GAP: i16 = 1;
const FIRST_GOODS_PICTURE: i16 = 0x17;
const GOODS_WORTH_SCALE: u32 = 4;
/// What muskets and tools weigh against the other goods.
const WEIGHT_OF_ARMS: i16 = 1;
// BUG(1995) B143: the sorting leaves the first goods measured to the picture base of the last
// goods weighed, muskets'.
const PICTURE_BASE_LEFT_BY_SORTING: i16 = WEIGHT_OF_ARMS;

/// A treasure train keeps its worth in hundreds of gold.
const GOLD_PER_TREASURE_STEP: i16 = 100;
const ORDERS_OF_A_PLANNED_MOVE: Orders = Orders(12);
const VIEWING_THE_MAP: i16 = 1;
const MOVING_UNITS: i16 = 0;
const ANGER_LEVELS_SHOWN: i16 = 0x01;
const TRIBE_COUNT: i16 = 8;
const CAPITAL_LEVEL: i16 = 4;
const MISSION_NATION_MASK: i8 = 0x0f;
const EXPERT_MISSION_FLAG: i8 = 0x10;

/// The width and height of the panel's letters, which set the size its pictures take.
#[derive(Clone, Copy)]
struct FontShape {
    width: i16,
    height: i16,
}

impl FontShape {
    /// How many rows a picture of `size` takes in letters of this shape, and `extra` more,
    /// cut toward nought as the original's floating point is.
    fn rows_for(self, size: f64, extra: f64) -> i16 {
        (f64::from(self.width) / f64::from(self.height) * size + extra) as i16
    }
}

/// The panel's window and the frame copied back over it before it is written on.
pub struct InformationPanel<'parts> {
    pub window: TitledWindow<'parts>,
    pub picture: &'parts Port,
}

/// What `find_colony` and the routines like it need to ask the player when the map and the
/// records disagree.
struct Asking<'parts> {
    controls: &'parts mut Controls,
    report: &'parts mut ReportWindowParts,
    fonts: PopupFonts,
}

/// Where the next line goes, relative to the panel's area, and what it is written in.
struct Pen<'port> {
    port: &'port Port,
    area: Rect,
    font: Font,
    shape: FontShape,
    column: i16,
    row: i16,
}

impl Pen<'_> {
    fn left(&self, column: i16) -> i16 {
        self.area.left.wrapping_add(column)
    }

    fn top(&self, row: i16) -> i16 {
        self.area.top.wrapping_add(row)
    }

    fn write_text_at(&self, host: &mut impl Drawing, text: &[u8], column: i16, row: i16) {
        let (x, y) = (self.left(column), self.top(row));
        host.draw_text(self.port, &self.font, text, x, y, PANEL_ALIGNMENT);
    }

    fn write_at(&self, host: &mut impl Drawing, line: &Line, column: i16, row: i16) {
        self.write_text_at(host, terminated_text(line, 0, ROUTINE), column, row);
    }

    /// Writes a line at the margin and moves down past it.
    fn write_line(&mut self, host: &mut impl Drawing, line: &Line) {
        self.write_at(host, line, self.column, self.row);
        self.move_down_a_line();
    }

    fn move_down_a_line(&mut self) {
        let line_height = font_height_1058_be4f(&self.font).wrapping_add(LINE_GAP);
        self.row = self.row.wrapping_add(line_height);
    }

    fn move_down_past_a_picture(&mut self, size: f64, extra: f64) {
        self.row = self.row.wrapping_add(self.shape.rows_for(size, extra));
    }

    fn text_end(&self, host: &mut impl WindowSystem, line: &Line, gap: i16) -> i16 {
        let text = terminated_text(line, 0, ROUTINE);
        let width = msget_text_length_1058_be29(host, &self.font, text);
        width.wrapping_add(self.column).wrapping_add(gap)
    }
}

/// The original's `StatWin_Stats`: redraws the information panel. The frame is copied back
/// over it; then come the season and year, the viewing power's gold and tax, the selected
/// unit or the square's place and owner, the square's terrain, the selected unit's cargo,
/// and, on a square the power has seen, the colony and its goods, the native settlement and
/// the units there. With the debug option for anger, each tribe's alarm follows. A window
/// waiting for the turn to end is captioned so.
pub fn stat_win_stats(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    panel: InformationPanel,
    fonts: PopupFonts,
) {
    let mut asking = Asking {
        controls,
        report,
        fonts,
    };
    let (port, screen) = (panel.window.port, panel.window.screen);
    let area = panel.window.child.rect;
    let mut pen = pen_for_the_desktop(game, host, port, area);
    host.set_clip(port, &area);
    copy_back_the_frame(host, panel.picture, port, &area);
    if game.is_panel_shown_before_writing {
        copy_rect_to_screen_1058_c340(host, port, screen, Some(&area));
    }
    let cursor = Square {
        x: game.cursor.column,
        y: game.cursor.row,
    };
    let stack_top = top_of_the_sorted_stack(game, host, &mut asking, cursor);
    let is_square_known = is_known_to_the_viewer(game, cursor);
    host.set_text_color(HEADING_COLOR);
    write_the_date(game, host, &mut pen);
    write_the_treasury(game, host, &mut pen);
    let is_selected_unit_shown = is_selected_unit_shown(game);
    if is_selected_unit_shown {
        write_the_selected_unit(game, host, &mut asking, &mut pen, cursor);
    } else {
        write_the_place(game, host, &mut pen, cursor, is_square_known);
    }
    write_the_terrain(game, host, &mut pen, cursor, is_square_known);
    pen.row = pen.row.wrapping_add(GAP_BEFORE_SETTLEMENTS);
    if is_selected_unit_shown {
        write_the_selected_cargo(game, host, &mut pen);
    }
    if is_square_known {
        write_the_colony(game, host, &mut asking, &mut pen, cursor);
        write_the_settlement(game, host, &mut asking, &mut pen, cursor);
        write_the_stack(game, host, &mut asking, &mut pen, stack_top);
    }
    pen.row = pen.row.wrapping_add(GAP_BEFORE_TRIBE_ALARMS);
    if game.debug_flags & ANGER_LEVELS_SHOWN != 0 {
        write_the_tribe_alarms(game, host, &mut pen);
    }
    host.reset_clip(port);
    if game.header.is_end_of_turn_pending() {
        caption_the_turn_end(game, host, panel.window);
    }
    copy_rect_to_screen_1058_c340(host, port, screen, Some(&area));
}

/// The original's `UpdateStats`, the information window's repaint handler: redraws the
/// panel, then draws pictures at the size they were drawn at before.
pub fn update_stats(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    panel: InformationPanel,
    fonts: PopupFonts,
) {
    let (numerator, denominator) = host.sprite_scale();
    let event_window = get_event_window(game);
    assert!(
        event_window == INFORMATION_WINDOW_OBJECT,
        "{REPAINT_ROUTINE} reads the window whose event is handled, {event_window:?}, as the information window"
    );
    stat_win_stats(game, host, controls, report, panel, fonts);
    host.set_sprite_scale(numerator, denominator);
}

fn pen_for_the_desktop<'port>(
    game: &Game,
    host: &mut impl WindowSystem,
    port: &'port Port,
    area: Rect,
) -> Pen<'port> {
    let (font, shape) = if col_child_is_small_desktop(host) != 0 {
        (game.fonts.info_small, SMALL_FONT_SHAPE)
    } else {
        (game.fonts.info_large, LARGE_FONT_SHAPE)
    };
    Pen {
        port,
        area,
        font,
        shape,
        column: MARGIN,
        row: MARGIN,
    }
}

fn copy_back_the_frame(host: &mut impl Drawing, picture: &Port, port: &Port, area: &Rect) {
    let source = Rect {
        left: area.left.wrapping_sub(area.left),
        top: area.top.wrapping_sub(area.top),
        right: area.right.wrapping_sub(area.left),
        bottom: area.bottom.wrapping_sub(area.top),
    };
    host.copy_to_port(picture, port, &source, area);
}

fn top_of_the_sorted_stack(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    asking: &mut Asking,
    cursor: Square,
) -> i16 {
    let first = top_unit_in_square(
        game,
        host,
        asking.controls,
        asking.report,
        cursor.x,
        cursor.y,
        asking.fonts,
    );
    sort_stack_by_class(
        game,
        host,
        asking.controls,
        asking.report,
        first,
        asking.fonts,
    );
    top_unit(&game.units, first)
}

/// Whether the power viewing has seen the square: always for a viewer that is no European
/// power, and always when the whole map is shown.
fn is_known_to_the_viewer(game: &Game, cursor: Square) -> bool {
    let viewer = game.header.view_nation();
    viewer >= i16::from(EUROPEAN_NATION_COUNT)
        || u16::from(site_get(game, cursor.x, cursor.y)) & seen_bit_of(viewer) != 0
        || game.header.is_whole_map_shown()
}

/// The bit of a site byte, or of a unit's owner byte, that says a power has seen it.
fn seen_bit_of(nation: i16) -> u16 {
    let count = u32::from(nation as u16 & SHIFT_COUNT_MASK);
    SEEN_BY_FIRST_POWER.checked_shl(count).unwrap_or(0)
}

fn write_the_date(game: &Game, host: &mut impl Drawing, pen: &mut Pen) {
    let words = &game.data_words;
    let mut line = [TERMINATOR; LINE_BYTES];
    let season = word_of(&words.seasons, game.header.season(), ROUTINE);
    say_string(&mut line, &game.text_pool, season);
    space_string(&mut line);
    say_number(&mut line, game.header.year());
    pen.write_line(host, &line);
}

fn write_the_treasury(game: &Game, host: &mut impl Drawing, pen: &mut Pen) {
    let viewer = game.header.view_nation();
    let titles = &game.data_words.colony_titles;
    let mut line = [TERMINATOR; LINE_BYTES];
    say_string(&mut line, &game.text_pool, titles[TITLE_GOLD]);
    say_bucks(&mut line, check_gold(&game.nations, viewer));
    space_string(&mut line);
    space_string(&mut line);
    say_string(&mut line, &game.text_pool, titles[TITLE_TAX]);
    space_string(&mut line);
    say_number(&mut line, tax_rate(game, viewer));
    percent_string(&mut line);
    pen.write_at(host, &line, pen.column, pen.row);
    let height = font_height_1058_be4f(&pen.font);
    pen.row = pen
        .row
        .wrapping_add(height)
        .wrapping_add(GAP_AFTER_TREASURY);
}

fn tax_rate(game: &Game, nation: i16) -> i16 {
    let position = field_position::<Nation>(nation, TAX_OFFSET);
    i16::from(table_byte(&game.nations, position, ROUTINE) as i8)
}

/// While units are being moved, the selected unit is shown when it is the viewer's or the
/// whole map is shown. The unit is not read while the map is only viewed.
fn is_selected_unit_shown(game: &Game) -> bool {
    if game.header.view_mode() != MOVING_UNITS {
        return false;
    }
    let owner = unit_record(game, game.header.selected_unit()).owner_nation();
    owner == game.header.view_nation() as u8 || game.header.is_whole_map_shown()
}

fn unit_record(game: &Game, unit: i16) -> &Unit {
    usize::try_from(unit)
        .ok()
        .and_then(|unit| game.units.records.get(unit))
        .unwrap_or_else(|| panic!("{ROUTINE} reads unit {unit}, outside the unit table"))
}

fn is_cheating_with_the_whole_map(game: &Game) -> bool {
    game.header.is_whole_map_shown() && game.header.is_cheat_menu_shown()
}

fn write_the_selected_unit(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    asking: &mut Asking,
    pen: &mut Pen,
    cursor: Square,
) {
    let unit = game.header.selected_unit();
    let piece_x = pen.left(pen.column.wrapping_add(SELECTED_PIECE_INDENT));
    let piece_y = pen.top(pen.row.wrapping_sub(SELECTED_PIECE_RAISE));
    piece_draw(
        game,
        host,
        pen.port,
        unit,
        PLAIN_PIECE,
        piece_x,
        piece_y,
        PIECE_MODE,
    );
    let beside = pen.column.wrapping_add(SELECTED_LINES_INDENT);
    let mut moves_line = [TERMINATOR; LINE_BYTES];
    let moves_label = game.data_words.info_labels[LABEL_MOVES];
    say_string(&mut moves_line, &game.text_pool, moves_label);
    space_string(&mut moves_line);
    say_moves_left(&mut moves_line, game, unit);
    host.set_text_color(HEADING_COLOR);
    pen.write_at(host, &moves_line, beside, pen.row);
    let second_row = font_height_1058_be4f(&pen.font).wrapping_add(pen.row);
    let shows_region = game.header.is_cheat_menu_shown()
        && (game.header.is_whole_map_shown() || game.header.view_override() != 0);
    let place_line = place_line(game, cursor, shows_region);
    pen.write_at(host, &place_line, beside, second_row);
    pen.move_down_past_a_picture(PICTURE_SIZE, SELECTED_GAP);
    pen.write_line(host, &unit_name_line(game, unit));
    if job_of_unit(game, unit) >= 0 {
        let mut line = [TERMINATOR; LINE_BYTES];
        say_special(&mut line, game, unit, 1);
        write_detail_line(host, pen, &line);
    }
    let kind = unit_record(game, unit).kind();
    if kind == UnitKind::PIONEERS {
        let mut line = [TERMINATOR; LINE_BYTES];
        open_string(&mut line);
        say_tools(&mut line, game, unit);
        close_string(&mut line);
        write_detail_line(host, pen, &line);
    }
    if kind == UnitKind::TREASURE_TRAIN {
        let mut line = [TERMINATOR; LINE_BYTES];
        open_string(&mut line);
        say_treasure(&mut line, game, unit);
        close_string(&mut line);
        write_detail_line(host, pen, &line);
    }
    let line = selected_orders_line(game, host, asking, unit);
    write_detail_line(host, pen, &line);
}

fn write_detail_line(host: &mut impl Drawing, pen: &mut Pen, line: &Line) {
    host.set_text_color(DETAIL_COLOR);
    pen.write_line(host, line);
}

/// Moves left, in whole moves and thirds: "2", "1 2/3", "1/3".
fn say_moves_left(line: &mut Line, game: &Game, unit: i16) {
    let used = unit_record(game, unit).moves_used();
    let left = i16::from(move_rate(game, unit)).wrapping_sub(i16::from(used));
    let left = max_int_1058_c226(0, left);
    let thirds = left % 3;
    let whole_moves = left / 3;
    if whole_moves != 0 || thirds == 0 {
        say_number(line, whole_moves);
        if thirds != 0 {
            space_string(line);
        }
    }
    if thirds != 0 {
        say_number(line, thirds);
        append_text(line, b"/3", ROUTINE);
    }
}

/// "Location: (x,y)", with the body of land or water after it when asked.
fn place_line(game: &Game, cursor: Square, shows_region: bool) -> Line {
    let mut line = [TERMINATOR; LINE_BYTES];
    let label = game.data_words.info_labels[LABEL_LOCATION];
    say_string(&mut line, &game.text_pool, label);
    space_string(&mut line);
    open_string(&mut line);
    say_number(&mut line, cursor.x);
    comma_string(&mut line);
    say_number(&mut line, cursor.y);
    close_string(&mut line);
    if shows_region {
        space_string(&mut line);
        say_number(&mut line, i16::from(continent_at(game, cursor.x, cursor.y)));
    }
    line
}

fn unit_name_line(game: &Game, unit: i16) -> Line {
    let mut line = [TERMINATOR; LINE_BYTES];
    if is_cheating_with_the_whole_map(game) {
        say_number(&mut line, unit);
        space_string(&mut line);
    }
    let record = unit_record(game, unit);
    let owner = i16::from(record.owner_nation());
    let abbreviation = word_of(&game.data_words.nation_abbreviations, owner, ROUTINE);
    say_string(&mut line, &game.text_pool, abbreviation);
    space_string(&mut line);
    say_kind_name(&mut line, game, record.kind());
    line
}

fn say_kind_name(line: &mut Line, game: &Game, kind: UnitKind) {
    let name = kind_name(&game.unit_types, kind, ROUTINE);
    say_string(line, &game.text_pool, name);
}

fn say_tools(line: &mut Line, game: &Game, unit: i16) {
    say_number(line, i16::from(unit_record(game, unit).tools()));
    space_string(line);
    say_string(line, &game.text_pool, game.goods_name_words[TOOLS as usize]);
}

fn say_treasure(line: &mut Line, game: &Game, unit: i16) {
    let titles = &game.data_words.colony_titles;
    say_string(line, &game.text_pool, titles[TITLE_GOLD]);
    space_string(line);
    let hundreds = i16::from(unit_record(game, unit).specialty().0 as u8);
    say_number(line, hundreds.wrapping_mul(GOLD_PER_TREASURE_STEP));
}

fn selected_orders_line(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    asking: &mut Asking,
    unit: i16,
) -> Line {
    let mut line = [TERMINATOR; LINE_BYTES];
    let orders = unit_record(game, unit).orders();
    say_order_word(&mut line, game, orders);
    space_string(&mut line);
    if orders == Orders::GO_TO {
        say_destination(&mut line, game, host, asking, unit);
    } else if orders == Orders::TRADE_ROUTE {
        say_number(&mut line, route_number(game, unit));
        open_string(&mut line);
        say_destination(&mut line, game, host, asking, unit);
        close_string(&mut line);
    }
    line
}

fn say_order_word(line: &mut Line, game: &Game, orders: Orders) {
    let word = word_of(&game.data_words.orders, i16::from(orders.0), ROUTINE);
    say_string(line, &game.text_pool, word);
}

fn route_number(game: &Game, unit: i16) -> i16 {
    get_unit_route(&game.units, unit).wrapping_add(1)
}

fn say_destination(
    line: &mut Line,
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    asking: &mut Asking,
    unit: i16,
) {
    let record = unit_record(game, unit);
    let destination = Square {
        x: i16::from(record.destination_x()),
        y: i16::from(record.destination_y()),
    };
    let asker = Asker {
        nation: i16::from(record.owner_nation()),
        names_sea_lanes: true,
    };
    let (controls, report, fonts) = (&mut *asking.controls, &mut *asking.report, asking.fonts);
    say_where(
        game,
        host,
        controls,
        report,
        line,
        destination,
        asker,
        fonts,
    );
}

/// Without a selected unit: where the square is and, for land the viewer has seen, who
/// holds it.
fn write_the_place(
    game: &Game,
    host: &mut impl Drawing,
    pen: &mut Pen,
    cursor: Square,
    is_square_known: bool,
) {
    host.set_text_color(HEADING_COLOR);
    let shows_region = game.header.is_whole_map_shown() || game.header.view_override() != 0;
    pen.write_line(host, &place_line(game, cursor, shows_region));
    if is_square_known && !terrain_is_ocean(game, cursor.x, cursor.y) {
        pen.write_line(host, &owner_line(game, cursor));
    }
}

fn owner_line(game: &Game, cursor: Square) -> Line {
    let mut line = [TERMINATOR; LINE_BYTES];
    let owner = i16::from(owner_of(game, cursor.x, cursor.y));
    let tribes_from = i16::from(EUROPEAN_NATION_COUNT);
    if owner < 0 {
        say_string(&mut line, &game.text_pool, game.misc_words[MISC_WILDERNESS]);
    } else if owner < tribes_from {
        append_text(&mut line, get_america_name(game, owner), ROUTINE);
    } else {
        let adjective = tribe_adjective(game, owner.wrapping_sub(tribes_from));
        say_string(&mut line, &game.text_pool, adjective);
        space_string(&mut line);
        say_string(&mut line, &game.text_pool, game.misc_words[MISC_LAND]);
    }
    line
}

fn tribe_adjective(game: &Game, tribe: i16) -> i16 {
    usize::try_from(tribe)
        .ok()
        .and_then(|tribe| game.tribe_words.get(tribe))
        .map(|words| words.adjective())
        .unwrap_or_else(|| {
            panic!("{ROUTINE} reads the adjective of tribe {tribe}, past the tribes")
        })
}

/// The square's terrain and river, then in parentheses its road, ploughing, resource and
/// rumour. A square never seen is only said to be unexplored.
fn write_the_terrain(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    pen: &mut Pen,
    cursor: Square,
    is_square_known: bool,
) {
    let terrain_byte = map_get(game, cursor.x, cursor.y);
    if !is_square_known {
        write_info_terrain2(game, host, pen, UNEXPLORED_WORD);
        return;
    }
    let mut terrain = terrain_at(game, cursor.x, cursor.y);
    if terrain == i16::from(OCEAN) && continent_at(game, cursor.x, cursor.y) != HIGH_SEAS_REGION {
        terrain = LAKE;
    }
    let column = pen.left(pen.column);
    let mut row = pen.top(pen.row);
    info_terrain(game, host, pen.port, terrain, column, &mut row);
    pen.row = row.wrapping_sub(pen.area.top);
    if terrain_byte & RIVER_BIT != 0 {
        let river = match terrain_byte & MAJOR_RIVER_BIT != 0 {
            true => MAJOR_RIVER_WORD,
            false => MINOR_RIVER_WORD,
        };
        write_info_terrain2(game, host, pen, river);
    }
    let features = feature_get(game, cursor.x, cursor.y);
    if features & (SETTLEMENT_FEATURE | ROAD_FEATURE) != 0 {
        pen.write_line(host, &bracketed_line(game, game.misc_words[MISC_ROAD]));
    }
    if feature_get(game, cursor.x, cursor.y) & PLOWED_FEATURE != 0 {
        pen.write_line(host, &bracketed_line(game, game.misc_words[MISC_PLOWED]));
    }
    let resource = resource_at(game, cursor.x, cursor.y);
    if resource != NO_RESOURCE {
        let name = word_of(&game.resource_names, resource, ROUTINE);
        pen.write_line(host, &bracketed_line(game, name));
    }
    if lost_city_at(game, cursor.x, cursor.y) {
        let rumour = game.misc_words[MISC_LOST_CITY_RUMOR];
        pen.write_line(host, &bracketed_line(game, rumour));
    }
}

fn write_info_terrain2(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    pen: &mut Pen,
    feature: i16,
) {
    let column = pen.left(pen.column);
    let mut row = pen.top(pen.row);
    info_terrain2(game, host, pen.port, feature, column, &mut row);
    pen.row = row.wrapping_sub(pen.area.top);
}

fn bracketed_line(game: &Game, word: i16) -> Line {
    let mut line = [TERMINATOR; LINE_BYTES];
    open_string(&mut line);
    say_string(&mut line, &game.text_pool, word);
    close_string(&mut line);
    line
}

fn write_the_selected_cargo(game: &Game, host: &mut (impl Drawing + WindowSystem), pen: &mut Pen) {
    let unit = game.header.selected_unit();
    let record = unit_record(game, unit);
    let holds = unit_type_byte(&game.unit_types, record.kind(), HOLDS_OFFSET, ROUTINE);
    if holds == 0 || record.cargo_count() == 0 {
        return;
    }
    let mut line = [TERMINATOR; LINE_BYTES];
    say_string(
        &mut line,
        &game.text_pool,
        game.data_words.info_labels[LABEL_WITH],
    );
    host.set_text_color(HEADING_COLOR);
    pen.write_at(host, &line, pen.column, pen.row);
    let cargo_column = pen.text_end(host, &line, LABEL_TO_PICTURES);
    let (x, y) = (
        pen.left(cargo_column),
        pen.top(pen.row.wrapping_sub(CARGO_RAISE)),
    );
    info_cargo(game, host, pen.port, unit, x, y);
    pen.move_down_past_a_picture(CARGO_SIZE, 0.0);
}

/// A colony the viewer can see: its picture and name and, for the viewer's own colony or
/// with the whole map shown, its goods and the goods it asks for.
fn write_the_colony(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    asking: &mut Asking,
    pen: &mut Pen,
    cursor: Square,
) {
    let (controls, report, fonts) = (&mut *asking.controls, &mut *asking.report, asking.fonts);
    let colony = find_colony(game, host, controls, report, cursor.x, cursor.y, fonts);
    if colony < 0 || !can_see(game, colony, game.header.view_nation()) {
        return;
    }
    let name_column = pen.column.wrapping_add(SITE_NAME_INDENT);
    let fort_x = pen.left(pen.column.wrapping_add(FORT_INDENT));
    let fort_y = pen.top(pen.row);
    fort_draw(
        game,
        host,
        pen.port,
        colony,
        fort_x,
        fort_y,
        pen.shape.width,
        false,
        false,
    );
    host.set_text_color(HEADING_COLOR);
    let record = &game.colonies[colony as usize];
    let name = terminated_text(&record.0, colony::NAME_OFFSET, ROUTINE);
    pen.write_text_at(
        host,
        name,
        name_column,
        pen.row.wrapping_add(COLONY_NAME_DROP),
    );
    pen.move_down_past_a_picture(PICTURE_SIZE, COLONY_GAP);
    let owner = record.nation();
    if owner != game.header.view_nation() as u8 && !game.header.is_whole_map_shown() {
        return;
    }
    write_the_goods(game, host, pen, record, name_column);
    write_the_export(game, host, pen, record);
}

fn write_the_goods(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    pen: &mut Pen,
    colony: &Colony,
    name_column: i16,
) {
    let mut heading = [TERMINATOR; LINE_BYTES];
    let label = game.data_words.info_labels[LABEL_GOODS_WITH];
    say_string(&mut heading, &game.text_pool, label);
    let order = goods_by_worth(game, colony);
    let row = GoodsRow {
        order,
        stocks: core::array::from_fn(|goods| colony.stock(goods)),
        heading,
    };
    let mut picture_base = PICTURE_BASE_LEFT_BY_SORTING;
    let eighths = row.eighths_that_fit(game, host, pen, name_column, &mut picture_base);
    host.set_sprite_scale(eighths, WHOLE);
    let shown = row.draw(game, host, pen, eighths, &mut picture_base);
    host.set_sprite_scale(pen.shape.width, pen.shape.height);
    if shown != 0 {
        pen.move_down_past_a_picture(PICTURE_SIZE, GOODS_GAP);
    }
}

/// The colony's goods in rising order of their worth to its owner: what a hundred of the
/// stock fetch in Europe, muskets and tools weighed as nearly nothing and horses as nothing
/// below a hundred and fifty.
fn goods_by_worth(game: &Game, colony: &Colony) -> [i16; GOODS_KINDS] {
    let owner = usize::from(colony.nation());
    let values = game.goods_values.get(owner).unwrap_or_else(|| {
        panic!("{ROUTINE} reads the goods values of nation {owner}, past the European ones")
    });
    let mut order: [i16; GOODS_KINDS] = core::array::from_fn(|goods| goods as i16);
    let mut worth: [i16; GOODS_KINDS] = core::array::from_fn(|goods| {
        let weight = match goods as i16 {
            MUSKETS | TOOLS => WEIGHT_OF_ARMS,
            HORSES if colony.stock(goods) < HORSES_SHOWN_FROM => 0,
            _ => i16::from(values[goods]) << GOODS_WORTH_SCALE,
        };
        min_int_1058_be68(colony.stock(goods), A_HUNDRED).wrapping_mul(weight)
    });
    sort_16x16(GOODS_KINDS as i16, &mut order, &mut worth);
    order
}

/// The five most valuable goods in stock, drawn after the heading.
struct GoodsRow {
    order: [i16; GOODS_KINDS],
    stocks: [i16; GOODS_KINDS],
    heading: Line,
}

impl GoodsRow {
    /// The goods in stock, most valuable first, at most five.
    fn shown(&self) -> impl Iterator<Item = (i16, i16)> + '_ {
        self.order
            .iter()
            .rev()
            .map(|&goods| (goods, self.stocks[goods as usize]))
            .filter(|&(_, stock)| stock > 0)
            .take(MOST_GOODS_SHOWN as usize)
    }

    fn is_most_valuable_in_stock(&self) -> bool {
        self.stocks[self.order[GOODS_KINDS - 1] as usize] > 0
    }

    /// Starting whole, the row is drawn an eighth smaller until it fits inside the panel or
    /// it is an eighth of its size.
    fn eighths_that_fit(
        &self,
        game: &Game,
        host: &mut impl WindowSystem,
        pen: &Pen,
        name_column: i16,
        picture_base: &mut i16,
    ) -> i16 {
        let mut eighths = WHOLE;
        let mut row_end = name_column;
        loop {
            // BUG(1995) B144: the row is measured only when the goods sorted most valuable
            // has some in stock.
            if self.is_most_valuable_in_stock() {
                row_end = self.measure(game, host, pen, eighths, picture_base);
            }
            let panel_width = rect_width_1058_bd2d(&pen.area);
            if panel_width >= row_end.wrapping_add(GOODS_ROW_MARGIN) || eighths <= 1 {
                return eighths;
            }
            eighths = eighths.wrapping_sub(1);
        }
    }

    fn measure(
        &self,
        game: &Game,
        host: &mut impl WindowSystem,
        pen: &Pen,
        eighths: i16,
        picture_base: &mut i16,
    ) -> i16 {
        let mut across = 0;
        for (place, (goods, stock)) in self.shown().enumerate() {
            if place == 0 {
                across = pen.text_end(host, &self.heading, LABEL_TO_PICTURES);
            }
            across = self.step_past(game, goods, stock, eighths, across, picture_base);
        }
        across
    }

    /// Moves past half a picture to where it is centred, and on to where the next starts.
    fn step_past(
        &self,
        game: &Game,
        goods: i16,
        stock: i16,
        eighths: i16,
        across: i16,
        picture_base: &mut i16,
    ) -> i16 {
        // BUG(1995) B143: each width is measured on the picture of the goods before it.
        let half_width = half_drawn_width(game, picture_base.wrapping_add(goods), goods, eighths);
        let centre = across
            .wrapping_add(half_width)
            .wrapping_add(GOODS_PICTURE_GAP);
        *picture_base = pictures_for(stock);
        let second_half = if is_drawn_whole(goods) {
            let picture = goods_picture(game, picture_base.wrapping_add(goods));
            sprite_width_1058_c203(picture) / 2
        } else {
            half_width
        };
        centre
            .wrapping_add(second_half)
            .wrapping_add(GOODS_AFTER_PICTURE)
    }

    fn draw(
        &self,
        game: &Game,
        host: &mut (impl Drawing + WindowSystem),
        pen: &Pen,
        eighths: i16,
        picture_base: &mut i16,
    ) -> i16 {
        let mut across = 0;
        let mut shown = 0;
        for (goods, stock) in self.shown() {
            if shown == 0 {
                host.set_text_color(HEADING_COLOR);
                let heading_row = pen.row.wrapping_add(FIRST_LINE_DROP);
                pen.write_at(host, &self.heading, pen.column, heading_row);
                across = pen.text_end(host, &self.heading, LABEL_TO_PICTURES);
            }
            let half_width =
                half_drawn_width(game, picture_base.wrapping_add(goods), goods, eighths);
            let centre = across
                .wrapping_add(half_width)
                .wrapping_add(GOODS_PICTURE_GAP);
            *picture_base = pictures_for(stock);
            let picture = goods_picture(game, picture_base.wrapping_add(goods));
            let (x, y) = (
                pen.left(centre),
                pen.top(pen.row.wrapping_sub(GOODS_PICTURE_RAISE)),
            );
            let second_half = if is_drawn_whole(goods) {
                host.set_sprite_scale(1, 1);
                host.draw_sprite(picture, pen.port, x, y);
                host.set_sprite_scale(eighths, WHOLE);
                sprite_width_1058_c203(picture) / 2
            } else {
                host.draw_sprite(picture, pen.port, x, y);
                half_width
            };
            across = centre
                .wrapping_add(second_half)
                .wrapping_add(GOODS_AFTER_PICTURE);
            shown += 1;
        }
        shown
    }
}

/// Cigars and muskets are drawn whole however small the row is.
fn is_drawn_whole(goods: i16) -> bool {
    goods == CIGARS || goods == MUSKETS
}

fn pictures_for(stock: i16) -> i16 {
    if stock >= A_HUNDRED {
        PICTURES_FOR_A_HUNDRED
    } else {
        PICTURES_FOR_LESS
    }
}

/// Half a picture's width as drawn at `eighths` of its size, rounded to the nearest pixel
/// and then cut toward nought, as the original's floating point does.
fn half_drawn_width(game: &Game, picture: i16, goods: i16, eighths: i16) -> i16 {
    let width = sprite_width_1058_c203(goods_picture(game, picture));
    let drawn_width = if is_drawn_whole(goods) {
        width
    } else {
        let scale = f64::from(eighths) / f64::from(WHOLE);
        (f64::from(width) * scale + 0.5) as i16
    };
    (f64::from(drawn_width) / 2.0) as i16
}

fn goods_picture(game: &Game, picture: i16) -> &Sprite {
    usize::try_from(picture)
        .ok()
        .and_then(|picture| game.icon_sprites.get(picture))
        .unwrap_or_else(|| panic!("{ROUTINE} draws picture {picture}, past the icon pictures"))
}

/// The goods the colony asks for, shown when the whole map is or the view is not overridden.
fn write_the_export(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    pen: &mut Pen,
    colony: &Colony,
) {
    let is_shown = game.header.is_whole_map_shown() || game.header.view_override() >= 0;
    let wanted = colony.wanted_goods();
    if !is_shown || wanted < 0 {
        return;
    }
    let mut line = [TERMINATOR; LINE_BYTES];
    say_string(&mut line, &game.text_pool, game.misc_words[MISC_ASK]);
    pen.write_at(
        host,
        &line,
        pen.column,
        pen.row.wrapping_add(FIRST_LINE_DROP),
    );
    let picture_column = pen.text_end(host, &line, EXPORT_LABEL_GAP);
    let picture = goods_picture(game, FIRST_GOODS_PICTURE.wrapping_add(i16::from(wanted)));
    host.draw_sprite(
        picture,
        pen.port,
        pen.left(picture_column),
        pen.top(pen.row),
    );
    pen.move_down_past_a_picture(PICTURE_SIZE, GOODS_GAP);
}

/// A native settlement: its picture, its tribe and kind, the mission there and the power
/// that most alarms it.
fn write_the_settlement(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    asking: &mut Asking,
    pen: &mut Pen,
    cursor: Square,
) {
    let settlement = find_village(game, cursor.x, cursor.y);
    if settlement < 0 {
        return;
    }
    let name_column = pen.column.wrapping_add(SITE_NAME_INDENT);
    let owner = game.settlements[settlement as usize].owner();
    let tribe = i16::from(owner).wrapping_sub(i16::from(EUROPEAN_NATION_COUNT));
    let (x, y) = (pen.left(pen.column), pen.top(pen.row));
    let (controls, report, fonts) = (&mut *asking.controls, &mut *asking.report, asking.fonts);
    teepee_draw(
        game,
        host,
        controls,
        report,
        pen.port,
        settlement,
        x,
        y,
        pen.shape.width,
        fonts,
    );
    let level = tribe_level(game, tribe);
    let record = &game.settlements[settlement as usize];
    let mission = record.mission();
    let level = match record.is_capital() {
        true => CAPITAL_LEVEL,
        false => level,
    };
    let adjective = strings(&game.text_pool, tribe_adjective(game, tribe));
    pen.write_text_at(
        host,
        adjective,
        name_column,
        pen.row.wrapping_add(FIRST_LINE_DROP),
    );
    let kind_word = settlement_word_of_level(game, level, ROUTINE);
    let kind = strings(&game.text_pool, kind_word);
    pen.write_text_at(
        host,
        kind,
        name_column,
        pen.row.wrapping_add(SECOND_LINE_DROP),
    );
    pen.move_down_past_a_picture(PICTURE_SIZE, SETTLEMENT_GAP);
    if mission >= 0 {
        pen.write_line(host, &mission_line(game, mission));
    }
    let (controls, report, fonts) = (&mut *asking.controls, &mut *asking.report, asking.fonts);
    let alarming_power = village_anger(game, host, controls, report, settlement, fonts).power;
    if alarming_power >= 0 {
        let mut line = [TERMINATOR; LINE_BYTES];
        say_string(&mut line, &game.text_pool, game.misc_words[MISC_ALARMED_BY]);
        space_string(&mut line);
        say_string(&mut line, &game.text_pool, get_name(game, alarming_power));
        pen.write_line(host, &line);
    }
}

fn tribe_level(game: &Game, tribe: i16) -> i16 {
    usize::try_from(tribe)
        .ok()
        .and_then(|tribe| game.tribes.get(tribe))
        .map(|record| i16::from(record.level()))
        .unwrap_or_else(|| panic!("{ROUTINE} reads the level of tribe {tribe}, past the tribes"))
}

/// "English mission", or "Expert mission" for the viewer's own mission with an expert.
fn mission_line(game: &Game, mission: i8) -> Line {
    let mut line = [TERMINATOR; LINE_BYTES];
    let missionary_nation = i16::from(mission & MISSION_NATION_MASK);
    let is_expert = mission & EXPERT_MISSION_FLAG != 0;
    let word = if game.header.view_nation() == missionary_nation && is_expert {
        game.misc_words[MISC_EXPERT]
    } else {
        get_name(game, missionary_nation)
    };
    say_string(&mut line, &game.text_pool, word);
    space_string(&mut line);
    say_string(&mut line, &game.text_pool, game.misc_words[MISC_MISSION]);
    line
}

/// The units on the square: each of the viewer's own, but the selected one while units are
/// moved, with two lines beside it until the panel is full; of another power's stack, only
/// the top unit, when the viewer has seen it.
fn write_the_stack(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    asking: &mut Asking,
    pen: &mut Pen,
    stack_top: i16,
) {
    if stack_top < 0 {
        return;
    }
    let owner_byte = unit_record(game, stack_top).owner_and_flags();
    let viewer = game.header.view_nation();
    if unit_record(game, stack_top).owner_nation() == viewer as u8
        || game.header.is_whole_map_shown()
    {
        write_own_units(game, host, asking, pen, stack_top);
    } else if u16::from(owner_byte) & seen_bit_of(viewer) != 0 {
        write_the_foreign_unit(game, host, pen, stack_top);
    }
}

fn write_own_units(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    asking: &mut Asking,
    pen: &mut Pen,
    stack_top: i16,
) {
    let mut unit = stack_top;
    while unit >= 0 {
        let is_listed =
            game.header.view_mode() == VIEWING_THE_MAP || game.header.selected_unit() != unit;
        if is_listed {
            let room = rect_height_1058_bd4c(&pen.area)
                .wrapping_sub(pen.shape.rows_for(PICTURE_SIZE, 0.0));
            if room <= pen.row {
                host.set_text_color(CUT_OFF_COLOR);
                return;
            }
            write_own_unit(game, host, asking, pen, unit);
        }
        unit = next_unit(&game.units, unit);
    }
}

fn write_own_unit(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    asking: &mut Asking,
    pen: &mut Pen,
    unit: i16,
) {
    host.set_sprite_scale(pen.shape.width, pen.shape.height);
    let piece_x = pen.left(pen.column.wrapping_add(STACK_PIECE_INDENT));
    let piece_y = pen.top(pen.row);
    piece_draw(
        game,
        host,
        pen.port,
        unit,
        PLAIN_PIECE,
        piece_x,
        piece_y,
        PIECE_MODE,
    );
    let beside = pen.column.wrapping_add(STACK_LINES_INDENT);
    write_what_the_unit_is(game, host, pen, unit, beside);
    let second_row = font_height_1058_be4f(&pen.font)
        .wrapping_add(pen.row)
        .wrapping_add(LINE_GAP);
    let line = stack_orders_line(game, host, asking, unit);
    host.set_text_color(DETAIL_COLOR);
    pen.write_at(host, &line, beside, second_row);
    pen.move_down_past_a_picture(PICTURE_SIZE, STACK_GAP);
}

/// A pioneer's tools, a colonist's trade, a treasure's worth, a carrier's cargo, or else
/// the kind of unit.
fn write_what_the_unit_is(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    pen: &Pen,
    unit: i16,
    beside: i16,
) {
    let record = unit_record(game, unit);
    let kind = record.kind();
    let mut line = [TERMINATOR; LINE_BYTES];
    if kind == UnitKind::PIONEERS {
        if record.specialty() == Specialty::PIONEER {
            say_string(&mut line, &game.text_pool, game.misc_words[MISC_EXPERT]);
            space_string(&mut line);
        }
        say_tools(&mut line, game, unit);
    } else if job_of_unit(game, unit) >= 0 {
        say_special(&mut line, game, unit, 0);
    } else if kind == UnitKind::TREASURE_TRAIN {
        say_treasure(&mut line, game, unit);
    } else if is_carrying(game, record) {
        info_cargo(
            game,
            host,
            pen.port,
            unit,
            pen.left(beside),
            pen.top(pen.row),
        );
        return;
    } else {
        say_kind_name(&mut line, game, kind);
    }
    host.set_text_color(DETAIL_COLOR);
    pen.write_at(host, &line, beside, pen.row.wrapping_add(FIRST_LINE_DROP));
}

fn is_carrying(game: &Game, record: &Unit) -> bool {
    let holds = unit_type_byte(&game.unit_types, record.kind(), HOLDS_OFFSET, ROUTINE);
    holds > 0 && record.cargo_count() != 0
}

fn stack_orders_line(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    asking: &mut Asking,
    unit: i16,
) -> Line {
    let mut line = [TERMINATOR; LINE_BYTES];
    if is_cheating_with_the_whole_map(game) {
        say_number(&mut line, unit);
        space_string(&mut line);
    }
    let orders = unit_record(game, unit).orders();
    let has_destination = [
        Orders::GO_TO,
        Orders::MISSION,
        ORDERS_OF_A_PLANNED_MOVE,
        Orders::TRADE_ROUTE,
    ]
    .contains(&orders);
    if has_destination {
        say_destination(&mut line, game, host, asking, unit);
    } else {
        say_order_word(&mut line, game, orders);
    }
    if orders == Orders::TRADE_ROUTE {
        space_string(&mut line);
        open_string(&mut line);
        say_number(&mut line, route_number(game, unit));
        close_string(&mut line);
    }
    line
}

/// Another power's unit the viewer has seen: its picture, its nation and its kind.
/// Privateers fly no nation.
fn write_the_foreign_unit(game: &mut Game, host: &mut impl Drawing, pen: &mut Pen, unit: i16) {
    let piece_x = pen.left(pen.column.wrapping_add(STACK_PIECE_INDENT));
    let piece_y = pen.top(pen.row);
    piece_draw(
        game,
        host,
        pen.port,
        unit,
        FOREIGN_PIECE,
        piece_x,
        piece_y,
        PIECE_MODE,
    );
    let beside = pen.column.wrapping_add(FOREIGN_LINES_INDENT);
    let record = unit_record(game, unit);
    if record.kind() != UnitKind::PRIVATEER {
        let mut line = [TERMINATOR; LINE_BYTES];
        let owner = i16::from(record.owner_nation());
        say_string(&mut line, &game.text_pool, get_adjective(game, owner));
        host.set_text_color(HEADING_COLOR);
        pen.write_at(host, &line, beside, pen.row.wrapping_add(FIRST_LINE_DROP));
    }
    host.set_text_color(DETAIL_COLOR);
    let name = strings(
        &game.text_pool,
        kind_name(&game.unit_types, record.kind(), ROUTINE),
    );
    pen.write_text_at(host, name, beside, pen.row.wrapping_add(SECOND_LINE_DROP));
    pen.move_down_past_a_picture(PICTURE_SIZE, FOREIGN_GAP);
}

/// Each tribe still standing, with its alarm at the viewer.
fn write_the_tribe_alarms(game: &mut Game, host: &mut impl Drawing, pen: &mut Pen) {
    for tribe in 0..TRIBE_COUNT {
        set_tribe(game, tribe);
        if game.tribes[tribe as usize].is_destroyed() {
            continue;
        }
        let mut line = [TERMINATOR; LINE_BYTES];
        let name = get_name(game, game.current.tribe_nation);
        say_string(&mut line, &game.text_pool, name);
        space_string(&mut line);
        say_number(
            &mut line,
            pissed(&game.tribes, tribe, game.header.view_nation()),
        );
        pen.write_line(host, &line);
    }
}

fn caption_the_turn_end(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    window: TitledWindow,
) {
    let caption = match game.is_second_blink_half {
        true => strings(&game.text_pool, game.misc_words[MISC_END_OF_TURN]),
        false => INFO_WINDOW_CAPTION,
    };
    set_window_caption(game, host, window, caption);
}

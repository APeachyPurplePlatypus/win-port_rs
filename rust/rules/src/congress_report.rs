//! The report on the Continental Congress: the bells toward the next founding father or
//! the intervention, the rebels and the tories, the forces of the Crown and of the
//! intervening power, and the fathers the congress has.

use crate::arithmetic::{max_int_1058_c226, min_int_1058_be68};
use crate::button_setup::ButtonSetup;
use crate::control_chain::Controls;
use crate::control_copies::sbutton_dtor_1058_bbb9;
use crate::current::set_europe;
use crate::drawing::{
    font_height_1058_be4f, port_width_1058_be8e, sprite_height_1058_c24c, Font, Port,
};
use crate::drawn_icons::{draw_icon_row, draw_multi_icon_row, icon};
use crate::event_table::Handler;
use crate::far_pointer::FarPointer;
use crate::fathers::{self, Father, FATHER_COUNT};
use crate::game::{Game, FORCE_KINDS};
use crate::host::{Drawing, SystemControls, WindowSystem};
use crate::icon_row::IconRowPlace;
use crate::independence::freedom_level;
use crate::nation::{has_father, Nation, BELLS_OFFSET, NEXT_FATHER_OFFSET};
use crate::nation_words::{get_adjective, get_true_adjective};
use crate::production_row::{add_multi_icon, reset_multi_icon};
use crate::record::{field_position, table_i16};
use crate::report_buttons::make_report_button;
use crate::screen_area::{rect_width_1058_bd2d, Rect};
use crate::text::{
    close_string, colon_string, open_string, percent_string, say_number, say_string, space_string,
    strings, terminated_text,
};
use crate::unit::UnitKind;
use crate::unit_type::{unit_type_byte, ICON_OFFSET};
use crate::window_classes::ReportWindowParts;
use crate::window_ref::REPORT_WINDOW_DIALOG;

const ROUTINE: &str = "ReportWin_ReportsContinental";
const LINE_BYTES: usize = 0x50;
const FULL_SIZE: (i16, i16) = (1, 1);

const BUTTON_STRIP_HEIGHT: i16 = 0x28;
const FLOOR_BUTTON_ID: i16 = 0xca;
const FLOOR_BUTTON_TITLE: &[u8] = b"View Congress Floor";
const FLOOR_BUTTON_INSET: i16 = 2;
const FLOOR_BUTTON_TOP_ABOVE_THE_BOTTOM: i16 = 0x23;
const FLOOR_BUTTON_BOTTOM_ABOVE_THE_BOTTOM: i16 = 5;
/// Where the original keeps [`show_floor`](crate::congress_hall::show_floor), which the
/// report's button names as the routine its click calls.
pub const SHOW_FLOOR: Handler = Handler(0x1058_6ff7);

const TITLE_COLOR: u8 = 0xf9;
const TITLE_DOWN: i16 = 0x12;
const TITLE_CENTRED: i16 = 0x10;
const TEXT_COLOR: u8 = 0xff;
const FATHER_NAME_COLOR: u8 = 0xc;
const LEFT_ALIGNED: i16 = 1;

const BLOCKS_LEFT: i16 = 0xa;
const FIRST_BLOCK_DOWN: i16 = 0x37;
const GAP_BELOW_A_LINE: i16 = 2;
const ROW_INSET: i16 = 0xa;
const ROW_RAISED: i16 = 5;
const GAP_BELOW_A_BLOCK: i16 = 2 + 0xc;
const BELL_PICTURE: i16 = 0x3f;
/// The picture whose height the row of bells is given.
const BELL_ROW_HEIGHT_PICTURE: i16 = 0x3e;
const EMPTY_HOLD_PICTURE: i16 = 123;
const BELL_ROW_STYLE: i16 = 1;
const BELL_ROW_RIGHT_MARGIN: i16 = 0x14;
const UNIT_ROW_RIGHT_MARGIN: i16 = 0x1e;
const PEOPLE_ROW_GAP: i16 = 4;
const ROYAL_FORCE_ROW_GAP: i16 = 4;
const INTERVENTION_FORCE_ROW_GAP: i16 = 2;
const REBEL_PICTURE: i16 = 0x7c;
const TORY_PICTURE: i16 = 0x7d;
const NONE_MARKED: i16 = 0;
const SPACES_BETWEEN_SENTIMENTS: usize = 3;
const PERCENT: i16 = 100;

const FATHERS_PER_LINE: i16 = 4;
const FATHER_COLUMN_WIDTH: i16 = 0x96;

const MISC_IN: usize = 26;
const MISC_CONTINENTAL_CONGRESS_ACTIVITIES: usize = 37;
const MISC_REBEL: usize = 69;
const MISC_TORY: usize = 70;
const MISC_SENTIMENT: usize = 71;
const MISC_EXPEDITIONARY_FORCE: usize = 85;
const MISC_FOUNDING_FATHERS: usize = 89;
const MISC_INTERVENTION_FORCE: usize = 111;
const MISC_NEXT_CONTINENTAL_CONGRESS: usize = 112;
const MISC_INTERVENTION: usize = 113;

/// Where each kind of unit is counted in a force's four counts.
const FORCE_FOOT: usize = 0;
const FORCE_HORSE: usize = 1;
const FORCE_FLEET: usize = 2;
const FORCE_GUNS: usize = 3;
/// The kinds of unit of each force's row, in the order the row shows them, with where each
/// is counted.
const ROYAL_FORCE_ROW: [(UnitKind, usize); FORCE_KINDS] = [
    (UnitKind::REGULARS, FORCE_FOOT),
    (UnitKind::CAVALRY, FORCE_HORSE),
    (UnitKind::ARTILLERY, FORCE_GUNS),
    (UnitKind::MAN_O_WAR, FORCE_FLEET),
];
const INTERVENTION_FORCE_ROW: [(UnitKind, usize); FORCE_KINDS] = [
    (UnitKind::CONTINENTAL_ARMY, FORCE_FOOT),
    (UnitKind::CONTINENTAL_CAVALRY, FORCE_HORSE),
    (UnitKind::ARTILLERY, FORCE_GUNS),
    (UnitKind::MAN_O_WAR, FORCE_FLEET),
];

/// The original's `ReportWin_ReportsContinental`: makes the power current and shows the
/// report on its Continental Congress: a strip along the bottom with a new button that
/// shows the congress's floor, the report's title, the bells the power has toward the
/// next founding father or toward the intervention, its rebels and tories, the forces of
/// the Crown and of the intervening power while they have any, and the founding fathers
/// the power has, four to a line.
///
/// Panics for a power past the table of powers, and for a line longer than the 80 bytes
/// the original writes it in.
pub fn report_win_reports_continental(
    game: &mut Game,
    host: &mut (impl Drawing + SystemControls + WindowSystem),
    controls: &mut Controls,
    window: &mut ReportWindowParts,
    nation: i16,
) {
    host.set_sprite_scale(FULL_SIZE.0, FULL_SIZE.1);
    let frame = window.child.frame.rect;
    let port = window.child.window.port;
    let button_strip = Rect {
        top: frame.bottom.wrapping_sub(BUTTON_STRIP_HEIGHT),
        ..frame
    };
    host.draw_raised_rect(&port, &button_strip);
    remake_floor_button(game, host, controls, window, nation);
    set_europe(game, nation);
    host.set_text_color(TITLE_COLOR);
    host.draw_text(
        &port,
        &game.fonts.report,
        strings(
            &game.text_pool,
            game.misc_words[MISC_CONTINENTAL_CONGRESS_ACTIVITIES],
        ),
        port_width_1058_be8e(&port) / 2,
        frame.top.wrapping_add(TITLE_DOWN),
        TITLE_CENTRED,
    );
    let mut page = ReportPage {
        port,
        frame,
        down: FIRST_BLOCK_DOWN,
    };
    write_bells(game, host, &mut page, nation);
    write_sentiment(game, host, &mut page, nation);
    let royal_force = Force {
        power: nation,
        adjective: get_true_adjective,
        name: MISC_EXPEDITIONARY_FORCE,
        row: ROYAL_FORCE_ROW,
        counts: game.header.royal_forces(),
        gap: ROYAL_FORCE_ROW_GAP,
    };
    let intervention_force = Force {
        power: game.header.intervention_nation(),
        adjective: get_adjective,
        name: MISC_INTERVENTION_FORCE,
        row: INTERVENTION_FORCE_ROW,
        counts: game.header.intervention_forces(),
        gap: INTERVENTION_FORCE_ROW_GAP,
    };
    for force in [royal_force, intervention_force] {
        if force.size() != 0 {
            write_force(game, host, &mut page, &force);
        }
    }
    write_fathers(game, host, &mut page, nation);
}

/// Deletes the button the report made before, if any, and makes the one that shows the
/// congress's floor across the bottom strip.
fn remake_floor_button(
    game: &mut Game,
    host: &mut (impl SystemControls + WindowSystem),
    controls: &mut Controls,
    window: &mut ReportWindowParts,
    nation: i16,
) {
    let dialog = &mut window.child.window.dialog;
    let made_before = window.report.made_buttons.extra;
    if made_before != FarPointer::NONE {
        sbutton_dtor_1058_bbb9(host, controls, dialog, made_before);
        controls.let_go_of(made_before);
    }
    let frame = window.child.frame.rect;
    let setup = ButtonSetup {
        window: REPORT_WINDOW_DIALOG,
        id: FLOOR_BUTTON_ID,
        area: Rect {
            left: frame.left.wrapping_add(FLOOR_BUTTON_INSET),
            top: frame.bottom.wrapping_sub(FLOOR_BUTTON_TOP_ABOVE_THE_BOTTOM),
            right: frame.right.wrapping_sub(FLOOR_BUTTON_INSET),
            bottom: frame
                .bottom
                .wrapping_sub(FLOOR_BUTTON_BOTTOM_ABOVE_THE_BOTTOM),
        },
        title: FLOOR_BUTTON_TITLE,
    };
    // The button's action takes no arguments, so the power whose floor it shows is kept
    // where the action reads it.
    game.congress_nation = nation;
    window.report.made_buttons.extra =
        make_report_button(controls, host, dialog, &setup, SHOW_FLOOR);
}

/// Where the report's blocks are written: the window, and how far below the frame's top
/// the next block starts.
struct ReportPage {
    port: Port,
    frame: Rect,
    down: i16,
}

impl ReportPage {
    /// Writes a line in a colour and a font at the left of the blocks, `down` from the
    /// frame's top.
    fn write_line(
        &self,
        host: &mut impl Drawing,
        line: &[u8],
        color: u8,
        font: &Font,
        across: i16,
    ) {
        host.set_text_color(color);
        host.draw_text(
            &self.port,
            font,
            terminated_text(line, 0, ROUTINE),
            self.frame.left.wrapping_add(across),
            self.frame.top.wrapping_add(self.down),
            LEFT_ALIGNED,
        );
    }

    /// Writes a block's line in white and moves below it.
    fn write_block_line(&mut self, game: &Game, host: &mut impl Drawing, line: &[u8]) {
        let font = game.fonts.small;
        self.write_line(host, line, TEXT_COLOR, &font, BLOCKS_LEFT);
        self.down = self
            .down
            .wrapping_add(font_height_1058_be4f(&font))
            .wrapping_add(GAP_BELOW_A_LINE);
    }

    /// Where a row of pictures below a block's line starts.
    fn row_start(&self) -> (i16, i16) {
        (
            self.frame
                .left
                .wrapping_add(BLOCKS_LEFT)
                .wrapping_add(ROW_INSET),
            self.frame
                .top
                .wrapping_add(self.down)
                .wrapping_sub(ROW_RAISED),
        )
    }

    /// Moves below a row of pictures as high as `picture`.
    fn move_below_row(&mut self, game: &Game, picture: i16) {
        let height = sprite_height_1058_c24c(icon(game, picture, ROUTINE));
        self.down = self
            .down
            .wrapping_add(height)
            .wrapping_add(GAP_BELOW_A_BLOCK);
    }
}

/// Writes what the power's bells are counted toward, the next founding father or the
/// intervention, with the counts in figures while the cheat menu is shown, and a row of
/// bells with those the power has marked out.
fn write_bells(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    page: &mut ReportPage,
    nation: i16,
) {
    let mut line = [0u8; LINE_BYTES];
    if !game.header.is_independence_declared() {
        say_string(
            &mut line,
            &game.text_pool,
            game.misc_words[MISC_NEXT_CONTINENTAL_CONGRESS],
        );
        colon_string(&mut line);
        let next_father = current_nation_i16(game, NEXT_FATHER_OFFSET);
        if next_father >= 0 {
            open_string(&mut line);
            say_string(&mut line, &game.text_pool, father_name(game, next_father));
            close_string(&mut line);
        }
    } else if !game.header.is_intervention_declared() {
        let adjective = get_adjective(game, game.header.intervention_nation());
        say_string(&mut line, &game.text_pool, adjective);
        space_string(&mut line);
        say_string(
            &mut line,
            &game.text_pool,
            game.misc_words[MISC_INTERVENTION],
        );
        colon_string(&mut line);
    }
    let bells = current_nation_i16(game, BELLS_OFFSET);
    let mut bells_needed = freedom_level(game, nation);
    if game.header.is_intervention_declared() {
        bells_needed = max_int_1058_c226(bells_needed, bells);
    }
    let bells_had = min_int_1058_be68(bells_needed, bells);
    if game.header.is_cheat_menu_shown() {
        space_string(&mut line);
        open_string(&mut line);
        say_number(&mut line, bells_needed.wrapping_sub(bells_had));
        space_string(&mut line);
        say_string(&mut line, &game.text_pool, game.misc_words[MISC_IN]);
        space_string(&mut line);
        say_number(&mut line, bells_needed);
        close_string(&mut line);
    }
    page.write_block_line(game, host, &line);
    let place = IconRowPlace {
        span: rect_width_1058_bd2d(&page.frame).wrapping_sub(BELL_ROW_RIGHT_MARGIN),
        wider_span: 0,
        style: BELL_ROW_STYLE,
    };
    draw_icon_row(
        game,
        host,
        &page.port,
        BELL_PICTURE,
        bells_needed,
        bells_had,
        page.row_start(),
        place,
        NONE_MARKED,
    );
    page.move_below_row(game, BELL_ROW_HEIGHT_PICTURE);
}

/// Writes the shares of the power's colonists who back independence and who back the
/// Crown, and a row of rebels and tories.
fn write_sentiment(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    page: &mut ReportPage,
    nation: i16,
) {
    let rebel_sentiment = game.header.rebel_sentiment();
    let population = max_int_1058_c226(nation_population(game, nation), 1);
    let rebels = (i32::from(population) * i32::from(rebel_sentiment) / i32::from(PERCENT)) as i16;
    let tories = population.wrapping_sub(rebels);
    let mut line = [0u8; LINE_BYTES];
    say_sentiment(game, &mut line, MISC_REBEL, rebel_sentiment);
    for _ in 0..SPACES_BETWEEN_SENTIMENTS {
        space_string(&mut line);
    }
    say_sentiment(
        game,
        &mut line,
        MISC_TORY,
        PERCENT.wrapping_sub(rebel_sentiment),
    );
    let font = game.fonts.small;
    page.write_line(host, &line, TEXT_COLOR, &font, BLOCKS_LEFT);
    page.down = page.down.wrapping_add(font_height_1058_be4f(&font));
    reset_multi_icon(&mut game.production_row);
    add_multi_icon(&mut game.production_row, REBEL_PICTURE, rebels, NONE_MARKED);
    add_multi_icon(&mut game.production_row, TORY_PICTURE, tories, NONE_MARKED);
    draw_unit_row(game, host, page, PEOPLE_ROW_GAP);
}

/// Adds "<side> sentiment: <percent>%" to the line.
fn say_sentiment(game: &Game, line: &mut [u8], side: usize, percent: i16) {
    say_string(line, &game.text_pool, game.misc_words[side]);
    space_string(line);
    say_string(line, &game.text_pool, game.misc_words[MISC_SENTIMENT]);
    colon_string(line);
    say_number(line, percent);
    percent_string(line);
}

/// A force that may come to fight in the war of independence: whose it is, how its line
/// names it, and the units of its row with how many of each it has.
struct Force {
    power: i16,
    adjective: fn(&Game, i16) -> i16,
    name: usize,
    row: [(UnitKind, usize); FORCE_KINDS],
    counts: [i16; FORCE_KINDS],
    gap: i16,
}

impl Force {
    fn size(&self) -> i16 {
        self.counts
            .iter()
            .fold(0, |sum, count| sum.wrapping_add(*count))
    }
}

/// Writes "<power's adjective> <force>:" and a row of the force's units, each kind with
/// its count written over it.
fn write_force(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    page: &mut ReportPage,
    force: &Force,
) {
    let mut line = [0u8; LINE_BYTES];
    say_string(
        &mut line,
        &game.text_pool,
        (force.adjective)(game, force.power),
    );
    space_string(&mut line);
    say_string(&mut line, &game.text_pool, game.misc_words[force.name]);
    colon_string(&mut line);
    page.write_block_line(game, host, &line);
    reset_multi_icon(&mut game.production_row);
    for (unit, counted_at) in force.row {
        let picture = unit_icon(game, unit);
        add_multi_icon(
            &mut game.production_row,
            picture,
            force.counts[counted_at],
            NONE_MARKED,
        );
    }
    game.draw_labels = 1;
    draw_unit_row(game, host, page, force.gap);
    game.draw_labels = 0;
}

/// Draws the row of pictures put together below a block's line, and moves below it.
fn draw_unit_row(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    page: &mut ReportPage,
    gap: i16,
) {
    let (x, y) = page.row_start();
    let available = rect_width_1058_bd2d(&page.frame).wrapping_sub(UNIT_ROW_RIGHT_MARGIN);
    draw_multi_icon_row(game, host, &page.port, x, y, available, gap);
    page.move_below_row(game, EMPTY_HOLD_PICTURE);
}

/// Writes the founding fathers' heading and the name of each father the power has, four
/// to a line.
fn write_fathers(game: &Game, host: &mut impl Drawing, page: &mut ReportPage, nation: i16) {
    let mut line = [0u8; LINE_BYTES];
    say_string(
        &mut line,
        &game.text_pool,
        game.misc_words[MISC_FOUNDING_FATHERS],
    );
    colon_string(&mut line);
    page.write_block_line(game, host, &line);
    let heading_font = game.fonts.heading;
    let mut across = BLOCKS_LEFT;
    let mut on_this_line = 0;
    for father in 0..FATHER_COUNT as i16 {
        if !has_father(&game.nations, nation, father) {
            continue;
        }
        let mut name = [0u8; LINE_BYTES];
        say_string(&mut name, &game.text_pool, father_name(game, father));
        page.write_line(host, &name, FATHER_NAME_COLOR, &heading_font, across);
        on_this_line += 1;
        across = across.wrapping_add(FATHER_COLUMN_WIDTH);
        if on_this_line >= FATHERS_PER_LINE {
            on_this_line = 0;
            page.down = page
                .down
                .wrapping_add(font_height_1058_be4f(&heading_font))
                .wrapping_add(GAP_BELOW_A_LINE);
            across = BLOCKS_LEFT;
        }
    }
}

fn current_nation_i16(game: &Game, offset: usize) -> i16 {
    let position = field_position::<Nation>(game.current.nation, offset);
    table_i16(&game.nations, position, ROUTINE)
}

fn father_name(game: &Game, father: i16) -> i16 {
    table_i16(
        &game.fathers,
        field_position::<Father>(father, fathers::NAME_OFFSET),
        ROUTINE,
    )
}

fn unit_icon(game: &Game, unit: UnitKind) -> i16 {
    i16::from(unit_type_byte(&game.unit_types, unit, ICON_OFFSET, ROUTINE))
}

fn nation_population(game: &Game, nation: i16) -> i16 {
    match usize::try_from(nation)
        .ok()
        .and_then(|nation| game.standings.populations.get(nation))
    {
        Some(&population) => i16::from(population),
        None => panic!("{ROUTINE} reads the population of power {nation}"),
    }
}

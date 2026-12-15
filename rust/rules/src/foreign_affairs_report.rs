//! The foreign affairs report: what a European power knows of each of the four powers.

use crate::advisor_reports::draw_adviser_title;
use crate::control_chain::Controls;
use crate::current::set_europe;
use crate::diplomacy::get_treaty;
use crate::drawing::{Font, Port};
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::nation::{self, has_father, leader_name, Nation, SUPPORT_OFFSET};
use crate::nation_words::get_adjective;
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_byte};
use crate::screen_area::Rect;
use crate::text::{
    append_text, colon_string, say_number, say_string, space_string, terminated_text,
};
use crate::text_dialogs::popm;
use crate::window_classes::{report_win_done, ReportWindowParts};
use crate::window_object::ChildWindow;
use crate::window_system::msget_text_length_1058_be29;

const ROUTINE: &str = "ReportWin_ReportsForeign";

const MISC_REBELS: usize = 86;
const MISC_TORIES: usize = 87;
const MISC_FOREIGN_AFFAIRS_REPORT: usize = 93;
const MISC_S: usize = 94;
const MISC_COLONIES: usize = 95;
const MISC_POPULATION: usize = 96;
const MISC_AVERAGE_COLONY: usize = 97;
const MISC_MILITARY_POWER: usize = 98;
const MISC_NAVAL_POWER: usize = 99;
const MISC_MERCHANT_MARINE: usize = 100;
const MISC_WAR: usize = 101;
const MISC_PEACE: usize = 102;
const MISC_WITHDRAWN_FROM_NEW_WORLD: usize = 190;
const MISC_FREE: usize = 191;

const NOT_AVAILABLE_MESSAGE: &[u8] = b"FOREIGNNOTAVAIL";
const NOT_AVAILABLE_FIGURE: i16 = 1;

const FATHER_JAN_DE_WITT: i16 = 4;
const INDEPENDENCE_DECLARED_FLAG: u8 = 4;
const MET_TREATY_FLAG: i16 = 0x20;
const PEACE_TREATY_FLAG: i16 = 0x40;
const PRIVATEER: usize = 16;
const FRIGATE: usize = 17;
/// The military power is kept in eighths of what the report shows, the naval power counts
/// each fighting ship as eight.
const POWER_SHIFT: u32 = 3;
const PERCENT: i16 = 100;

const POWER_COUNT: i16 = 4;
const LINE_BYTES: usize = 0x50;
const MARGIN: i16 = 4;
const FIRST_BLOCK_DOWN: i16 = 0x24;
const BLOCK_HEIGHT: i16 = 0x64;
const RULE_ABOVE_BLOCK: i16 = 3;
const RULE_LENGTH: i16 = 0x280;
const ROW_HEIGHT: i16 = 0x13;
const COLUMN_WIDTH: i16 = 0xa0;
const PAGE_MIDDLE: i16 = 0x140;
const GAP_AFTER_TEXT: i16 = 2;
const LEFT_ALIGNED: i16 = 5;
const CENTRED: i16 = 0;

const RULE_COLOR: u8 = 0xf;
const LABEL_COLOR: u8 = 0xe;
const NAME_COLOR: u8 = 0xf;
const WITHDRAWN_COLOR: u8 = 7;
const PEACE_COLOR: u8 = 0xff;
const WAR_COLOR: u8 = 0xf9;

type Line = [u8; LINE_BYTES];

/// The original's `ReportWin_ReportsForeign`: makes the power current and shows its
/// foreign affairs report: a block for each of the four powers, ruled off from the next,
/// with its leader and its name; for the power withdrawn from the New World a line that
/// says so, and for the others their figures, shown to a power with Jan de Witt or while the
/// whole map is shown, the powers each has met and whether at war or at peace with them,
/// and, for one that has not declared its independence, its rebels and Tories. Once
/// independence is declared the report is not available: it says so and the window closes.
pub fn report_win_reports_foreign(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    window: &mut ReportWindowParts,
    nation: i16,
    fonts: PopupFonts,
) {
    if game.header.is_independence_declared() {
        popm(
            game,
            host,
            controls,
            window,
            NOT_AVAILABLE_MESSAGE,
            NOT_AVAILABLE_FIGURE,
            fonts,
        );
        report_win_done(game, host, controls, window);
        return;
    }
    set_europe(game, nation);
    let page = Page {
        port: window.child.window.port,
        frame: window.child.frame,
    };
    draw_adviser_title(
        game,
        host,
        &page.port,
        &page.frame,
        MISC_FOREIGN_AFFAIRS_REPORT,
    );
    for power in 0..POWER_COUNT {
        let rule_down = block_top(power).wrapping_sub(RULE_ABOVE_BLOCK);
        host.set_text_color(RULE_COLOR);
        host.draw_line(
            &page.port,
            &Rect {
                left: page.frame.rect.left,
                top: page.frame.rect.top.wrapping_add(rule_down),
                right: page.frame.rect.left.wrapping_add(RULE_LENGTH),
                bottom: page.frame.rect.top.wrapping_add(rule_down),
            },
        );
    }
    let is_shown_figures =
        has_father(&game.nations, nation, FATHER_JAN_DE_WITT) || game.header.is_whole_map_shown();
    for power in 0..POWER_COUNT {
        draw_power_block(game, host, &page, power, is_shown_figures);
    }
}

/// Where the report is drawn: the port, and the frame its places are measured from.
struct Page {
    port: Port,
    frame: ChildWindow,
}

impl Page {
    fn draw(
        &self,
        drawing: &mut impl Drawing,
        font: &Font,
        line: &Line,
        (across, down): (i16, i16),
        alignment: i16,
    ) {
        drawing.draw_text(
            &self.port,
            font,
            terminated_text(line, 0, ROUTINE),
            self.frame.rect.left.wrapping_add(across),
            self.frame.rect.top.wrapping_add(down),
            alignment,
        );
    }
}

fn block_top(power: i16) -> i16 {
    power
        .wrapping_mul(BLOCK_HEIGHT)
        .wrapping_add(FIRST_BLOCK_DOWN)
}

fn draw_power_block(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    page: &Page,
    power: i16,
    is_shown_figures: bool,
) {
    let mut down = block_top(power);
    draw_power_heading(game, host, page, power, down);
    down = down.wrapping_add(ROW_HEIGHT);
    if game.header.mother_country() == power {
        down = down.wrapping_add(ROW_HEIGHT);
        let mut line = [0; LINE_BYTES];
        say_string(
            &mut line,
            &game.text_pool,
            game.misc_words[MISC_WITHDRAWN_FROM_NEW_WORLD],
        );
        host.set_text_color(WITHDRAWN_COLOR);
        page.draw(host, &game.fonts.small, &line, (PAGE_MIDDLE, down), CENTRED);
        return;
    }
    if is_shown_figures {
        draw_figures(game, host, page, power, down);
        down = down.wrapping_add(ROW_HEIGHT);
    }
    down = down.wrapping_add(ROW_HEIGHT);
    if draw_relations(game, host, page, power, down) {
        down = down.wrapping_add(ROW_HEIGHT);
    }
    if !has_declared_independence(game, power) {
        draw_loyalties(game, host, page, power, down);
    }
}

/// The leader's name, and after it the power's name, with "Free" before it once the power
/// has declared its independence.
fn draw_power_heading(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    page: &Page,
    power: i16,
    down: i16,
) {
    let mut line = [0; LINE_BYTES];
    append_text(
        &mut line,
        &leader_name(&game.nation_texts, power, ROUTINE),
        ROUTINE,
    );
    say_string(&mut line, &game.text_pool, game.misc_words[MISC_S]);
    space_string(&mut line);
    host.set_text_color(LABEL_COLOR);
    page.draw(host, &game.fonts.small, &line, (MARGIN, down), LEFT_ALIGNED);
    let leader_width = text_width(host, &game.fonts.small, &line);
    let name_across = leader_width
        .wrapping_add(MARGIN)
        .wrapping_add(GAP_AFTER_TEXT);

    let mut line = [0; LINE_BYTES];
    if has_declared_independence(game, power) {
        say_string(&mut line, &game.text_pool, game.misc_words[MISC_FREE]);
        space_string(&mut line);
    }
    say_string(&mut line, &game.text_pool, get_adjective(game, power));
    colon_string(&mut line);
    host.set_text_color(NAME_COLOR);
    page.draw(
        host,
        &game.fonts.small,
        &line,
        (name_across, down),
        LEFT_ALIGNED,
    );
}

/// The two rows of the power's figures, the first at `down`, in three columns.
fn draw_figures(game: &Game, drawing: &mut impl Drawing, page: &Page, power: i16, down: i16) {
    let standings = &game.standings;
    let index = power as usize;
    let tallies = &standings.unit_tallies[index];
    let naval_power = (i16::from(tallies[PRIVATEER]) + i16::from(tallies[FRIGATE])) << POWER_SHIFT;
    let rows = [
        [
            (MISC_COLONIES, i16::from(standings.colony_counts[index])),
            (MISC_AVERAGE_COLONY, standings.average_colony_sizes[index]),
            (MISC_POPULATION, i16::from(standings.populations[index])),
        ],
        [
            (
                MISC_MILITARY_POWER,
                (standings.military_powers[index] >> POWER_SHIFT) as i16,
            ),
            (MISC_NAVAL_POWER, naval_power),
            (
                MISC_MERCHANT_MARINE,
                i16::from(standings.cargo_capacities[index]),
            ),
        ],
    ];
    drawing.set_text_color(LABEL_COLOR);
    for (row, row_down) in rows.iter().zip([down, down.wrapping_add(ROW_HEIGHT)]) {
        for (column, &(word, figure)) in (0..).zip(row) {
            let across = if column == 0 {
                MARGIN
            } else {
                COLUMN_WIDTH.wrapping_mul(column)
            };
            draw_labelled_figure(game, drawing, page, word, figure, (across, row_down));
        }
    }
}

fn draw_labelled_figure(
    game: &Game,
    drawing: &mut impl Drawing,
    page: &Page,
    word: usize,
    figure: i16,
    place: (i16, i16),
) {
    let mut line = [0; LINE_BYTES];
    say_string(&mut line, &game.text_pool, game.misc_words[word]);
    colon_string(&mut line);
    say_number(&mut line, figure);
    page.draw(drawing, &game.fonts.heading, &line, place, LEFT_ALIGNED);
}

/// Each other power this one has met, but for the power withdrawn, with whether the two are
/// at war or at peace, along a row. Answers whether there was any.
fn draw_relations(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    page: &Page,
    power: i16,
    down: i16,
) -> bool {
    let mut across = MARGIN;
    let mut is_any_drawn = false;
    for other in 0..POWER_COUNT {
        if other == power
            || power_treaty(game, power, other) & MET_TREATY_FLAG == 0
            || game.header.mother_country() == other
        {
            continue;
        }
        is_any_drawn = true;
        let mut line = [0; LINE_BYTES];
        say_string(
            &mut line,
            &game.text_pool,
            game.nation_names[other as usize],
        );
        colon_string(&mut line);
        host.set_text_color(LABEL_COLOR);
        page.draw(
            host,
            &game.fonts.heading,
            &line,
            (across, down),
            LEFT_ALIGNED,
        );
        let standing_across = text_width(host, &game.fonts.heading, &line)
            .wrapping_add(across)
            .wrapping_add(GAP_AFTER_TEXT);

        let is_at_peace = power_treaty(game, power, other) & PEACE_TREATY_FLAG != 0;
        let (word, colour) = if is_at_peace {
            (MISC_PEACE, PEACE_COLOR)
        } else {
            (MISC_WAR, WAR_COLOR)
        };
        let mut line = [0; LINE_BYTES];
        say_string(&mut line, &game.text_pool, game.misc_words[word]);
        host.set_text_color(colour);
        page.draw(
            host,
            &game.fonts.heading,
            &line,
            (standing_across, down),
            LEFT_ALIGNED,
        );
        across = across.wrapping_add(COLUMN_WIDTH);
    }
    is_any_drawn
}

/// How many of the power's colonists are rebels, by its support for independence, and how
/// many Tories.
fn draw_loyalties(game: &Game, drawing: &mut impl Drawing, page: &Page, power: i16, down: i16) {
    let population = i16::from(game.standings.populations[power as usize]);
    let support = i16::from(nation_byte(game, power, SUPPORT_OFFSET));
    let rebels = support.wrapping_mul(population) / PERCENT;
    let tories = population.wrapping_sub(rebels);
    drawing.set_text_color(LABEL_COLOR);
    draw_labelled_figure(game, drawing, page, MISC_REBELS, rebels, (MARGIN, down));
    draw_labelled_figure(
        game,
        drawing,
        page,
        MISC_TORIES,
        tories,
        (COLUMN_WIDTH, down),
    );
}

fn has_declared_independence(game: &Game, power: i16) -> bool {
    nation_byte(game, power, nation::FLAGS_OFFSET) & INDEPENDENCE_DECLARED_FLAG != 0
}

fn nation_byte(game: &Game, power: i16, offset: usize) -> u8 {
    table_byte(
        &game.nations,
        field_position::<Nation>(power, offset),
        ROUTINE,
    )
}

fn power_treaty(game: &Game, power: i16, other: i16) -> i16 {
    get_treaty(&game.nations, &game.tribes, power, other)
}

fn text_width(system: &mut impl WindowSystem, font: &Font, line: &Line) -> i16 {
    msget_text_length_1058_be29(system, font, terminated_text(line, 0, ROUTINE))
}

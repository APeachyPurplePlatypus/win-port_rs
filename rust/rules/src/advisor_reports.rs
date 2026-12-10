//! The reports of the advisers that the report window shows for a European power.

use crate::current::set_europe;
use crate::drawing::Port;
use crate::drawn_icons::draw_icon_row;
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::icon_row::IconRowPlace;
use crate::nation::{Nation, CROSSES_NEEDED_OFFSET, CROSSES_OFFSET};
use crate::record::{field_position, table_i16};
use crate::screen_area::rect_width_1058_bd2d;
use crate::text::strings;
use crate::window_object::ChildWindow;

const MISC_RELIGIOUS_ADVISOR_REPORT: usize = 30;

const TITLE_COLOR: u8 = 10;
const TITLE_ACROSS: i16 = 320;
const TITLE_DOWN: i16 = 15;
const TITLE_CENTRED: i16 = 16;
const CROSS_PICTURE: i16 = 0x39;
const CROSSES_ACROSS: i16 = 20;
const CROSSES_DOWN: i16 = 50;
const CROSSES_RIGHT_MARGIN: i16 = 10;
const CROSSES_ROW_STYLE: i16 = 1;
const CHEAT_COUNT_COLOR: u8 = 15;
const CHEAT_COUNT_ALIGNMENT: i16 = 5;

/// The original's `ReportWin_ReportsReligious`: makes the power current and shows its
/// religious adviser's report: a row of crosses as long as the power needs for its next
/// immigrant, with those it has made marked out, and, while the cheat menu is shown, the
/// two counts in figures.
pub fn report_win_reports_religious(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    frame: &ChildWindow,
    nation: i16,
) {
    const ROUTINE: &str = "ReportWin_ReportsReligious";

    set_europe(game, nation);
    host.set_text_color(TITLE_COLOR);
    host.draw_text(
        port,
        &game.fonts.report,
        strings(
            &game.text_pool,
            game.misc_words[MISC_RELIGIOUS_ADVISOR_REPORT],
        ),
        frame.rect.left.wrapping_add(TITLE_ACROSS),
        frame.rect.top.wrapping_add(TITLE_DOWN),
        TITLE_CENTRED,
    );

    let crosses = current_nation_i16(game, CROSSES_OFFSET, ROUTINE);
    let crosses_needed = current_nation_i16(game, CROSSES_NEEDED_OFFSET, ROUTINE);
    let across = frame.rect.left.wrapping_add(CROSSES_ACROSS);
    let down = frame.rect.top.wrapping_add(CROSSES_DOWN);
    let span = rect_width_1058_bd2d(&frame.rect)
        .wrapping_sub(CROSSES_ACROSS)
        .wrapping_sub(CROSSES_RIGHT_MARGIN);
    let place = IconRowPlace {
        span,
        wider_span: 0,
        style: CROSSES_ROW_STYLE,
    };
    game.draw_labels = 1;
    draw_icon_row(
        game,
        host,
        port,
        CROSS_PICTURE,
        crosses_needed,
        crosses,
        (across, down),
        place,
        0,
    );

    if game.header.is_cheat_menu_shown() {
        let counts = format!("({crosses} of {crosses_needed})");
        host.set_text_color(CHEAT_COUNT_COLOR);
        host.draw_text(
            port,
            &game.fonts.report_small,
            counts.as_bytes(),
            across,
            down,
            CHEAT_COUNT_ALIGNMENT,
        );
    }
}

fn current_nation_i16(game: &Game, offset: usize, routine: &str) -> i16 {
    let position = field_position::<Nation>(game.current.nation, offset);
    table_i16(&game.nations, position, routine)
}

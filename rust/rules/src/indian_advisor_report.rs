//! The Indian adviser's report: what a European power knows of each native tribe.

use crate::advisor_reports::draw_adviser_title;
use crate::current::{set_tribe, set_village};
use crate::data_words::SettlementLevel;
use crate::diplomacy::get_treaty;
use crate::drawing::Port;
use crate::drawn_icons::icon;
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::nation_words::get_name;
use crate::record::{field_position, table_i16};
use crate::text::{colon_string, say_number, say_string, space_string, terminated_text};
use crate::tribe::{piss_factor, pissed, TRIBE_COUNT};
use crate::unit::UnitKind;
use crate::window_object::ChildWindow;
use crate::window_system::msget_text_length_1058_be29;

const ROUTINE: &str = "ReportWin_ReportsIndian";

const MISC_MISSION: usize = 27;
const MISC_MISSIONS: usize = 28;
const MISC_INDIAN_ADVISOR_REPORT: usize = 29;
const MISC_HORSE_HERDS: usize = 45;
const MISC_EXTINCT: usize = 130;
const GOODS_MUSKETS: usize = 15;

const MET_TREATY_FLAG: i16 = 0x20;
const MISSION_NATION_MASK: i8 = 0x0f;
const MUSKETS_PER_ARMED_MAN: i16 = 50;

const ICON_MOOD: i16 = 114;
const DESTROYED_MOOD: i16 = 3;

const LINE_BYTES: usize = 0x50;
const BLOCK_ACROSS: i16 = 10;
const FIRST_BLOCK_DOWN: i16 = 0x2d;
const BLOCK_HEIGHT: i16 = 0x28;
const NAME_INDENT: i16 = 0x28;
const NAME_DOWN: i16 = 6;
const NAME_ALIGNMENT: i16 = 0x15;
const LEVEL_RIGHT_EDGE: i16 = 0x276;
const COUNTS_INDENT: i16 = 0x3c;
const COUNTS_DOWN: i16 = 0x14;
const COUNT_COLUMN_WIDTH: i16 = 0x70;
const COUNT_ALIGNMENT: i16 = 5;

const LEVEL_NAME_OFFSET: usize = 0;
const LEVEL_SETTLEMENT_OFFSET: usize = 2;
const LEVEL_SETTLEMENTS_OFFSET: usize = 4;

/// The original's `ReportWin_ReportsIndian`: shows the Indian adviser's report to a European
/// power: for each tribe it has met or that has been wiped out, a block with the tribe's
/// mood towards it, its name, and, for a tribe still alive, its level, its settlements and
/// the power's missions among them, its muskets and its horse herds. The last settlement
/// counted, and its tribe, become current.
pub fn report_win_reports_indian(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    frame: &ChildWindow,
    nation: i16,
) {
    draw_adviser_title(game, host, port, frame, MISC_INDIAN_ADVISOR_REPORT);
    let mut block_down = FIRST_BLOCK_DOWN;
    for tribe in 0..TRIBE_COUNT as i16 {
        set_tribe(game, tribe);
        let tribe_nation = game.current.tribe_nation;
        let is_met =
            get_treaty(&game.nations, &game.tribes, nation, tribe_nation) & MET_TREATY_FLAG != 0;
        if !is_met && !current_tribe_is_destroyed(game) {
            continue;
        }
        let block = TribeBlock {
            nation,
            tribe,
            corner: (BLOCK_ACROSS, block_down),
        };
        draw_tribe_block(game, host, port, frame, &block);
        block_down = block_down.wrapping_add(BLOCK_HEIGHT);
    }
}

/// Where one tribe's block is drawn, and for which power.
struct TribeBlock {
    nation: i16,
    tribe: i16,
    corner: (i16, i16),
}

fn current_tribe_is_destroyed(game: &Game) -> bool {
    game.tribes[game.current.tribe_record].is_destroyed()
}

fn draw_tribe_block(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    frame: &ChildWindow,
    block: &TribeBlock,
) {
    let (block_across, block_down) = block.corner;
    let is_destroyed = current_tribe_is_destroyed(game);
    let mood = piss_factor(pissed(&game.tribes, block.tribe, block.nation));
    let mood = if is_destroyed { DESTROYED_MOOD } else { mood };
    let face = icon(game, ICON_MOOD.wrapping_add(mood), ROUTINE);
    host.draw_sprite(
        face,
        port,
        frame.rect.left.wrapping_add(block_across),
        frame.rect.top.wrapping_add(block_down),
    );

    let name_down = block_down.wrapping_add(NAME_DOWN);
    let colour = game.data_tables.tribe_colours[game.current.tribe_record];
    let mut line = [0u8; LINE_BYTES];
    say_string(
        &mut line,
        &game.text_pool,
        get_name(game, game.current.tribe_nation),
    );
    colon_string(&mut line);
    if is_destroyed {
        say_string(&mut line, &game.text_pool, game.misc_words[MISC_EXTINCT]);
    }
    let name_across = block_across.wrapping_add(NAME_INDENT);
    draw_name_text(
        game,
        host,
        port,
        frame,
        &line,
        colour,
        (name_across, name_down),
    );
    // The original asks how wide the name is, for a place to the right of it that nothing
    // is drawn at.
    let _unused_name_width =
        msget_text_length_1058_be29(host, &game.fonts.small, terminated_text(&line, 0, ROUTINE));
    if is_destroyed {
        return;
    }

    let level = level_word(game, LEVEL_NAME_OFFSET);
    let mut line = [0u8; LINE_BYTES];
    say_string(&mut line, &game.text_pool, level);
    let level_width =
        msget_text_length_1058_be29(host, &game.fonts.small, terminated_text(&line, 0, ROUTINE));
    let level_across = LEVEL_RIGHT_EDGE.wrapping_sub(level_width);
    draw_name_text(
        game,
        host,
        port,
        frame,
        &line,
        colour,
        (level_across, name_down),
    );

    let counts = count_tribe_holdings(game, block.nation);
    let counts_down = name_down.wrapping_add(COUNTS_DOWN);
    let mut across = block_across.wrapping_add(COUNTS_INDENT);
    let settlement_word = if counts.settlements == 1 {
        level_word(game, LEVEL_SETTLEMENT_OFFSET)
    } else {
        level_word(game, LEVEL_SETTLEMENTS_OFFSET)
    };
    let mission_word = if counts.missions == 1 {
        game.misc_words[MISC_MISSION]
    } else {
        game.misc_words[MISC_MISSIONS]
    };
    let horse_herds = i16::from(game.tribes[game.current.tribe_record].horse_herds());
    let columns = [
        (counts.settlements, settlement_word, true),
        (counts.missions, mission_word, counts.missions != 0),
        (
            counts.muskets,
            game.goods_name_words[GOODS_MUSKETS],
            counts.muskets != 0,
        ),
        (
            horse_herds,
            game.misc_words[MISC_HORSE_HERDS],
            horse_herds != 0,
        ),
    ];
    for (count, word, is_shown) in columns {
        if is_shown {
            draw_count(game, host, port, frame, count, word, (across, counts_down));
        }
        across = across.wrapping_add(COUNT_COLUMN_WIDTH);
    }
}

/// A word of the current tribe's level: its name, or the word for one or more of its
/// settlements.
fn level_word(game: &Game, offset: usize) -> i16 {
    let level = game.tribes[game.current.tribe_record].level();
    let position = field_position::<SettlementLevel>(i16::from(level), offset);
    table_i16(&game.data_tables.settlement_levels, position, ROUTINE)
}

fn draw_name_text(
    game: &Game,
    drawing: &mut impl Drawing,
    port: &Port,
    frame: &ChildWindow,
    line: &[u8],
    colour: u8,
    (across, down): (i16, i16),
) {
    drawing.set_text_color(colour);
    drawing.draw_text(
        port,
        &game.fonts.small,
        terminated_text(line, 0, ROUTINE),
        frame.rect.left.wrapping_add(across),
        frame.rect.top.wrapping_add(down),
        NAME_ALIGNMENT,
    );
}

fn draw_count(
    game: &Game,
    drawing: &mut impl Drawing,
    port: &Port,
    frame: &ChildWindow,
    count: i16,
    word: i16,
    (across, down): (i16, i16),
) {
    let mut line = [0u8; LINE_BYTES];
    say_number(&mut line, count);
    space_string(&mut line);
    say_string(&mut line, &game.text_pool, word);
    drawing.set_text_color(game.draw_color);
    drawing.draw_text(
        port,
        &game.fonts.report_small,
        terminated_text(&line, 0, ROUTINE),
        frame.rect.left.wrapping_add(across),
        frame.rect.top.wrapping_add(down),
        COUNT_ALIGNMENT,
    );
}

/// What the current tribe holds that the report counts.
struct TribeHoldings {
    settlements: i16,
    /// How many of its settlements hold the power's missionary.
    missions: i16,
    /// Its own muskets and one for each of its armed men on the map, each as fifty.
    muskets: i16,
}

/// Counts the current tribe's settlements, making each current in turn, and its muskets.
fn count_tribe_holdings(game: &mut Game, nation: i16) -> TribeHoldings {
    let tribe_nation = game.current.tribe_nation as u8;
    let mut settlements: i16 = 0;
    let mut missions: i16 = 0;
    for settlement in 0..game.header.settlement_count() {
        if settlement_owner(game, settlement) != tribe_nation {
            continue;
        }
        set_village(game, settlement);
        settlements = settlements.wrapping_add(1);
        let mission = game.settlements[game.current.settlement_record].mission();
        if i16::from(mission & MISSION_NATION_MASK) == i16::from(nation as i8) {
            missions = missions.wrapping_add(1);
        }
    }
    let mut armed_men = i16::from(game.tribes[game.current.tribe_record].muskets());
    for unit in 0..game.header.unit_count() {
        if is_armed_man_of(game, unit, tribe_nation) {
            armed_men = armed_men.wrapping_add(1);
        }
    }
    TribeHoldings {
        settlements,
        missions,
        muskets: armed_men.wrapping_mul(MUSKETS_PER_ARMED_MAN),
    }
}

fn settlement_owner(game: &Game, settlement: i16) -> u8 {
    game.settlements
        .get(settlement as usize)
        .unwrap_or_else(|| {
            panic!(
                "{ROUTINE} would read settlement {settlement}, past the {} the table holds",
                game.settlements.len()
            )
        })
        .owner()
}

fn is_armed_man_of(game: &Game, unit: i16, tribe_nation: u8) -> bool {
    let record = game.units.records.get(unit as usize).unwrap_or_else(|| {
        panic!(
            "{ROUTINE} would read unit {unit}, past the {} the table holds",
            game.units.records.len()
        )
    });
    let kind = record.kind();
    record.owner_nation() == tribe_nation
        && (kind == UnitKind::ARMED_BRAVES || kind == UnitKind::MOUNTED_WARRIORS)
}

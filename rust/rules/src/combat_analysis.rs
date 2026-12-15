//! The analysis of a battle: a window that lists, side by side, the attacker's and the
//! defender's strength and every bonus and penalty the battle noted for each.

use crate::bordered_window::popup_box_draw;
use crate::building::{self, Building};
use crate::colonist::job_name;
use crate::colony_facts::{best_building, colony_rebel, get_colony_defense, has_building};
use crate::colony_icon::fort_draw;
use crate::combat_strength::{
    ARTILLERY_AGAINST_RAID_FLAG, ARTILLERY_IN_THE_OPEN_FLAG, ATTACKING_SIDE, ATTACKS_FLAG,
    BOMBARDS_FLAG, CARRIES_CARGO_FLAG, DEFENDING_SIDE, DRAKE_FLAG, EXHAUSTED_FLAG,
    MUSKETS_TAKEN_UP_FLAG, REBEL_UNREST_FLAG, SPANISH_CONQUEST_FLAG, SPECIALIST_FLAG, TIRED_FLAG,
    TORY_UNREST_FLAG, VETERAN_FLAG,
};
use crate::control_chain::Controls;
use crate::current::{set_colony, set_village};
use crate::drawing::Port;
use crate::drawn_icons::icon;
use crate::game::Game;
use crate::ground_defence::{
    ADVANCED_TRIBE_FLAG, CAPITAL_FLAG, FORTIFIED_FLAG, IN_COLONY_FLAG, ON_SETTLEMENT_FLAG,
    TERRAIN_FLAG,
};
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::map_planes::terrain_at;
use crate::map_searches::find_colony;
use crate::modal_loop::event_win_modal;
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_byte, table_i16};
use crate::terrain::{TerrainFacts, DEFENCE_OFFSET};
use crate::text::{
    colon_string, minus_string, percent_string, plus_string, say_number, say_string, space_string,
    strings, terminated_text,
};
use crate::unit::{Specialty, Unit, UnitKind};
use crate::unit_piece::piece_draw;
use crate::unit_type::{kind_name, unit_type_byte, ICON_OFFSET};
use crate::village_chief::{settlement_word, settlement_word_of_level};
use crate::village_icon::teepee_draw;
use crate::window_classes::ReportWindowParts;
use crate::window_making::{dialog_part_of, GameWindowParts};
use crate::window_ref::WindowRef;
use crate::window_release::win_release_1020_ac61;
use crate::window_system::{
    copy_all_to_screen_1020_abf0, msdo_all_tasks_1020_ac2d, mshide_window_of_1020_ac40,
    show_window_1020_ac0e,
};

const ROUTINE: &str = "combat_analysis";

/// The window's place in the main window and its size.
const WINDOW_X: i16 = 0x140;
const WINDOW_Y: i16 = 0x140;
const WINDOW_WIDTH: i16 = 0x190;
const WINDOW_HEIGHT: i16 = 0xf0;

const LEFT_MARGIN: i16 = 0xa;
const TOP_MARGIN: i16 = 0x1e;
const TITLE_X: i16 = 0xc8;
const TITLE_Y: i16 = 0x14;
const TITLE_ALIGNMENT: i16 = 0;
/// How far below the top margin the first entry of each side is.
const FIRST_ENTRY_DOWN: i16 = 0x14;
/// Where each side's column starts, across from the left margin.
const COLUMN_ACROSS: [i16; 2] = [4, 0xc8];
const ENTRY_HEIGHT: i16 = 0x24;
const TEXT_DOWN: i16 = 6;
const VALUE_ACROSS: i16 = 0xa0;
const LABEL_ALIGNMENT: i16 = 5;
const VALUE_ALIGNMENT: i16 = 6;
const LABEL_COLOR: u8 = 0xfa;
const VALUE_COLOR: u8 = 0xc;

/// How far a picture of each kind moves the label to its right.
const UNIT_PICTURE_ROOM: i16 = 0x21;
const PICTURE_ROOM: i16 = 0x24;
/// How far right of its entry's start a unit or a small picture is drawn.
const PICTURE_ACROSS: i16 = 0x10;
const MUSKETS_PICTURE: i16 = 0x26;
const MUSKETS_PICTURE_DOWN: i16 = 2;
const PIECE_FLAGS: i16 = 0;
const PIECE_MODE: i16 = 0x64;
const SITE_PICTURE_EIGHTHS: i16 = 8;

const MISC_CARGO: usize = 62;
const MISC_VETERAN: usize = 65;
const MISC_COMBAT_ANALYSIS: usize = 75;
const MISC_FATIGUE: usize = 76;
const MISC_ATTACK_BONUS: usize = 77;
const MISC_AMBUSH: usize = 78;
const MISC_TERRAIN: usize = 79;
const MISC_COLONY: usize = 80;
const MISC_FORTIFIED: usize = 81;
const MISC_SPAIN_BONUS: usize = 82;
const MISC_ARTILLERY_IN_OPEN: usize = 84;
const MISC_DRAKE: usize = 90;
const MISC_BOMBARD: usize = 104;
const MISC_ARTILLERY_VS_RAID: usize = 129;
const MISC_TORY_UNREST: usize = 132;
const MISC_REBEL_UNREST: usize = 133;
const MUSKETS: usize = 15;
const STOCKADE: i16 = 0;
const CAPITAL_LEVEL_WORDS: i16 = 4;

const MUSKETS_ADDED: i16 = 1;
const SPECIALIST_STRENGTH: i16 = 1;
const HALF_AGAIN_PERCENT: i16 = 50;
const TIRED_PERCENT: i16 = 33;
const EXHAUSTED_PERCENT: i16 = 66;
const WHOLE_PERCENT: i16 = 100;
const ARTILLERY_IN_THE_OPEN_PERCENT: i16 = 75;
const PERCENT_PER_TERRAIN_DEFENCE: i16 = 25;
const PERCENT_PER_COLONY_DEFENCE: i16 = 50;
const PERCENT_PER_SETTLEMENT_BONUS: i16 = 50;
/// Cargo costs its count in eighths of the side's strength.
const CARGO_EIGHTHS_SHIFT: u32 = 3;
/// A colony that ships cannot reach is bombarded by artillery, not by a warship.
const PORT_STATUS_FLAG: u8 = 0x40;

const LINE_BYTES: usize = 0x50;
type Line = [u8; LINE_BYTES];

/// What a battle gives its analysis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Battle {
    pub attacker: i16,
    pub defender: i16,
    /// The square fought over.
    pub x: i16,
    pub y: i16,
    /// The colony and the native settlement defended, negative for none.
    pub colony: i16,
    pub settlement: i16,
    /// The strengths and the roll the battle was decided by, shown with the cheat menu.
    pub attack: i16,
    pub defence: i16,
    pub roll: i16,
}

/// What the analysis draws with and through.
pub struct AnalysisWindows<'parts> {
    pub controls: &'parts mut Controls,
    pub report: &'parts mut ReportWindowParts,
    pub fonts: PopupFonts,
    /// The bordered window the analysis is shown in, and where the original keeps it.
    pub window: &'parts mut GameWindowParts,
    pub object: WindowRef,
}

/// The original's `combat_analysis`: shows the analysis of a battle in the bordered window
/// and waits until it is sent away.
///
/// The original works out every entry twice, the first time only counting them, and what
/// working them out changes (the current colony, the defender's terrain flag) changes on
/// both passes. It also takes the attacker's square and both nations, and reads none of
/// them.
pub fn combat_analysis(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    windows: &mut AnalysisWindows,
    battle: &Battle,
) {
    if battle.colony >= 0 {
        set_colony(game, battle.colony);
    }
    if battle.settlement >= 0 {
        set_village(game, battle.settlement);
    }
    let mut analysis = Analysis {
        battle: *battle,
        colony: battle.colony,
        is_drawing: false,
    };
    write_every_entry(game, host, windows, &mut analysis);

    analysis.is_drawing = true;
    popup_box_draw(
        game,
        host,
        windows.window,
        windows.object,
        WINDOW_X,
        WINDOW_Y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    );
    host.set_text_color(LABEL_COLOR);
    let title = strings(&game.text_pool, game.misc_words[MISC_COMBAT_ANALYSIS]);
    host.draw_text(
        &windows.window.port,
        &game.fonts.report_small,
        title,
        TITLE_X,
        TITLE_Y,
        TITLE_ALIGNMENT,
    );
    write_every_entry(game, host, windows, &mut analysis);

    wait_until_sent_away(game, host, windows);
}

/// What stays the same from entry to entry, and the colony the analysis has come to.
struct Analysis {
    battle: Battle,
    colony: i16,
    is_drawing: bool,
}

/// The picture at the start of an entry.
enum Picture {
    None,
    Unit(i16),
    Icon {
        picture: i16,
        down: i16,
    },
    Colony,
    Settlement,
    /// Room for a picture that is not drawn.
    Room,
}

impl Picture {
    fn room(&self) -> i16 {
        match self {
            Picture::None => 0,
            Picture::Unit(_) | Picture::Room => UNIT_PICTURE_ROOM,
            Picture::Icon { .. } | Picture::Colony | Picture::Settlement => PICTURE_ROOM,
        }
    }
}

/// One line of a side's column: its picture, what it is and what it is worth.
struct Entry {
    picture: Picture,
    label: Line,
    value: Line,
}

/// Where the next entry of a side's column goes.
struct Column {
    left: i16,
    row: i16,
}

/// Works out each side's entries in turn, drawing them where the analysis is being drawn.
fn write_every_entry(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    windows: &mut AnalysisWindows,
    analysis: &mut Analysis,
) {
    for side in [ATTACKING_SIDE, DEFENDING_SIDE] {
        let mut column = Column {
            left: COLUMN_ACROSS[side] + LEFT_MARGIN,
            row: TOP_MARGIN + FIRST_ENTRY_DOWN,
        };
        let flags = game.combat.flags[side];
        let second_flags = game.combat.second_flags[side];
        let unit = [analysis.battle.attacker, analysis.battle.defender][side];
        for modifier in MODIFIERS {
            let Some(entry) = modifier_entry(
                game,
                host,
                windows,
                analysis,
                side,
                unit,
                flags,
                second_flags,
                modifier,
            ) else {
                continue;
            };
            if analysis.is_drawing {
                draw_entry(game, host, windows, analysis, &mut column, &entry);
            }
        }
    }
}

/// Every bonus and penalty the analysis may list, in the order it lists them.
#[derive(Clone, Copy)]
enum Modifier {
    Strength,
    Muskets,
    Veteran,
    Cargo,
    Tired,
    Exhausted,
    Attacking,
    Bombarding,
    ToryUnrest,
    RebelUnrest,
    Terrain,
    Colony,
    Settlement,
    ArtilleryInTheOpen,
    ArtilleryAgainstRaid,
    Fortified,
    SpanishConquest,
    Drake,
    CheatStrength,
    CheatTotal,
}

const MODIFIERS: [Modifier; 20] = [
    Modifier::Strength,
    Modifier::Muskets,
    Modifier::Veteran,
    Modifier::Cargo,
    Modifier::Tired,
    Modifier::Exhausted,
    Modifier::Attacking,
    Modifier::Bombarding,
    Modifier::ToryUnrest,
    Modifier::RebelUnrest,
    Modifier::Terrain,
    Modifier::Colony,
    Modifier::Settlement,
    Modifier::ArtilleryInTheOpen,
    Modifier::ArtilleryAgainstRaid,
    Modifier::Fortified,
    Modifier::SpanishConquest,
    Modifier::Drake,
    Modifier::CheatStrength,
    Modifier::CheatTotal,
];

/// The entry a modifier gives a side, or none where it did not apply.
#[allow(clippy::too_many_arguments)]
fn modifier_entry(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    windows: &mut AnalysisWindows,
    analysis: &mut Analysis,
    side: usize,
    unit: i16,
    flags: i16,
    second_flags: i16,
    modifier: Modifier,
) -> Option<Entry> {
    let has = |flag: i16| flags & flag != 0;
    let has_second = |flag: i16| second_flags & flag != 0;
    let battle = analysis.battle;
    match modifier {
        Modifier::Strength => {
            let strength = if has(SPECIALIST_FLAG) {
                SPECIALIST_STRENGTH
            } else {
                game.combat.base_strengths[side]
            };
            let mut value = [0; LINE_BYTES];
            say_number(&mut value, strength);
            Some(Entry {
                picture: Picture::Unit(unit),
                label: unit_name(game, unit, flags),
                value,
            })
        }
        Modifier::Muskets if has(MUSKETS_TAKEN_UP_FLAG) => Some(Entry {
            picture: Picture::Icon {
                picture: MUSKETS_PICTURE,
                down: MUSKETS_PICTURE_DOWN,
            },
            label: word_line(game, game.goods_name_words[MUSKETS]),
            value: signed_line(MUSKETS_ADDED, Sign::Plus, Percent::Without),
        }),
        Modifier::Veteran if has(VETERAN_FLAG) && is_veteran_soldier(&unit_record(game, unit)) => {
            Some(percent_entry(
                game,
                MISC_VETERAN,
                Sign::Plus,
                HALF_AGAIN_PERCENT,
            ))
        }
        Modifier::Cargo if has(CARRIES_CARGO_FLAG) => {
            let cargo = i16::from(unit_record(game, unit).cargo_count());
            let mut label = misc_line(game, MISC_CARGO);
            colon_string(&mut label);
            space_string(&mut label);
            say_number(&mut label, cargo);
            let cost = cargo.wrapping_mul(WHOLE_PERCENT) >> CARGO_EIGHTHS_SHIFT;
            Some(Entry {
                picture: Picture::None,
                label,
                value: signed_line(cost, Sign::Minus, Percent::With),
            })
        }
        Modifier::Tired if has(TIRED_FLAG) => Some(percent_entry(
            game,
            MISC_FATIGUE,
            Sign::Minus,
            TIRED_PERCENT,
        )),
        Modifier::Exhausted if has_second(EXHAUSTED_FLAG) => Some(percent_entry(
            game,
            MISC_FATIGUE,
            Sign::Minus,
            EXHAUSTED_PERCENT,
        )),
        Modifier::Attacking if has(ATTACKS_FLAG) => Some(percent_entry(
            game,
            MISC_ATTACK_BONUS,
            Sign::Plus,
            HALF_AGAIN_PERCENT,
        )),
        Modifier::Bombarding if has(BOMBARDS_FLAG) => {
            analysis.colony = colony_on_the_square(game, host, windows, &battle);
            let bombarding_kind = if is_reached_by_ships(game, analysis.colony) {
                UnitKind::MAN_O_WAR
            } else {
                UnitKind::ARTILLERY
            };
            let picture = i16::from(unit_type_byte(
                &game.unit_types,
                bombarding_kind,
                ICON_OFFSET,
                ROUTINE,
            ));
            let mut entry = percent_entry(game, MISC_BOMBARD, Sign::Plus, HALF_AGAIN_PERCENT);
            entry.picture = Picture::Icon { picture, down: 0 };
            Some(entry)
        }
        Modifier::ToryUnrest if has_second(TORY_UNREST_FLAG) => {
            analysis.colony = colony_on_the_square(game, host, windows, &battle);
            set_colony(game, analysis.colony);
            let tory_percent = WHOLE_PERCENT.wrapping_sub(colony_rebel(game));
            Some(percent_entry(
                game,
                MISC_TORY_UNREST,
                Sign::Plus,
                tory_percent,
            ))
        }
        Modifier::RebelUnrest if has_second(REBEL_UNREST_FLAG) => {
            let rebel_percent = colony_rebel(game);
            Some(percent_entry(
                game,
                MISC_REBEL_UNREST,
                Sign::Plus,
                rebel_percent,
            ))
        }
        Modifier::Terrain if has(TERRAIN_FLAG) => terrain_entry(game, side, &battle),
        Modifier::Colony if has(IN_COLONY_FLAG) => {
            let name = if has_building(game, STOCKADE) != 0 {
                building_name(game, best_building(game, STOCKADE))
            } else {
                game.misc_words[MISC_COLONY]
            };
            let percent = get_colony_defense(game)
                .wrapping_mul(PERCENT_PER_COLONY_DEFENCE)
                .wrapping_add(PERCENT_PER_COLONY_DEFENCE);
            Some(Entry {
                picture: Picture::Colony,
                label: word_line(game, name),
                value: signed_line(percent, Sign::Plus, Percent::With),
            })
        }
        Modifier::Settlement if has(ON_SETTLEMENT_FLAG) => {
            let mut bonus = 1;
            if has(ADVANCED_TRIBE_FLAG) {
                bonus += 1;
            }
            let name = if has(CAPITAL_FLAG) {
                bonus *= 2;
                settlement_word_of_level(game, CAPITAL_LEVEL_WORDS, ROUTINE)
            } else {
                settlement_word(game, ROUTINE)
            };
            Some(Entry {
                picture: Picture::Settlement,
                label: word_line(game, name),
                value: signed_line(
                    bonus * PERCENT_PER_SETTLEMENT_BONUS,
                    Sign::Plus,
                    Percent::With,
                ),
            })
        }
        Modifier::ArtilleryInTheOpen if has(ARTILLERY_IN_THE_OPEN_FLAG) => Some(percent_entry(
            game,
            MISC_ARTILLERY_IN_OPEN,
            Sign::Minus,
            ARTILLERY_IN_THE_OPEN_PERCENT,
        )),
        Modifier::ArtilleryAgainstRaid if has_second(ARTILLERY_AGAINST_RAID_FLAG) => Some(
            percent_entry(game, MISC_ARTILLERY_VS_RAID, Sign::Plus, WHOLE_PERCENT),
        ),
        Modifier::Fortified if has(FORTIFIED_FLAG) => Some(percent_entry(
            game,
            MISC_FORTIFIED,
            Sign::Plus,
            HALF_AGAIN_PERCENT,
        )),
        Modifier::SpanishConquest if has(SPANISH_CONQUEST_FLAG) => Some(percent_entry(
            game,
            MISC_SPAIN_BONUS,
            Sign::Plus,
            HALF_AGAIN_PERCENT,
        )),
        Modifier::Drake if has(DRAKE_FLAG) => Some(percent_entry(
            game,
            MISC_DRAKE,
            Sign::Plus,
            HALF_AGAIN_PERCENT,
        )),
        Modifier::CheatStrength if game.header.is_cheat_menu_shown() => {
            let strength = [battle.attack, battle.defence][side];
            Some(Entry {
                picture: Picture::None,
                label: unit_name(game, unit, flags),
                value: signed_line(strength, Sign::Plus, Percent::Without),
            })
        }
        Modifier::CheatTotal if game.header.is_cheat_menu_shown() => {
            let total = [battle.roll, battle.attack.wrapping_add(battle.defence)][side];
            Some(Entry {
                picture: Picture::None,
                label: [0; LINE_BYTES],
                value: signed_line(total, Sign::Plus, Percent::Without),
            })
        }
        _ => None,
    }
}

/// The terrain's bonus, as an ambush for the attacker and as cover for the defender. Where
/// the attacker has it the defender is not given it as well.
fn terrain_entry(game: &mut Game, side: usize, battle: &Battle) -> Option<Entry> {
    if side == ATTACKING_SIDE {
        game.combat.flags[DEFENDING_SIDE] &= !TERRAIN_FLAG;
    }
    let terrain = terrain_at(game, battle.x, battle.y);
    let position = field_position::<TerrainFacts>(terrain, DEFENCE_OFFSET);
    let defence = i16::from(table_byte(&game.terrain_facts, position, ROUTINE));
    if defence == 0 {
        return None;
    }
    let word = if side == ATTACKING_SIDE {
        MISC_AMBUSH
    } else {
        MISC_TERRAIN
    };
    let mut entry = percent_entry(
        game,
        word,
        Sign::Plus,
        defence.wrapping_mul(PERCENT_PER_TERRAIN_DEFENCE),
    );
    entry.picture = Picture::Room;
    Some(entry)
}

fn draw_entry(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    windows: &mut AnalysisWindows,
    analysis: &Analysis,
    column: &mut Column,
    entry: &Entry,
) {
    let port = windows.window.port;
    let (left, row) = (column.left, column.row);
    draw_picture(
        game,
        host,
        windows,
        analysis,
        &port,
        &entry.picture,
        left,
        row,
    );
    let font = game.fonts.report_small;
    let text_row = row.wrapping_add(TEXT_DOWN);
    host.set_text_color(LABEL_COLOR);
    host.draw_text(
        &port,
        &font,
        terminated_text(&entry.label, 0, ROUTINE),
        left.wrapping_add(entry.picture.room()),
        text_row,
        LABEL_ALIGNMENT,
    );
    host.set_text_color(VALUE_COLOR);
    host.draw_text(
        &port,
        &font,
        terminated_text(&entry.value, 0, ROUTINE),
        left.wrapping_add(VALUE_ACROSS),
        text_row,
        VALUE_ALIGNMENT,
    );
    column.row = row.wrapping_add(ENTRY_HEIGHT);
}

#[allow(clippy::too_many_arguments)]
fn draw_picture(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    windows: &mut AnalysisWindows,
    analysis: &Analysis,
    port: &Port,
    picture: &Picture,
    left: i16,
    row: i16,
) {
    let picture_left = left.wrapping_add(PICTURE_ACROSS);
    match *picture {
        Picture::None | Picture::Room => {}
        Picture::Unit(unit) => piece_draw(
            game,
            host,
            port,
            unit,
            PIECE_FLAGS,
            picture_left,
            row,
            PIECE_MODE,
        ),
        Picture::Icon { picture, down } => {
            host.draw_sprite(
                icon(game, picture, ROUTINE),
                port,
                picture_left,
                row.wrapping_add(down),
            );
        }
        Picture::Colony => fort_draw(
            game,
            host,
            port,
            analysis.colony,
            left,
            row,
            SITE_PICTURE_EIGHTHS,
            false,
            false,
        ),
        Picture::Settlement => teepee_draw(
            game,
            host,
            windows.controls,
            windows.report,
            port,
            analysis.battle.settlement,
            left,
            row,
            SITE_PICTURE_EIGHTHS,
            windows.fonts,
        ),
    }
}

fn wait_until_sent_away(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    windows: &mut AnalysisWindows,
) {
    let window = &mut *windows.window;
    copy_all_to_screen_1020_abf0(host, &window.port, &window.screen);
    show_window_1020_ac0e(host, windows.controls, &window.screen, &window.dialog);
    msdo_all_tasks_1020_ac2d(host);
    event_win_modal(game, host, window, dialog_part_of(windows.object));
    mshide_window_of_1020_ac40(host, &window.screen);
    win_release_1020_ac61(host, &mut window.port, &mut window.screen);
    msdo_all_tasks_1020_ac2d(host);
}

fn colony_on_the_square(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    windows: &mut AnalysisWindows,
    battle: &Battle,
) -> i16 {
    find_colony(
        game,
        host,
        windows.controls,
        windows.report,
        battle.x,
        battle.y,
        windows.fonts,
    )
}

fn is_reached_by_ships(game: &Game, colony: i16) -> bool {
    if colony < 0 {
        return true;
    }
    let colony_record = game
        .colonies
        .get(colony as usize)
        .unwrap_or_else(|| panic!("{ROUTINE} reads colony {colony}, outside the table"));
    colony_record.0[crate::colony::STATUS_OFFSET] & PORT_STATUS_FLAG != 0
}

fn unit_record(game: &Game, unit: i16) -> Unit {
    usize::try_from(unit)
        .ok()
        .and_then(|unit| game.units.records.get(unit))
        .copied()
        .unwrap_or_else(|| panic!("{ROUTINE} reads unit {unit}, outside the table"))
}

fn is_veteran_soldier(unit: &Unit) -> bool {
    let kind = unit.kind();
    (kind == UnitKind::SOLDIERS || kind == UnitKind::DRAGOONS)
        && unit.specialty() == Specialty::SOLDIER
}

/// The unit's speciality where the battle named it, otherwise its kind.
fn unit_name(game: &Game, unit: i16, flags: i16) -> Line {
    let record = unit_record(game, unit);
    let name = if flags & SPECIALIST_FLAG != 0 {
        job_name(game, i16::from(record.specialty().0))
    } else {
        kind_name(&game.unit_types, record.kind(), ROUTINE)
    };
    word_line(game, name)
}

fn building_name(game: &Game, building: i16) -> i16 {
    table_i16(
        &game.buildings,
        field_position::<Building>(building, building::NAME_OFFSET),
        ROUTINE,
    )
}

fn word_line(game: &Game, word: i16) -> Line {
    let mut line = [0; LINE_BYTES];
    say_string(&mut line, &game.text_pool, word);
    line
}

fn misc_line(game: &Game, misc_word: usize) -> Line {
    word_line(game, game.misc_words[misc_word])
}

#[derive(Clone, Copy)]
enum Sign {
    Plus,
    Minus,
}

#[derive(Clone, Copy)]
enum Percent {
    With,
    Without,
}

fn signed_line(number: i16, sign: Sign, percent: Percent) -> Line {
    let mut line = [0; LINE_BYTES];
    match sign {
        Sign::Plus => plus_string(&mut line),
        Sign::Minus => minus_string(&mut line),
    }
    say_number(&mut line, number);
    if let Percent::With = percent {
        percent_string(&mut line);
    }
    line
}

fn percent_entry(game: &Game, misc_word: usize, sign: Sign, percent: i16) -> Entry {
    Entry {
        picture: Picture::None,
        label: misc_line(game, misc_word),
        value: signed_line(percent, sign, Percent::With),
    }
}

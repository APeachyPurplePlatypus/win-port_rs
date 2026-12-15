//! The cheat menu's entry that makes a unit on the cursor's square.

use crate::colony::{COLONY_RECORD_BYTES, COLONY_TABLE_CAPACITY};
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::map_redraw::draw_map;
use crate::nearest::{find_close_colony, find_close_village};
use crate::popup_text::PopupFonts;
use crate::text_dialogs::{ask_text_resource, show_text_dialog_1048_e3ae};
use crate::unit::{Unit, UnitKind, HOME_OFFSET, SPECIALTY_OFFSET, UNIT_RECORD_BYTES};
use crate::unit_creation::create_unit;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "CheatMenuColonist";

/// The unit count at which the cheat makes no more units.
const MOST_UNITS: i16 = 300;
const NO_UNIT: i16 = -1;
const ANY: i16 = -1;

const UNIT_TEXT: &[u8] = b"CREATE";
const UNIT_TEXT_AFTER_INDEPENDENCE: &[u8] = b"CREATE2";
const SHIP_TEXT: &[u8] = b"CSHIP";
const NATION_TEXT: &[u8] = b"FOREIGN";
const NATION_TEXT_AFTER_INDEPENDENCE: &[u8] = b"FOREIGN2";

const UNIT_FIGURE: i16 = 1;
const SHIP_FIGURE: i16 = 0;
const NATION_FIGURE: i16 = 2;
const SHIP_FLAGS: i16 = 0;

/// The answers that make a unit of a kind and nothing more, from the first.
const PLAIN_KINDS: [UnitKind; 6] = [
    UnitKind::COLONISTS,
    UnitKind::PIONEERS,
    UnitKind::SOLDIERS,
    UnitKind::MISSIONARIES,
    UnitKind::SCOUTS,
    UnitKind::ARTILLERY,
];
const FIRST_PLAIN_ANSWER: i16 = 1;
const LAST_PLAIN_ANSWER: i16 = 6;
const WAGON_TRAIN_ANSWER: i16 = 7;
const TREASURE_TRAIN_ANSWER: i16 = 8;
const SHIP_ANSWER: i16 = 9;
/// The answers that make a tribe's unit, or after independence a soldier of the player's
/// power or of the crown, from the first.
const FIRST_FIGHTER_ANSWER: i16 = 10;
const LAST_FIGHTER_ANSWER: i16 = 13;
/// The first answer whose soldier is the crown's after independence.
const FIRST_CROWN_ANSWER: i16 = 12;
const SOLDIERS_AFTER_INDEPENDENCE: [UnitKind; 4] = [
    UnitKind::CONTINENTAL_ARMY,
    UnitKind::CONTINENTAL_CAVALRY,
    UnitKind::REGULARS,
    UnitKind::CAVALRY,
];
/// A tribe's unit is of the kind the answer names, counted on from here.
const TRIBE_KIND_BEFORE_THE_ANSWERS: i16 = 9;
/// A ship is of the kind the ship's answer names, counted on from here.
const SHIP_KIND_BEFORE_THE_ANSWERS: i16 = 0xc;
const CHANGE_NATION_ANSWER: i16 = 14;
/// The answer to the nation asked after independence that names the crown.
const CROWN_NATION_ANSWER: i16 = 1;

/// A treasure train made by the cheat holds this in its specialty byte; the original writes
/// the sugar planter's number there.
const TREASURE_TRAIN_SPECIALTY: u8 = 1;
/// The high four bits of the unit's owner byte, set on the unit the cheat makes.
const EVERY_HIGH_FLAG: u8 = 0xf0;

/// The original's `CheatMenuColonist`: while the game has fewer than 300 units, asks which
/// unit to make on the cursor's square, for the power on turn until another nation is chosen,
/// which asks again. A wagon train is given the nearest colony of its nation as its home, and
/// a treasure train its specialty. The unit made has every high flag of its owner byte set,
/// and the map is drawn afresh.
pub fn cheat_menu_colonist(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    if game.header.unit_count() >= MOST_UNITS {
        return;
    }
    let mut maker = UnitMaker {
        nation: game.header.turn_nation(),
        made: NO_UNIT,
    };
    loop {
        game.popup_figure = UNIT_FIGURE;
        let text = if game.header.is_independence_declared() {
            UNIT_TEXT_AFTER_INDEPENDENCE
        } else {
            UNIT_TEXT
        };
        let choice = ask_text_resource(game, host, controls, report, text, fonts);
        let last_answer = maker.act_on(game, host, clock, controls, report, choice, fonts);
        if last_answer != CHANGE_NATION_ANSWER {
            break;
        }
    }
    if maker.made != NO_UNIT {
        let unit = unit_record(game, maker.made);
        unit.set_owner_and_flags(unit.owner_and_flags() | EVERY_HIGH_FLAG);
    }
    draw_map(game, host, controls, report, true, fonts);
}

/// The nation the next unit is made for, and the unit made last, if any.
struct UnitMaker {
    nation: i16,
    made: i16,
}

impl UnitMaker {
    /// Does what the answer chosen asks, giving the last answer given: the ship's, when a
    /// ship was asked for.
    #[allow(clippy::too_many_arguments)]
    fn act_on(
        &mut self,
        game: &mut Game,
        host: &mut (impl Drawing
                  + WindowSystem
                  + SystemControls
                  + TickClock
                  + Resources
                  + CdPlayer
                  + SoundPlayer),
        clock: &mut dyn TickClock,
        controls: &mut Controls,
        report: &mut ReportWindowParts,
        choice: i16,
        fonts: PopupFonts,
    ) -> i16 {
        match choice {
            FIRST_PLAIN_ANSWER..=LAST_PLAIN_ANSWER => {
                let kind = PLAIN_KINDS[(choice - FIRST_PLAIN_ANSWER) as usize];
                self.made = make_on_the_cursor(
                    game,
                    host,
                    clock,
                    controls,
                    report,
                    i16::from(kind.0),
                    self.nation,
                    fonts,
                );
            }
            WAGON_TRAIN_ANSWER => {
                let kind = i16::from(UnitKind::WAGON_TRAIN.0);
                self.made = make_on_the_cursor(
                    game,
                    host,
                    clock,
                    controls,
                    report,
                    kind,
                    self.nation,
                    fonts,
                );
                let (x, y) = (game.cursor.column, game.cursor.row);
                let home = find_close_colony(game, x, y, self.nation, ANY);
                write_unit_byte(game, self.made, HOME_OFFSET, home as u8);
            }
            TREASURE_TRAIN_ANSWER => {
                let kind = i16::from(UnitKind::TREASURE_TRAIN.0);
                self.made = make_on_the_cursor(
                    game,
                    host,
                    clock,
                    controls,
                    report,
                    kind,
                    self.nation,
                    fonts,
                );
                write_unit_byte(game, self.made, SPECIALTY_OFFSET, TREASURE_TRAIN_SPECIALTY);
            }
            SHIP_ANSWER => {
                game.popup_figure = SHIP_FIGURE;
                let ship = show_text_dialog_1048_e3ae(
                    game, host, controls, report, SHIP_TEXT, SHIP_FLAGS, fonts,
                );
                if ship > 0 {
                    let kind = ship.wrapping_add(SHIP_KIND_BEFORE_THE_ANSWERS);
                    self.made = make_on_the_cursor(
                        game,
                        host,
                        clock,
                        controls,
                        report,
                        kind,
                        self.nation,
                        fonts,
                    );
                }
                return ship;
            }
            FIRST_FIGHTER_ANSWER..=LAST_FIGHTER_ANSWER => {
                if game.header.is_independence_declared() {
                    self.nation = if choice < FIRST_CROWN_ANSWER {
                        game.header.player_nation()
                    } else {
                        game.header.mother_country()
                    };
                    let kind =
                        SOLDIERS_AFTER_INDEPENDENCE[(choice - FIRST_FIGHTER_ANSWER) as usize];
                    self.made = make_on_the_cursor(
                        game,
                        host,
                        clock,
                        controls,
                        report,
                        i16::from(kind.0),
                        self.nation,
                        fonts,
                    );
                } else {
                    let (x, y) = (game.cursor.column, game.cursor.row);
                    if find_close_village(game, x, y, ANY, ANY) >= 0 {
                        let kind = choice + TRIBE_KIND_BEFORE_THE_ANSWERS;
                        let tribe = game.current.tribe_nation;
                        self.made = make_on_the_cursor(
                            game, host, clock, controls, report, kind, tribe, fonts,
                        );
                    }
                }
            }
            CHANGE_NATION_ANSWER => {
                self.nation = asked_nation(game, host, controls, report, fonts);
            }
            _ => {}
        }
        choice
    }
}

/// Asks which nation the units are to be made for, one-based. Before independence any
/// nation may be chosen, the power on turn when none is; after it, the crown or the player's
/// power.
fn asked_nation(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) -> i16 {
    game.popup_figure = NATION_FIGURE;
    if game.header.is_independence_declared() {
        let answer = ask_text_resource(
            game,
            host,
            controls,
            report,
            NATION_TEXT_AFTER_INDEPENDENCE,
            fonts,
        );
        if answer.wrapping_sub(1) == CROWN_NATION_ANSWER {
            game.header.mother_country()
        } else {
            game.header.player_nation()
        }
    } else {
        let nation =
            ask_text_resource(game, host, controls, report, NATION_TEXT, fonts).wrapping_sub(1);
        if nation < 0 {
            game.header.turn_nation()
        } else {
            nation
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn make_on_the_cursor(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    kind: i16,
    nation: i16,
    fonts: PopupFonts,
) -> i16 {
    let (x, y) = (game.cursor.column, game.cursor.row);
    create_unit(
        game, host, clock, controls, report, kind, nation, x, y, fonts,
    )
}

/// Writes a byte of the unit made, which may be none.
// BUG(1995) B129: with no unit made, the byte is written to unit -1, the last bytes of the
// colony table.
fn write_unit_byte(game: &mut Game, unit: i16, offset: usize, value: u8) {
    if unit == NO_UNIT {
        let last_colony = &mut game.colonies[COLONY_TABLE_CAPACITY - 1];
        last_colony.0[COLONY_RECORD_BYTES - UNIT_RECORD_BYTES + offset] = value;
    } else {
        unit_record(game, unit).0[offset] = value;
    }
}

fn unit_record(game: &mut Game, unit: i16) -> &mut Unit {
    usize::try_from(unit)
        .ok()
        .and_then(|record| game.units.records.get_mut(record))
        .unwrap_or_else(|| panic!("{ROUTINE} writes to unit {unit}, outside the unit table"))
}

//! The crown's war chest, and the units for its expeditionary force it buys from it.

use crate::army::{type_of_army, ARTILLERY_ARM, MOUNTED_ARM, NAVAL_ARM};
use crate::control_chain::Controls;
use crate::current::set_europe;
use crate::game::{Game, FORCE_KINDS};
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::message_arguments::popup_say;
use crate::nation::{Nation, BELLS_TOTAL_OFFSET, EUROPEAN_NATION_COUNT, ROYAL_GOLD_OFFSET};
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_i16, table_i32, write_table_i16, write_table_i32};
use crate::text_dialogs::popm;
use crate::unit::UnitKind;
use crate::unit_type::{self, UnitType};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "royal_edicts";

const FOOT_ARM: i16 = 0;
const PRICE_OF_A_UNIT: i32 = 1800;
const ALLOWANCE_BASE: i16 = 10;
/// Each step of difficulty adds this much to the crown's allowance.
const ALLOWANCE_PER_DIFFICULTY_SHIFT: u32 = 3;
/// The allowance doubles in each of these years and after.
const DOUBLING_YEARS: [i16; 3] = [1600, 1700, 1750];

const PURCHASE_TEXT: &[u8] = b"KINGBUY";
const PURCHASE_FIGURE: i16 = 1;
const UNIT_SLOT: i16 = 0;

/// The original's `royal_edicts`: until independence is declared the crown adds its
/// allowance to its war chest for the power, and once the chest holds 1800 it buys a unit
/// for the expeditionary force, of the arm the force most lacks, tells the power, and adds
/// the power's free colonists to the count at `BELLS_TOTAL_OFFSET`.
///
/// The original also tells of a unit raised once independence is declared, with the text
/// `KINGMOBILIZE`, but returns before it can: that branch is left out.
///
/// Panics for a power outside the four, whose free colonists the original reads from
/// beside their table.
pub fn royal_edicts(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    nation: i16,
    fonts: PopupFonts,
) {
    set_europe(game, nation);
    if game.header.is_independence_declared() {
        return;
    }
    let chest = war_chest(game).wrapping_add(i32::from(allowance(game)));
    set_war_chest(game, chest);
    if chest < PRICE_OF_A_UNIT {
        return;
    }
    let mut forces = game.header.royal_forces();
    let arm = arm_most_lacking(forces);
    let kind = type_of_army(game, arm, game.header.mother_country());
    forces[arm as usize] = forces[arm as usize].wrapping_add(1);
    game.header.set_royal_forces(forces);
    popup_say(game, UNIT_SLOT, unit_name(game, kind));
    popm(
        game,
        host,
        controls,
        report,
        PURCHASE_TEXT,
        PURCHASE_FIGURE,
        fonts,
    );
    set_war_chest(game, war_chest(game).wrapping_sub(PRICE_OF_A_UNIT));
    let free_colonists = free_colonists(game, nation);
    add_to_bells_total(game, i16::from(free_colonists));
}

/// What the crown adds each turn: ten and eight for each step of difficulty, doubled in
/// 1600, 1700 and 1750 and after.
fn allowance(game: &Game) -> i16 {
    let difficulty = i16::from(game.header.difficulty());
    let base = (difficulty << ALLOWANCE_PER_DIFFICULTY_SHIFT).wrapping_add(ALLOWANCE_BASE);
    let year = game.header.year();
    DOUBLING_YEARS
        .iter()
        .filter(|doubling_year| year >= **doubling_year)
        .fold(base, |allowance, _| allowance.wrapping_add(allowance))
}

/// Foot, unless the cavalry is short of a third of the regulars, the artillery of a
/// quarter of them, or the men-of-war of a tenth of the land force, each later test
/// overruling those before it. Counts are summed and divided at 16 bits.
fn arm_most_lacking(forces: [i16; FORCE_KINDS]) -> i16 {
    let count_of = |arm: i16| forces[arm as usize];
    let regulars = count_of(FOOT_ARM);
    let mut arm = FOOT_ARM;
    if regulars.wrapping_add(2) / 3 > count_of(MOUNTED_ARM) {
        arm = MOUNTED_ARM;
    }
    if regulars / 4 > count_of(ARTILLERY_ARM) {
        arm = ARTILLERY_ARM;
    }
    let land_force = regulars
        .wrapping_add(count_of(MOUNTED_ARM))
        .wrapping_add(count_of(ARTILLERY_ARM));
    if land_force.wrapping_add(5) / 10 > count_of(NAVAL_ARM) {
        arm = NAVAL_ARM;
    }
    arm
}

fn war_chest_position(game: &Game) -> i32 {
    field_position::<Nation>(game.current.nation, ROYAL_GOLD_OFFSET)
}

fn war_chest(game: &Game) -> i32 {
    table_i32(&game.nations, war_chest_position(game), ROUTINE)
}

fn set_war_chest(game: &mut Game, amount: i32) {
    let position = war_chest_position(game);
    write_table_i32(&mut game.nations, position, amount, ROUTINE);
}

fn add_to_bells_total(game: &mut Game, added: i16) {
    let position = field_position::<Nation>(game.current.nation, BELLS_TOTAL_OFFSET);
    let total = table_i16(&game.nations, position, ROUTINE).wrapping_add(added);
    write_table_i16(&mut game.nations, position, total, ROUTINE);
}

fn free_colonists(game: &Game, nation: i16) -> u8 {
    assert!(
        (0..i16::from(EUROPEAN_NATION_COUNT)).contains(&nation),
        "{ROUTINE} reads the free colonists of nation {nation} in a table that holds \
         {EUROPEAN_NATION_COUNT}"
    );
    game.standings.free_colonists[nation as usize]
}

fn unit_name(game: &Game, kind: UnitKind) -> i16 {
    let position = field_position::<UnitType>(i16::from(kind.0), unit_type::NAME_OFFSET);
    table_i16(&game.unit_types, position, ROUTINE)
}

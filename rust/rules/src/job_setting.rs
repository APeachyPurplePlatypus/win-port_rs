//! Moving one of the current colony's people into a job: inside the colony, out of it as a
//! unit, or into it from the colony's square, with the equipment the job needs.

use crate::arithmetic::{max_int_1018_b34f, min_int_1018_b329};
use crate::cargo::job_cargo;
use crate::colony::{self, Colony};
use crate::colony_facts::set_building;
use crate::colony_people::{
    delete_colonist, get_job, get_specialty, job_transfer_type, set_specialty, JobTransfer,
};
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::nation::has_father;
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_byte_mut};
use crate::stack_counts::reset_colony_units;
use crate::teaching::set_progress;
use crate::unit::{Orders, Specialty, Unit, UnitKind};
use crate::unit_chain::nth_unit_with_job;
use crate::unit_creation::create_unit;
use crate::unit_facts::unit_of_job;
use crate::unit_removal::delete_unit;
use crate::unit_turn::end_unit_turn;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "set_job";
const FOOD: i16 = 0;
const HORSES: i16 = 8;
const TOOLS: i16 = 14;
const MUSKETS: i16 = 15;
const STOCKED_GOODS: usize = 16;
const PIONEER_JOB: i16 = 20;
/// Horses and muskets go with a job, and come back from one, fifty at a time.
const EQUIPMENT_LOT: i16 = 50;
/// Tools go with a pioneer in twenties, up to a hundred.
const TOOLS_LOT: i16 = 20;
const MOST_TOOLS_TAKEN: i16 = 100;
const MOST_PEOPLE_IN_A_COLONY: i16 = 0x20;
/// What a colony's bells needed for full support grow by when a unit joins it.
const BELLS_FOR_A_NEWCOMER: i32 = 100;
const RENE_ROBERT_CAVELIER_DE_LA_SALLE: i16 = 9;
const PEOPLE_FOR_LA_SALLES_STOCKADE: i16 = 3;
const STOCKADE: i16 = 0;
/// What the original gives where it never sets its answer.
const UNSET_ANSWER: i16 = 0;

/// The original's `set_job`: puts one of the current colony's people to a job and gives
/// the person's new number among its people. The equipment of the old job goes back to the
/// colony's stock and that of the new one is taken from it. A person may stay inside, leave
/// as a unit of the job's kind, change kind outside, or join the colony from its square.
#[allow(clippy::too_many_arguments)]
pub fn set_job(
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
    person: i16,
    job: i16,
    fonts: PopupFonts,
) -> i16 {
    let old_job = get_job(game, person);
    return_equipment(game, person, old_job);
    let kept = equipment_kept(game);
    if old_job != job {
        set_progress(game, person, 0);
    }
    let answer = match job_transfer_type(game, person, job) {
        JobTransfer::StaysInside => {
            set_job_inside(game, person, job);
            person
        }
        JobTransfer::LeavesColony => leave_colony(
            game, host, clock, controls, report, person, job, &kept, fonts,
        ),
        JobTransfer::StaysOutside => {
            change_unit_outside(game, host, controls, report, person, job, &kept, fonts)
        }
        JobTransfer::EntersColony => {
            enter_colony(game, host, clock, controls, report, person, job, fonts)
        }
    };
    take_equipment(game, job, &kept);
    if current_colony(game).population() == 0 {
        game.is_colony_left_empty = true;
    }
    answer
}

/// How much of each goods a job takes from the colony's stock, held in a byte.
type EquipmentKept = [u8; STOCKED_GOODS];

fn return_equipment(game: &mut Game, person: i16, old_job: i16) {
    for &goods in job_cargo(old_job) {
        let unit = unit_of_person_outside(game, person);
        let returned = match goods {
            TOOLS => i16::from(unit_record(game, unit).tools()),
            HORSES => EQUIPMENT_LOT,
            FOOD => 0,
            _ => EQUIPMENT_LOT,
        };
        let stock = stock(game, goods);
        set_stock(game, goods, stock.wrapping_add(returned));
    }
}

fn equipment_kept(game: &Game) -> EquipmentKept {
    let mut kept = [0; STOCKED_GOODS];
    let tools_in_lots = stock(game, TOOLS) / TOOLS_LOT;
    kept[TOOLS as usize] = min_int_1018_b329(MOST_TOOLS_TAKEN, tools_in_lots * TOOLS_LOT) as u8;
    kept[MUSKETS as usize] = EQUIPMENT_LOT as u8;
    kept[HORSES as usize] = EQUIPMENT_LOT as u8;
    kept
}

fn take_equipment(game: &mut Game, job: i16, kept: &EquipmentKept) {
    for &goods in job_cargo(job) {
        let taken = i16::from(kept[goods as usize]);
        let left = stock(game, goods).wrapping_sub(taken);
        set_stock(game, goods, max_int_1018_b34f(0, left));
    }
}

fn set_job_inside(game: &mut Game, person: i16, job: i16) {
    let colony = game.current.colony_record as i16;
    let position = field_position::<Colony>(colony, colony::JOBS_OFFSET) + i32::from(person);
    *table_byte_mut(&mut game.colonies, position, ROUTINE) = job as u8;
}

#[allow(clippy::too_many_arguments)]
fn leave_colony(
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
    person: i16,
    job: i16,
    kept: &EquipmentKept,
    fonts: PopupFonts,
) -> i16 {
    let colony = current_colony(game);
    let (nation, x, y) = (colony.nation(), colony.x(), colony.y());
    let kind = unit_of_job(game, job);
    let unit = create_unit(
        game,
        host,
        clock,
        controls,
        report,
        kind,
        i16::from(nation),
        i16::from(x),
        i16::from(y),
        fonts,
    );
    if unit < 0 {
        // BUG(1995) B114: the colonist stays, and the answer is never set.
        return UNSET_ANSWER;
    }
    end_unit_turn(game, unit);
    let specialty = get_specialty(game, person);
    let record = unit_record_mut(game, unit);
    record.set_specialty(Specialty(specialty as i8));
    give_pioneer_tools(record, job, kept);
    delete_colonist(game, person);
    let answer = i16::from(current_colony(game).population());
    reset_colony_units(game, host, controls, report, fonts);
    answer
}

#[allow(clippy::too_many_arguments)]
fn change_unit_outside(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    person: i16,
    job: i16,
    kept: &EquipmentKept,
    fonts: PopupFonts,
) -> i16 {
    let unit = unit_of_person_outside(game, person);
    let kind = unit_of_job(game, job);
    let record = unit_record_mut(game, unit);
    record.set_kind(UnitKind(kind as u8));
    record.set_orders(Orders::NONE);
    give_pioneer_tools(record, job, kept);
    end_unit_turn(game, unit);
    reset_colony_units(game, host, controls, report, fonts);
    person
}

#[allow(clippy::too_many_arguments)]
fn enter_colony(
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
    person: i16,
    job: i16,
    fonts: PopupFonts,
) -> i16 {
    let population = i16::from(current_colony(game).population());
    if population >= MOST_PEOPLE_IN_A_COLONY {
        // BUG(1995) B114: the unit stays outside, and the answer is never set.
        return UNSET_ANSWER;
    }
    let unit = unit_of_person_outside(game, person);
    let colony = current_colony_mut(game);
    let bells = colony.bells_for_full_support();
    colony.set_bells_for_full_support(bells.wrapping_add(BELLS_FOR_A_NEWCOMER));
    colony.set_population((population as i8).wrapping_add(1));
    let newcomer = population;
    set_job(game, host, clock, controls, report, newcomer, job, fonts);
    let specialty = unit_record(game, unit).specialty();
    set_specialty(game, newcomer, i16::from(specialty.0));
    delete_unit(game, unit);
    if is_stockade_given_by_la_salle(game) {
        set_building(game, STOCKADE, true);
    }
    reset_colony_units(game, host, controls, report, fonts);
    newcomer
}

fn is_stockade_given_by_la_salle(game: &Game) -> bool {
    let colony = current_colony(game);
    i16::from(colony.population()) >= PEOPLE_FOR_LA_SALLES_STOCKADE
        && has_father(
            &game.nations,
            i16::from(colony.nation()),
            RENE_ROBERT_CAVELIER_DE_LA_SALLE,
        )
}

fn give_pioneer_tools(record: &mut Unit, job: i16, kept: &EquipmentKept) {
    if job == PIONEER_JOB {
        record.set_tools(kept[TOOLS as usize]);
    }
}

fn unit_of_person_outside(game: &Game, person: i16) -> i16 {
    let population = i16::from(current_colony(game).population());
    nth_unit_with_job(game, person.wrapping_sub(population))
}

fn unit_record(game: &Game, unit: i16) -> &Unit {
    &game.units.records[record_in_table(game, unit)]
}

fn unit_record_mut(game: &mut Game, unit: i16) -> &mut Unit {
    let record = record_in_table(game, unit);
    &mut game.units.records[record]
}

fn record_in_table(game: &Game, unit: i16) -> usize {
    usize::try_from(unit)
        .ok()
        .filter(|&record| record < game.units.records.len())
        .unwrap_or_else(|| panic!("{ROUTINE} reads unit {unit}, outside the unit table"))
}

fn current_colony(game: &Game) -> &Colony {
    &game.colonies[game.current.colony_record]
}

fn current_colony_mut(game: &mut Game) -> &mut Colony {
    &mut game.colonies[game.current.colony_record]
}

fn stock(game: &Game, goods: i16) -> i16 {
    let at = stock_position(goods);
    let record = &current_colony(game).0;
    i16::from_le_bytes([record[at], record[at + 1]])
}

fn set_stock(game: &mut Game, goods: i16, stock: i16) {
    let at = stock_position(goods);
    let record = &mut current_colony_mut(game).0;
    record[at..at + 2].copy_from_slice(&stock.to_le_bytes());
}

fn stock_position(goods: i16) -> usize {
    colony::STOCK_OFFSET + goods as usize * 2
}

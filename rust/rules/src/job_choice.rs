//! Whether the colonist picked on the colony screen can be given a job.

use crate::cargo::job_cargo;
use crate::colonist::{
    Specialty, COLONIST_FROM_DOCKS, CONVERT, INDENTURED_SERVANT, MISSIONARY, SCHOOL_OFFSET,
};
use crate::colony::{Colony, STOCK_OFFSET};
use crate::colony_facts::{building_of_job, has_building};
use crate::colony_people::get_specialty;
use crate::game::Game;
use crate::nation::{NationControl, EUROPEAN_NATION_COUNT};
use crate::record::{field_position, table_i16};

/// What `job_available` says of a job, with the numbers the original gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobAvailability {
    Open = -2,
    /// The colony has too little of the goods the job needs.
    LacksEquipment = -1,
    Closed = 0,
}

/// The jobs before this one are worked in the colony; this one and those after it are
/// what a colonist leaves the colony as.
const PLAIN_COLONIST_JOB: i16 = 19;
const TEACHER_JOB: i16 = 18;
const MISSIONARY_JOB: i16 = 24;

const COLLEGE: i16 = 13;
const UNIVERSITY: i16 = 14;
const CHURCH: i16 = 37;

const TAUGHT_IN_COLLEGE: i16 = 2;
const TAUGHT_IN_UNIVERSITY: i16 = 3;
const TAUGHT_NOWHERE: i16 = 4;

const TOOLS: i16 = 14;
const TOOLS_NEEDED: i16 = 20;
const OTHER_GOODS_NEEDED: i16 = 50;
const STOCK_ENTRY_BYTES: i32 = 2;

/// The original's `job_available`: whether the colonist picked on the colony screen can be
/// given a job in the current colony.
///
/// Panics for a negative job, as `building_of_job` does.
pub fn job_available(game: &Game, job: i16) -> JobAvailability {
    let specialty = || get_specialty(game, game.selected_colonist);
    if job < PLAIN_COLONIST_JOB {
        let is_closed = !is_workplace_standing(game, job)
            || (job == TEACHER_JOB && !can_teach(game, specialty()));
        return if is_closed {
            JobAvailability::Closed
        } else {
            JobAvailability::Open
        };
    }
    if is_closed_to_specialty(game, job, specialty()) {
        JobAvailability::Closed
    } else if has_equipment_for(game, job) {
        JobAvailability::Open
    } else {
        JobAvailability::LacksEquipment
    }
}

fn is_workplace_standing(game: &Game, job: i16) -> bool {
    let workplace = building_of_job(&game.building_of_job, job);
    workplace < 0 || has_building(game, workplace) != 0
}

/// Whether the colony has the school a colonist of this speciality teaches in. A plain
/// colonist from the docks is looked up as an indentured servant.
fn can_teach(game: &Game, specialty: i16) -> bool {
    let listed_specialty = if specialty == COLONIST_FROM_DOCKS {
        INDENTURED_SERVANT
    } else {
        specialty
    };
    let position = field_position::<Specialty>(listed_specialty, SCHOOL_OFFSET);
    match table_i16(&game.specialties, position, "job_available") {
        TAUGHT_NOWHERE => false,
        TAUGHT_IN_UNIVERSITY => has_building(game, UNIVERSITY) != 0,
        TAUGHT_IN_COLLEGE => has_building(game, COLLEGE) != 0,
        _ => true,
    }
}

fn is_closed_to_specialty(game: &Game, job: i16, specialty: i16) -> bool {
    if job > PLAIN_COLONIST_JOB && specialty == CONVERT {
        return true;
    }
    match job {
        PLAIN_COLONIST_JOB => specialty == MISSIONARY && is_colony_number_a_human_nation(game),
        MISSIONARY_JOB => has_building(game, CHURCH) == 0 && specialty != MISSIONARY,
        _ => false,
    }
}

// BUG(1995) B12: the number of the current colony is used as a nation's number, so whether
// a missionary may become a plain colonist depends on which colony it is in.
fn is_colony_number_a_human_nation(game: &Game) -> bool {
    let colony_number = game.current.colony_requested;
    if colony_number >= i16::from(EUROPEAN_NATION_COUNT) {
        return false;
    }
    assert!(
        colony_number >= 0,
        "job_available reads who plays nation {colony_number}"
    );
    game.nation_texts[colony_number as usize].control() == NationControl::HUMAN
}

fn has_equipment_for(game: &Game, job: i16) -> bool {
    let current_colony = game.current.colony_record as i16;
    job_cargo(job).iter().all(|&goods| {
        let needed = if goods == TOOLS {
            TOOLS_NEEDED
        } else {
            OTHER_GOODS_NEEDED
        };
        let position = field_position::<Colony>(current_colony, STOCK_OFFSET)
            + i32::from(goods) * STOCK_ENTRY_BYTES;
        table_i16(&game.colonies, position, "job_available") >= needed
    })
}

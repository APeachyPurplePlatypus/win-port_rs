//! What the colony's advisor objects to when one of its people is given a new job.

use crate::colonist::{
    Specialty, COLONIST_FROM_DOCKS, DRAGOON, INDENTURED_SERVANT, SCHOOL_OFFSET, SOLDIER,
};
use crate::colony_facts::has_building;
use crate::colony_people::{get_job, get_specialty, job_count, job_transfer_type, JobTransfer};
use crate::control_chain::Controls;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_i16};
use crate::sieges::siege_check;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "job_change_legal";

/// The objections, numbered as the original numbers them; each names the message the
/// colony screen shows for it.
pub const NO_OBJECTION: i16 = 0;
pub const COLONY_ABANDONED: i16 = 3;
pub const COLONY_FULL: i16 = 4;
pub const UNIVERSITY_FULL: i16 = 7;
pub const COLLEGE_FULL: i16 = 8;
pub const SCHOOLHOUSE_FULL: i16 = 9;
pub const NO_DOCKS: i16 = 0xd;
pub const NOTHING_TO_TEACH: i16 = 0x10;
pub const COLLEGE_NEEDED: i16 = 0x11;
pub const UNIVERSITY_NEEDED: i16 = 0x12;
pub const UNDER_SIEGE: i16 = 0x14;
pub const STOCKADE_KEPT: i16 = 0x15;
pub const MORE_THAN_THREE: i16 = 0x16;

const FISHERMAN: i16 = 8;
const TEACHER: i16 = 18;
/// Jobs above this one are held by at most three of a colony's people.
const LAST_UNLIMITED_JOB: i16 = 9;
const MOST_HOLDING_A_LIMITED_JOB: i16 = 3;
/// The jobs the original counts its people's jobs over.
const JOBS_COUNTED: usize = 25;

const STOCKADE: i16 = 0;
const DOCKS: i16 = 6;
const SCHOOLHOUSE: i16 = 12;
const COLLEGE: i16 = 13;
const UNIVERSITY: i16 = 14;

/// A colony of this many or fewer may not be left while it has a stockade.
const MOST_PEOPLE_KEEPING_A_STOCKADE: i8 = 3;
const FULL_COLONY: i8 = 32;

const TAUGHT_IN_COLLEGE: i16 = 2;
const TAUGHT_IN_UNIVERSITY: i16 = 3;

/// The original's `job_change_legal`: what is wrong with giving one of the current colony's
/// people `job`, or [`NO_OBJECTION`]. The job the person already holds is never objected to.
pub fn job_change_legal(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    colonist: i16,
    job: i16,
    fonts: PopupFonts,
) -> i16 {
    let specialty = get_specialty(game, colonist);
    if job == get_job(game, colonist) {
        return NO_OBJECTION;
    }
    let population = game.colonies[game.current.colony_record].population();
    match job_transfer_type(game, colonist, job) {
        JobTransfer::LeavesColony => {
            let objection = leaving_objection(game, host, controls, report, job, fonts);
            if objection != NO_OBJECTION {
                return objection;
            }
        }
        JobTransfer::EntersColony if population >= FULL_COLONY => return COLONY_FULL,
        _ => {}
    }
    if job == FISHERMAN && has_building(game, DOCKS) == 0 {
        return NO_DOCKS;
    }
    if job == TEACHER {
        let objection = teaching_objection(game, specialty);
        if objection != NO_OBJECTION {
            return objection;
        }
    }
    let others_with_the_job = others_holding(game, colonist, job);
    if others_with_the_job >= MOST_HOLDING_A_LIMITED_JOB && job > LAST_UNLIMITED_JOB {
        return MORE_THAN_THREE;
    }
    NO_OBJECTION
}

/// What is wrong with a person leaving the colony for a job outside it.
fn leaving_objection(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    job: i16,
    fonts: PopupFonts,
) -> i16 {
    let population = game.colonies[game.current.colony_record].population();
    if has_building(game, STOCKADE) != 0 && population <= MOST_PEOPLE_KEEPING_A_STOCKADE {
        return STOCKADE_KEPT;
    }
    let is_armed_job = job == SOLDIER || job == DRAGOON;
    if !is_armed_job && siege_check(game, host, controls, report, fonts).besiegers_ahead_by != 0 {
        return UNDER_SIEGE;
    }
    if population == 1 {
        return COLONY_ABANDONED;
    }
    NO_OBJECTION
}

/// What is wrong with a person becoming a teacher: the school full, or a speciality it does
/// not teach.
fn teaching_objection(game: &Game, specialty: i16) -> i16 {
    let teachers = job_count(game, TEACHER);
    let school_full = if has_building(game, UNIVERSITY) != 0 {
        (teachers >= 3).then_some(UNIVERSITY_FULL)
    } else if has_building(game, COLLEGE) != 0 {
        (teachers >= 2).then_some(COLLEGE_FULL)
    } else if has_building(game, SCHOOLHOUSE) != 0 {
        (teachers >= 1).then_some(SCHOOLHOUSE_FULL)
    } else {
        None
    };
    if let Some(objection) = school_full {
        return objection;
    }
    match school_teaching(game, specialty) {
        school if school > TAUGHT_IN_UNIVERSITY => NOTHING_TO_TEACH,
        TAUGHT_IN_UNIVERSITY if has_building(game, UNIVERSITY) == 0 => UNIVERSITY_NEEDED,
        TAUGHT_IN_COLLEGE if has_building(game, COLLEGE) == 0 => COLLEGE_NEEDED,
        _ => NO_OBJECTION,
    }
}

/// The school a speciality is taught in. A plain colonist from the docks is looked up as an
/// indentured servant.
fn school_teaching(game: &Game, specialty: i16) -> i16 {
    let listed_specialty = if specialty == COLONIST_FROM_DOCKS {
        INDENTURED_SERVANT
    } else {
        specialty
    };
    let position = field_position::<Specialty>(listed_specialty, SCHOOL_OFFSET);
    table_i16(&game.specialties, position, ROUTINE)
}

/// How many of the colony's other people inside it hold a job. The original counts every
/// job in a list of [`JOBS_COUNTED`], so a job past it would be counted past the list.
fn others_holding(game: &Game, colonist: i16, job: i16) -> i16 {
    let population = i16::from(game.colonies[game.current.colony_record].population());
    let others_jobs: Vec<i16> = (0..population)
        .filter(|&other| other != colonist)
        .map(|other| get_job(game, other))
        .collect();
    for other_job in others_jobs.iter().chain([&job]) {
        assert!(
            (0..JOBS_COUNTED as i16).contains(other_job),
            "{ROUTINE} counts job {other_job}, past the {JOBS_COUNTED} it counts"
        );
    }
    others_jobs
        .iter()
        .filter(|&&other_job| other_job == job)
        .count() as i16
}

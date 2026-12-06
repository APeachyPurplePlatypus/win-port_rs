//! The job and speciality of each of the current colony's people.
//!
//! A colony's people are numbered: first the colonists working inside it, whose jobs and
//! specialities the colony record keeps, then the colonist units standing on its square,
//! from the top.

use crate::colony::{Colony, JOBS_OFFSET, SPECIALTIES_OFFSET};
use crate::game::Game;
use crate::record::{field_position, table_byte, table_byte_mut};
use crate::unit::{Unit, SPECIALTY_OFFSET};
use crate::unit_chain::nth_unit_with_job;
use crate::unit_facts::job_of_unit;

/// Where one of the colony's people is kept.
enum Person {
    /// A colonist working inside, by the entry it has in the colony record's lists. The
    /// original does not check for a negative number, which reads before the lists.
    Inside { entry: i16 },
    /// A colonist unit standing on the colony's square.
    OnSquare { unit_index: i16 },
}

/// Panics, naming `routine`, when the square has no such colonist: the original would then
/// use whatever lies before the unit table, and no routine has been shown to do so.
fn person(game: &Game, person_number: i16, routine: &str) -> Person {
    let population = i16::from(game.colonies[game.current.colony_record].population());
    if population > person_number {
        return Person::Inside {
            entry: person_number,
        };
    }
    let number_on_square = person_number.wrapping_sub(population);
    let unit_index = nth_unit_with_job(game, number_on_square);
    assert!(
        unit_index >= 0,
        "{routine} finds no colonist {number_on_square} on the colony's square"
    );
    Person::OnSquare { unit_index }
}

fn position_in_current_colony(game: &Game, list_offset: usize, entry: i16) -> i32 {
    let current_colony = game.current.colony_record as i16;
    field_position::<Colony>(current_colony, list_offset) + i32::from(entry)
}

/// The original's `get_job`: the job one of the current colony's people does.
pub fn get_job(game: &Game, person_number: i16) -> i16 {
    const ROUTINE: &str = "get_job";

    match person(game, person_number, ROUTINE) {
        Person::Inside { entry } => {
            let position = position_in_current_colony(game, JOBS_OFFSET, entry);
            i16::from(table_byte(&game.colonies, position, ROUTINE))
        }
        Person::OnSquare { unit_index } => job_of_unit(game, unit_index),
    }
}

/// The original's `get_specialty`: the speciality of one of the current colony's people.
/// A colonist inside has an unsigned byte for it and a unit a signed one.
pub fn get_specialty(game: &Game, person_number: i16) -> i16 {
    const ROUTINE: &str = "get_specialty";

    match person(game, person_number, ROUTINE) {
        Person::Inside { entry } => {
            let position = position_in_current_colony(game, SPECIALTIES_OFFSET, entry);
            i16::from(table_byte(&game.colonies, position, ROUTINE))
        }
        Person::OnSquare { unit_index } => {
            let position = field_position::<Unit>(unit_index, SPECIALTY_OFFSET);
            i16::from(table_byte(&game.units.records, position, ROUTINE) as i8)
        }
    }
}

const DRAGOON_SPECIALTY: i16 = 23;
const SOLDIER_SPECIALTY: i16 = 21;

/// The original's `set_specialty`: gives one of the current colony's people a speciality.
/// A dragoon's is stored as a soldier's.
pub fn set_specialty(game: &mut Game, person_number: i16, specialty: i16) {
    const ROUTINE: &str = "set_specialty";

    let stored_specialty = if specialty == DRAGOON_SPECIALTY {
        SOLDIER_SPECIALTY
    } else {
        specialty
    };
    let specialty_byte = match person(game, person_number, ROUTINE) {
        Person::Inside { entry } => {
            let position = position_in_current_colony(game, SPECIALTIES_OFFSET, entry);
            table_byte_mut(&mut game.colonies, position, ROUTINE)
        }
        Person::OnSquare { unit_index } => {
            let position = field_position::<Unit>(unit_index, SPECIALTY_OFFSET);
            table_byte_mut(&mut game.units.records, position, ROUTINE)
        }
    };
    *specialty_byte = stored_specialty as u8;
}

/// The original's `job_count`: how many of the colonists working inside the current colony
/// do a job.
pub fn job_count(game: &Game, job: i16) -> i16 {
    let population = i16::from(game.colonies[game.current.colony_record].population());
    let colonists_with_job = (0..population).filter(|colonist| get_job(game, *colonist) == job);
    colonists_with_job.count() as i16
}

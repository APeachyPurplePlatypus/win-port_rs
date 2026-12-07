//! The job and speciality of each of the current colony's people.
//!
//! A colony's people are numbered: first the colonists working inside it, whose jobs and
//! specialities the colony record keeps, then the colonist units standing on its square,
//! from the top.

use crate::arithmetic::sort_pairs_by_key;
use crate::colonist::COLONIST;
use crate::colony::{Colony, JOBS_OFFSET, SPECIALTIES_OFFSET, WORKPLACES_OFFSET, WORKPLACE_COUNT};
use crate::colony_facts::{base_building, job_of_building, set_building};
use crate::colony_fields::get_field;
use crate::current::set_colony;
use crate::game::{Game, PendingLandUse, SPECIALTY_TALLY_COUNT};
use crate::record::{field_position, table_byte, table_byte_mut};
use crate::teaching::{get_progress, set_progress};
use crate::unit::{Unit, OWNER_NATION_MASK, SPECIALTY_OFFSET};
use crate::unit_chain::{next_unit, nth_unit_with_job};
use crate::unit_facts::{is_colonist, job_of_unit};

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

const STOCKADE: i16 = 0;

fn colonists_on_square(game: &Game) -> i16 {
    let mut colonist_count: i16 = 0;
    let mut unit_index = game.colony_square_first_unit;
    while unit_index >= 0 {
        if is_colonist(game, unit_index) {
            colonist_count = colonist_count.wrapping_add(1);
        }
        unit_index = next_unit(&game.units, unit_index);
    }
    colonist_count
}

/// The original's `guys_at_building`: how many of the current colony's colonists work in a
/// building; none for a building nobody works in. For the stockade and the buildings it is
/// built up into, the answer is the colonist units on the colony's square, as a negative
/// number.
pub fn guys_at_building(game: &Game, building: i16) -> i16 {
    if base_building(game, building) == STOCKADE {
        return colonists_on_square(game).wrapping_neg();
    }
    let job = job_of_building(&game.job_of_building, building);
    if job < 0 {
        return 0;
    }
    job_count(game, job)
}

/// What giving a job to one of a colony's people does to where the person is, numbered as
/// the original numbers them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobTransfer {
    StaysInside = 0,
    StaysOutside = 1,
    LeavesColony = 2,
    EntersColony = 3,
}

/// The original's `job_transfer_type`: whether a job takes one of the current colony's
/// people into the colony, out of it, or neither. Jobs from the plain colonist's up are
/// done outside.
pub fn job_transfer_type(game: &Game, person_number: i16, job: i16) -> JobTransfer {
    let population = i16::from(game.colonies[game.current.colony_record].population());
    let works_inside = population > person_number;
    let is_job_inside = job < COLONIST;
    match (works_inside, is_job_inside) {
        (true, true) => JobTransfer::StaysInside,
        (true, false) => JobTransfer::LeavesColony,
        (false, false) => JobTransfer::StaysOutside,
        (false, true) => JobTransfer::EntersColony,
    }
}

fn move_list_entry_down(game: &mut Game, list_offset: usize, entry: i16, routine: &str) {
    let source = position_in_current_colony(game, list_offset, entry + 1);
    let moved_byte = table_byte(&game.colonies, source, routine);
    let destination = position_in_current_colony(game, list_offset, entry);
    *table_byte_mut(&mut game.colonies, destination, routine) = moved_byte;
}

const NOBODY: i8 = -1;

/// Frees the place a removed colonist worked at and gives the colonists numbered after it
/// their new numbers. Only the low byte of the colonist's number is compared.
fn renumber_workplaces(colony: &mut Colony, removed_colonist: i8) {
    for workplace in &mut colony.0[WORKPLACES_OFFSET..][..WORKPLACE_COUNT] {
        let colonist_there = *workplace as i8;
        if colonist_there == removed_colonist {
            *workplace = NOBODY as u8;
        } else if colonist_there > removed_colonist {
            *workplace = (colonist_there - 1) as u8;
        }
    }
}

const BELLS_FOR_FULL_SUPPORT_PER_COLONIST: i32 = 100;
const LEAST_POPULATION_FOR_A_STOCKADE: i8 = 3;

/// The original's `delete_colonist`: takes a colonist out of those working inside the
/// current colony. The colonists numbered after it move down one, the place it worked at
/// is freed, and the colony's population and the bells it needs for full support fall.
/// When the job menu is doing this and fewer than three colonists are left, the colony
/// loses its stockade.
pub fn delete_colonist(game: &mut Game, colonist: i16) {
    const ROUTINE: &str = "delete_colonist";

    let mut entry = colonist;
    // The population is read afresh for every entry: moving a job into the entry before
    // the first overwrites the population itself.
    while entry < i16::from(game.colonies[game.current.colony_record].population()) - 1 {
        move_list_entry_down(game, JOBS_OFFSET, entry, ROUTINE);
        move_list_entry_down(game, SPECIALTIES_OFFSET, entry, ROUTINE);
        let progress_moved_down = get_progress(game, entry + 1);
        set_progress(game, entry, progress_moved_down);
        entry += 1;
    }
    let colony = &mut game.colonies[game.current.colony_record];
    renumber_workplaces(colony, colonist as i8);
    let population_left = colony.population().wrapping_sub(1);
    colony.set_population(population_left);
    let bells_for_full_support = colony
        .bells_for_full_support()
        .wrapping_sub(BELLS_FOR_FULL_SUPPORT_PER_COLONIST);
    colony.set_bells_for_full_support(bells_for_full_support);
    if game.job_popup_active != 0 && population_left < LEAST_POPULATION_FOR_A_STOCKADE {
        set_building(game, STOCKADE, false);
    }
}

/// The original's `arm_indians`: notes the square of the colony screen's map that a colonist
/// is about to be put to work on.
pub fn arm_indians(game: &mut Game, column: i16, row: i16) {
    game.pending_land_use = PendingLandUse {
        is_noted: 1,
        column,
        row,
    };
}

const NO_COLONIST: i16 = -1;

/// The original's `nth_guy_in_job`: the colonist inside the current colony who is the
/// `number`th, counted from zero, of those doing a job; -1 when there are fewer.
pub fn nth_guy_in_job(game: &Game, job: u8, number: i16) -> i16 {
    let population = i16::from(game.colonies[game.current.colony_record].population());
    (0..population)
        .filter(|colonist| get_job(game, *colonist) == i16::from(job))
        .zip(0i16..)
        .find(|(_colonist, number_in_job)| *number_in_job == number)
        .map_or(NO_COLONIST, |(colonist, _number_in_job)| colonist)
}

/// The original's `specialty_count`: how many of the colonists inside the current colony
/// have a speciality.
pub fn specialty_count(game: &Game, specialty: i16) -> i16 {
    let population = i16::from(game.colonies[game.current.colony_record].population());
    let colonists_with_specialty =
        (0..population).filter(|colonist| get_specialty(game, *colonist) == specialty);
    colonists_with_specialty.count() as i16
}

/// The job and the speciality of someone who works a field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldWork {
    pub job: i16,
    pub specialty: i16,
}

/// The original's `get_yield_type`: the job and the speciality of whoever works a place of
/// the colony screen's map, or nothing when nobody does. The original answers -1 for the
/// job then and leaves the speciality unset.
pub fn get_yield_type(game: &Game, column: i16, row: i16) -> Option<FieldWork> {
    let colonist = i16::from(get_field(game, column, row));
    if colonist < 0 {
        return None;
    }
    Some(FieldWork {
        job: get_job(game, colonist),
        specialty: get_specialty(game, colonist),
    })
}

/// The original's `experts_at_work`: how many of the colonists inside the current colony
/// do the job they are specialists in.
pub fn experts_at_work(game: &Game) -> i16 {
    let population = i16::from(game.colonies[game.current.colony_record].population());
    let experts_at_their_job = (0..population).filter(|colonist| {
        let specialty = get_specialty(game, *colonist);
        specialty < COLONIST && specialty == get_job(game, *colonist)
    });
    experts_at_their_job.count() as i16
}

fn tally_specialty(game: &mut Game, specialty: i16) {
    assert!(
        (0..SPECIALTY_TALLY_COUNT as i16).contains(&specialty),
        "collect_stats_1 tallies speciality {specialty}, and {SPECIALTY_TALLY_COUNT} are tallied"
    );
    let count = &mut game.specialty_tally[specialty as usize];
    *count = count.wrapping_add(1);
}

/// The original's `collect_stats_1`: counts a nation's colonists by speciality: its units
/// that have a colonist's job, and the people working inside each of its colonies. Only the
/// low byte of the nation is compared. Each colony that exists is made current in turn, so
/// the last stays current.
pub fn collect_stats_1(game: &mut Game, nation: i16) {
    const ROUTINE: &str = "collect_stats_1";

    game.specialty_tally = [0; SPECIALTY_TALLY_COUNT];
    for unit_index in 0..game.header.unit_count() {
        let owner_position =
            field_position::<Unit>(unit_index, crate::unit::OWNER_AND_FLAGS_OFFSET);
        let owner = table_byte(&game.units.records, owner_position, ROUTINE) & OWNER_NATION_MASK;
        if owner != nation as u8 || job_of_unit(game, unit_index) < 0 {
            continue;
        }
        let specialty_position = field_position::<Unit>(unit_index, SPECIALTY_OFFSET);
        let specialty = table_byte(&game.units.records, specialty_position, ROUTINE) as i8;
        tally_specialty(game, i16::from(specialty));
    }
    for colony in 0..game.header.colony_count() {
        set_colony(game, colony);
        let record = game.colonies[game.current.colony_record];
        if record.nation() != nation as u8 {
            continue;
        }
        for colonist in 0..i16::from(record.population()) {
            let specialty = get_specialty(game, colonist);
            tally_specialty(game, specialty);
        }
    }
}

const MOST_COLONISTS_SORTED: usize = 32;

/// Where each colonist of a colony stands once the colonists are in the order of their
/// jobs, colonists with the same job staying in the order they were in.
struct NewPlaces {
    places: [u8; MOST_COLONISTS_SORTED],
    population: usize,
}

impl NewPlaces {
    /// Panics for a number past the colony's colonists: the original reads a byte of its
    /// stack that it never set.
    fn of(&self, colonist: i16, what: &str) -> u8 {
        assert!(
            (0..self.population as i16).contains(&colonist),
            "sort_colonists_by_profession moves {what} {colonist} of {} colonists",
            self.population
        );
        self.places[colonist as usize]
    }
}

fn current_colony_bytes(game: &Game, offset: usize) -> [u8; MOST_COLONISTS_SORTED] {
    let colony = &game.colonies[game.current.colony_record];
    std::array::from_fn(|entry| colony.0[offset + entry])
}

/// The original's `sort_colonists_by_profession`: puts the current colony's colonists in
/// the order of their jobs, read as signed bytes, and carries along their specialities,
/// how far each has been taught, who is picked on the colony screen and who works each
/// place. A colony of fewer than two is left alone.
pub fn sort_colonists_by_profession(game: &mut Game) {
    let population = i16::from(game.colonies[game.current.colony_record].population());
    if population < 2 {
        return;
    }
    assert!(
        population as usize <= MOST_COLONISTS_SORTED,
        "sort_colonists_by_profession sorts {population} colonists, and has room for {MOST_COLONISTS_SORTED}"
    );
    let population = population as usize;
    let specialties = current_colony_bytes(game, SPECIALTIES_OFFSET);
    let progress: [i16; MOST_COLONISTS_SORTED] =
        std::array::from_fn(|colonist| get_progress(game, colonist as i16));
    let mut jobs = current_colony_bytes(game, JOBS_OFFSET).map(|job| job as i8);
    let mut colonists_in_order: [i8; MOST_COLONISTS_SORTED] =
        std::array::from_fn(|colonist| colonist as i8);
    sort_pairs_by_key(population as i16, &mut colonists_in_order, &mut jobs);

    let mut new_places = NewPlaces {
        places: [0; MOST_COLONISTS_SORTED],
        population,
    };
    for (place, colonist) in colonists_in_order[..population].iter().enumerate() {
        new_places.places[*colonist as usize] = place as u8;
    }
    for colonist in 0..population {
        let new_place = usize::from(new_places.places[colonist]);
        let colony = &mut game.colonies[game.current.colony_record];
        colony.0[SPECIALTIES_OFFSET + new_place] = specialties[colonist];
        colony.0[JOBS_OFFSET + colonist] = jobs[colonist] as u8;
        set_progress(game, new_place as i16, progress[colonist]);
    }
    game.selected_colonist = i16::from(new_places.of(game.selected_colonist, "picked colonist"));
    for workplace in 0..WORKPLACE_COUNT {
        let worker =
            game.colonies[game.current.colony_record].0[WORKPLACES_OFFSET + workplace] as i8;
        if worker >= 0 {
            let new_place = new_places.of(i16::from(worker), "worker");
            game.colonies[game.current.colony_record].0[WORKPLACES_OFFSET + workplace] = new_place;
        }
    }
}

//! What a colony's people make is the same as in the original.

use colonization_rules::colony::Colony;
use colonization_rules::colony_facts::set_building;
use colonization_rules::colony_yield::compute_colonist_yield;
use colonization_rules::game::Game;
use colonization_rules::nation::NationControl;
use original_check::assert_matches_original;

const COLONY_NATION_OFFSET: usize = 26;
const COLONY_STATUS_OFFSET: usize = 28;
const COLONY_POPULATION_OFFSET: usize = 31;
const COLONY_JOBS_OFFSET: usize = 32;
const COLONY_SPECIALTIES_OFFSET: usize = 64;
const COLONY_BELLS_OFFSET: usize = 194;
const COLONY_BELLS_FOR_FULL_SUPPORT_OFFSET: usize = 198;
const NATION_FLAGS_OFFSET: usize = 0;
const NATION_FATHER_BITS_OFFSET: usize = 7;
const HEADER_DIFFICULTY_OFFSET: usize = 38;
const BUILDING_GREATER_OFFSET: usize = 4;
const BUILDING_UPKEEP_OFFSET: usize = 9;
const TRIBE_ADJECTIVE_HIGH_BYTE_OFFSET: usize = 3;

/// These match `oracle/groups/colony_yield.c`.
const BUILDING_COUNT: usize = 42;
const BUILDING_JOB_COUNT: usize = 19;
const LAST_TRIBE: usize = 7;
const GOOD_NOT_ASKED_FOR: i16 = 0x5555;

const BUILDINGS_IN_A_LINE: usize = 3;
const NO_BUILDING: i8 = -1;
const FIRST_JOB_IN_A_BUILDING: usize = 9;
const BELLS_FOR_FULL_SUPPORT: i32 = 100;
const COLONIST: i16 = 0;

/// The buildings come in lines of three, each built up into the next.
fn greater_building(building: usize) -> i8 {
    if building % BUILDINGS_IN_A_LINE == BUILDINGS_IN_A_LINE - 1 {
        NO_BUILDING
    } else {
        building as i8 + 1
    }
}

/// The jobs done in a building each have a line of their own; the others have none.
fn building_of_job(job: usize) -> i8 {
    if job < FIRST_JOB_IN_A_BUILDING {
        NO_BUILDING
    } else {
        ((job - FIRST_JOB_IN_A_BUILDING + 1) * BUILDINGS_IN_A_LINE) as i8
    }
}

/// Free for the first of a line, costly for the second, and for the third a cost that is
/// positive only when read as an unsigned byte.
fn upkeep_by_level(building: usize) -> i8 {
    [0, 5, -5][building % BUILDINGS_IN_A_LINE]
}

fn upkeep_everywhere(_building: usize) -> i8 {
    10
}

/// What the colony's nation is like and what the tables around the colony hold.
#[derive(Clone, Copy)]
struct World {
    nation: u8,
    nation_flags: u8,
    father_bits: [u8; 4],
    upkeep: fn(usize) -> i8,
    last_tribe_adjective_high_byte: u8,
}

const WORLDS: [World; 4] = [
    World {
        nation: 1,
        nation_flags: 0x00,
        father_bits: [0; 4],
        upkeep: upkeep_by_level,
        last_tribe_adjective_high_byte: 0,
    },
    World {
        nation: 1,
        nation_flags: 0x10,
        father_bits: [0xff; 4],
        upkeep: upkeep_by_level,
        last_tribe_adjective_high_byte: 1,
    },
    World {
        nation: 3,
        nation_flags: 0x10,
        father_bits: [0; 4],
        upkeep: upkeep_everywhere,
        last_tribe_adjective_high_byte: 0x80,
    },
    World {
        nation: 3,
        nation_flags: 0xef,
        father_bits: [0xff; 4],
        upkeep: upkeep_everywhere,
        last_tribe_adjective_high_byte: 1,
    },
];

/// What the colony itself is like.
#[derive(Clone, Copy)]
struct Site {
    /// How many buildings of every line stand.
    levels_standing: usize,
    control: NationControl,
    difficulty: u8,
    status: u8,
    population: i8,
    bells: i32,
}

fn sites() -> Vec<Site> {
    const CONTROLS_AND_DIFFICULTIES: [(NationControl, u8); 3] = [
        (NationControl::HUMAN, 0),
        (NationControl::HUMAN, 4),
        (NationControl::COMPUTER, 0),
    ];
    const STATUSES: [u8; 4] = [0x00, 0x02, 0x04, 0xf9];
    /// The colony of eleven has five and a half Tories, which the rounding makes six.
    const POPULATIONS_AND_BELLS: [(i8, i32); 5] = [(1, 0), (8, 50), (11, 50), (15, 0), (30, 0)];

    let mut sites = Vec::new();
    for levels_standing in 0..=BUILDINGS_IN_A_LINE {
        for (control, difficulty) in CONTROLS_AND_DIFFICULTIES {
            for status in STATUSES {
                for (population, bells) in POPULATIONS_AND_BELLS {
                    sites.push(Site {
                        levels_standing,
                        control,
                        difficulty,
                        status,
                        population,
                        bells,
                    });
                }
            }
        }
    }
    sites
}

fn game_of(world: &World, site: &Site) -> Game {
    let mut game = Game::blank();
    game.current.colony_record = 0;
    game.current.colony_requested = 0;
    for building in 0..BUILDING_COUNT {
        game.buildings[building].0[BUILDING_GREATER_OFFSET] = greater_building(building) as u8;
        game.buildings[building].0[BUILDING_UPKEEP_OFFSET] = (world.upkeep)(building) as u8;
        if building % BUILDINGS_IN_A_LINE < site.levels_standing {
            set_building(&mut game, building as i16, true);
        }
    }
    for (job, building) in game.building_of_job.iter_mut().enumerate() {
        *building = building_of_job(job) as u8;
    }
    game.tribe_words[LAST_TRIBE].0[TRIBE_ADJECTIVE_HIGH_BYTE_OFFSET] =
        world.last_tribe_adjective_high_byte;
    game.header.0[HEADER_DIFFICULTY_OFFSET] = site.difficulty;

    let nation = usize::from(world.nation);
    game.nations[nation].0[NATION_FLAGS_OFFSET] = world.nation_flags;
    game.nations[nation].0[NATION_FATHER_BITS_OFFSET..][..4].copy_from_slice(&world.father_bits);
    game.nation_texts[nation].set_control(site.control);

    let colony = &mut game.colonies[0].0;
    colony[COLONY_NATION_OFFSET] = world.nation;
    colony[COLONY_STATUS_OFFSET] = site.status;
    colony[COLONY_POPULATION_OFFSET] = site.population as u8;
    colony[COLONY_BELLS_OFFSET..][..4].copy_from_slice(&site.bells.to_le_bytes());
    colony[COLONY_BELLS_FOR_FULL_SUPPORT_OFFSET..][..4]
        .copy_from_slice(&BELLS_FOR_FULL_SUPPORT.to_le_bytes());
    game
}

fn oracle_case(world: &World, site: &Site, colony: &Colony, is_good_asked_for: bool) -> Vec<u8> {
    let mut case = colony.0.to_vec();
    case.push(world.nation_flags);
    case.extend(world.father_bits);
    case.push(site.control.0 as u8);
    case.push(site.difficulty);
    let mut last_tribe_words = [0; 6];
    last_tribe_words[TRIBE_ADJECTIVE_HIGH_BYTE_OFFSET] = world.last_tribe_adjective_high_byte;
    case.extend(last_tribe_words);
    for building in 0..BUILDING_COUNT {
        case.push(greater_building(building) as u8);
        case.push((world.upkeep)(building) as u8);
    }
    case.extend((0..BUILDING_JOB_COUNT).map(|job| building_of_job(job) as u8));
    case.extend(COLONIST.to_le_bytes());
    case.extend(i16::from(is_good_asked_for).to_le_bytes());
    case
}

/// The first colonist of the colony at every job done in a building, at jobs done in none
/// and at a number that is no job; as an expert at the job, a servant, a criminal, a convert
/// and someone else. The colony has no, one, two and three buildings of every line; few and
/// many people; rebels of no mark, each mark and neither among other flags; a nation led by
/// a person at the easiest and the hardest level and one led by the computer; with and
/// without every founding father and the mark that halves; and tables whose upkeep is
/// nothing, positive and negative. The good is asked for in every other case.
///
/// Left out: colonies of a nation that is not a European power, whose record the port
/// refuses to read from outside the table of nations; and difficulties past the hardest,
/// of which one makes both programs divide by nothing.
#[test]
fn compute_colonist_yield_matches_the_original() {
    const JOBS: [u8; 14] = [0, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 200];
    const SERVANT: u8 = 25;
    const CRIMINAL: u8 = 26;
    const CONVERT: u8 = 27;
    const FISHERMAN: u8 = 8;
    const FARMER: u8 = 0;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    let mut is_good_asked_for = false;
    for world in &WORLDS {
        for site in sites() {
            let mut game = game_of(world, &site);
            for job in JOBS {
                let someone_else = if job == FARMER { FISHERMAN } else { FARMER };
                for specialty in [job, SERVANT, CRIMINAL, CONVERT, someone_else] {
                    game.colonies[0].0[COLONY_JOBS_OFFSET] = job;
                    game.colonies[0].0[COLONY_SPECIALTIES_OFFSET] = specialty;
                    is_good_asked_for = !is_good_asked_for;
                    let colony = game.colonies[0];
                    oracle_input.extend(oracle_case(world, &site, &colony, is_good_asked_for));
                    let made = compute_colonist_yield(&game, COLONIST);
                    let good_handed_back = if is_good_asked_for {
                        made.good
                    } else {
                        GOOD_NOT_ASKED_FOR
                    };
                    for answer in [made.amount, good_handed_back] {
                        ported_results.extend(answer.to_le_bytes());
                    }
                }
            }
        }
    }
    assert_matches_original("compute_colonist_yield", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "compute_colonist_yield divides by zero at difficulty 10")]
fn a_difficulty_of_ten_is_refused() {
    let site = Site {
        difficulty: 10,
        ..sites()[0]
    };
    compute_colonist_yield(&game_of(&WORLDS[0], &site), COLONIST);
}

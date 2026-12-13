//! Who does which job in a colony, and some small routines about orders, are the same as in
//! the original.

use colonization_rules::arithmetic::{chebyshev_distance_xy, wrap_index};
use colonization_rules::cargo::fold_goods_index;
use colonization_rules::colonist::next_improve;
use colonization_rules::colony_facts::{job_is_useful, rebel_level};
use colonization_rules::colony_people::{experts_at_work, nth_guy_in_job, specialty_count};
use colonization_rules::current::{assess_upkeep, set_europe};
use colonization_rules::europe_trade::purchase_available;
use colonization_rules::game::Game;
use colonization_rules::random::crc;
use colonization_rules::route::{set_dest, set_order, set_route};
use colonization_rules::screen_area::in_shipyard;
use colonization_rules::teaching::spec_nibble_tier;
use colonization_rules::terrain::terrain_tile_index;
use colonization_rules::unit_facts::{orders_sentry, unit_of_job, JOB_UNIT_KIND_COUNT};
use original_check::{assert_matches_original, pattern_byte};

const COLONY_RECORD_BYTES: usize = 202;
const COLONY_NATION_OFFSET: usize = 26;
const COLONY_POPULATION_OFFSET: usize = 31;
const COLONY_BELLS_OFFSET: usize = 194;
const COLONY_BELLS_FOR_FULL_SUPPORT_OFFSET: usize = 198;
const NATION_BOLIVAR_OFFSET: usize = 9;
const NATION_BOLIVAR_BIT: u8 = 0x04;
const HEADER_SELECTED_UNIT_OFFSET: usize = 18;
const HEADER_COLONY_COUNT_OFFSET: usize = 30;
const BUILDING_GREATER_OFFSET: usize = 4;
const ROUTE_RECORD_BYTES: usize = 74;
const UNIT_RECORD_BYTES: usize = 28;

/// These match `oracle/groups/colony_jobs.c`.
const BUILDING_COUNT: usize = 42;
const BUILDING_JOB_COUNT: usize = 19;
const COLONY_JOBS_PATTERN_SALT: usize = 151;
const PATTERNED_COLONY_COUNT: usize = 2;
const REBEL_COLONY_COUNT: usize = 4;
const NO_NATION: i16 = -1;
const ORDERED_ROUTE_PATTERN_SALT: usize = 163;
const SENTRY_UNIT_COUNT: usize = 8;
const SENTRY_UNIT_PATTERN_SALT: usize = 167;

const NO_BUILDING: i8 = -1;
const POPULATIONS: [i8; 8] = [0, 1, 5, 32, 33, 127, -1, -128];

fn extend_with_i16s(bytes: &mut Vec<u8>, values: &[i16]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

fn set_header_i16(game: &mut Game, offset: usize, value: i16) {
    game.header.0[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

/// Every job, numbers that are no job and negative ones, with buildings in lines of three,
/// buildings none of which is built up into another, and jobs done in no building.
#[test]
fn job_is_useful_matches_the_original() {
    let lines_of_three: [i8; BUILDING_COUNT] = std::array::from_fn(|building| {
        if building % 3 == 2 {
            NO_BUILDING
        } else {
            building as i8 + 1
        }
    });
    let single_buildings = [NO_BUILDING; BUILDING_COUNT];
    let a_line_for_some_jobs: [i8; BUILDING_JOB_COUNT] = std::array::from_fn(|job| {
        if job < 9 {
            NO_BUILDING
        } else {
            (job as i8 - 8) * 3
        }
    });
    let the_last_of_a_line_for_every_job: [i8; BUILDING_JOB_COUNT] =
        std::array::from_fn(|job| job as i8 * 2 + 2);

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for greater_buildings in [lines_of_three, single_buildings] {
        for buildings_of_jobs in [a_line_for_some_jobs, the_last_of_a_line_for_every_job] {
            let mut game = Game::blank();
            for (building, greater_building) in greater_buildings.into_iter().enumerate() {
                game.buildings[building].0[BUILDING_GREATER_OFFSET] = greater_building as u8;
            }
            game.building_of_job = buildings_of_jobs.map(|building| building as u8);
            for job in (-3..=20).chain([255, i16::MIN, i16::MAX]) {
                oracle_input.extend(greater_buildings.map(|building| building as u8));
                oracle_input.extend(buildings_of_jobs.map(|building| building as u8));
                extend_with_i16s(&mut oracle_input, &[job]);
                extend_with_i16s(&mut ported_results, &[job_is_useful(&game, job)]);
            }
        }
    }
    assert_matches_original("job_is_useful", &oracle_input, &ported_results);
}

/// Every job of the table, with two tables: one of small kinds, and one of a byte's signed
/// extremes. Jobs before the colonist's and past the table are left out: the port stops at
/// them.
#[test]
fn unit_of_job_matches_the_original() {
    const FIRST_JOB: i16 = 19;
    let tables: [[i8; JOB_UNIT_KIND_COUNT]; 2] = [
        [3, 0, 2, 1, 4, 5, 9, -1, 11],
        [i8::MIN, i8::MAX, -1, 0, 1, -2, 0x40, -0x41, 7],
    ];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for table in tables {
        let mut game = Game::blank();
        game.job_unit_kinds = table;
        for job in FIRST_JOB..FIRST_JOB + JOB_UNIT_KIND_COUNT as i16 {
            oracle_input.extend(table.map(|kind| kind as u8));
            oracle_input.extend(job.to_le_bytes());
            ported_results.extend(unit_of_job(&game, job).to_le_bytes());
        }
    }
    assert_matches_original("unit_of_job", &oracle_input, &ported_results);
}

fn game_with_patterned_colony(population: i8) -> Game {
    let mut game = Game::blank();
    for (colony, record) in game.colonies[..PATTERNED_COLONY_COUNT]
        .iter_mut()
        .enumerate()
    {
        for (offset, byte) in record.0.iter_mut().enumerate() {
            *byte = pattern_byte(
                colony * COLONY_RECORD_BYTES + offset,
                COLONY_JOBS_PATTERN_SALT,
            );
        }
    }
    game.colonies[0].0[COLONY_POPULATION_OFFSET] = population as u8;
    game.current.colony_record = 0;
    game
}

/// Colonies of no, few, a full list's worth and more people than the list has entries, and
/// negative populations; every byte a job can be; and each of the first few who do it, one
/// before the first and one far past the last.
#[test]
fn nth_guy_in_job_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for population in POPULATIONS {
        let game = game_with_patterned_colony(population);
        for job in 0..=u8::MAX {
            for number in (-1..=4).chain([40]) {
                let arguments = [i16::from(population), i16::from(job), number];
                extend_with_i16s(&mut oracle_input, &arguments);
                extend_with_i16s(&mut ported_results, &[nth_guy_in_job(&game, job, number)]);
            }
        }
    }
    assert_matches_original("nth_guy_in_job", &oracle_input, &ported_results);
}

/// The same colonies, asked about every byte a speciality can be and numbers no byte
/// equals.
#[test]
fn specialty_count_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for population in POPULATIONS {
        let game = game_with_patterned_colony(population);
        for specialty in (0..=255).chain([256, 256 + 5, -1]) {
            extend_with_i16s(&mut oracle_input, &[i16::from(population), specialty]);
            extend_with_i16s(&mut ported_results, &[specialty_count(&game, specialty)]);
        }
    }
    assert_matches_original("specialty_count", &oracle_input, &ported_results);
}

/// A colony's nation, population, bells and bells for full support.
type RebelColony = (u8, i8, i32, i32);

/// Colonies of one nation with different support and sizes among another's; a nation whose
/// colonies have nobody, and one whose populations add up to nothing; and negative
/// populations.
const REBEL_COLONY_SETS: [[RebelColony; REBEL_COLONY_COUNT]; 3] = [
    [
        (1, 5, 50, 100),
        (1, 10, 0, 100),
        (2, 7, 100, 100),
        (1, 3, 200, 100),
    ],
    [
        (0, 0, 0, 100),
        (0, 0, 50, 100),
        (3, -3, 50, 100),
        (3, 3, 10, 100),
    ],
    [
        (1, -4, 50, 100),
        (1, 2, 100, 100),
        (1, 1, 0, 100),
        (2, 127, 30, 50),
    ],
];

/// Each set with none to all of its colonies counted and a negative count, asked about each
/// European power and a number whose low byte is one, with and without Simon Bolivar.
///
/// Left out: counts past the colonies the case sets.
#[test]
fn rebel_level_matches_the_original() {
    const NATIONS: [i16; 5] = [0, 1, 2, 3, 0x101];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for colonies in REBEL_COLONY_SETS {
        for colony_count in -1..=REBEL_COLONY_COUNT as i16 {
            for nation in NATIONS {
                for nation_with_bolivar in [NO_NATION, 1, 3] {
                    extend_with_i16s(
                        &mut oracle_input,
                        &[colony_count, nation, nation_with_bolivar],
                    );
                    let mut game = Game::blank();
                    for (record, (owner, population, bells, bells_for_full_support)) in
                        game.colonies.iter_mut().zip(colonies)
                    {
                        oracle_input.extend([owner, population as u8]);
                        oracle_input.extend(bells.to_le_bytes());
                        oracle_input.extend(bells_for_full_support.to_le_bytes());
                        record.0[COLONY_NATION_OFFSET] = owner;
                        record.0[COLONY_POPULATION_OFFSET] = population as u8;
                        record.0[COLONY_BELLS_OFFSET..][..4].copy_from_slice(&bells.to_le_bytes());
                        record.0[COLONY_BELLS_FOR_FULL_SUPPORT_OFFSET..][..4]
                            .copy_from_slice(&bells_for_full_support.to_le_bytes());
                    }
                    if nation_with_bolivar != NO_NATION {
                        game.nations[nation_with_bolivar as usize].0[NATION_BOLIVAR_OFFSET] =
                            NATION_BOLIVAR_BIT;
                    }
                    set_header_i16(&mut game, HEADER_COLONY_COUNT_OFFSET, colony_count);
                    game.current.colony_requested = -1;
                    game.current.colony_record = REBEL_COLONY_COUNT - 1;
                    let level = rebel_level(&mut game, nation);
                    let answers = [
                        level,
                        game.current.colony_requested,
                        game.current.colony_record as i16,
                    ];
                    extend_with_i16s(&mut ported_results, &answers);
                }
            }
        }
    }
    assert_matches_original("rebel_level", &oracle_input, &ported_results);
}

/// Points before, on and past each edge of the shipyard, far from it and at the ends of
/// what 16 bits hold.
#[test]
fn in_shipyard_matches_the_original() {
    const XS: [i16; 10] = [
        0x11b,
        0x11c,
        0x11d,
        0x1be,
        0x1bf,
        0x1c0,
        0,
        350,
        i16::MIN,
        i16::MAX,
    ];
    const YS: [i16; 10] = [
        0x101,
        0x102,
        0x103,
        0x191,
        0x192,
        0x193,
        0,
        300,
        i16::MIN,
        i16::MAX,
    ];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for x in XS {
        for y in YS {
            extend_with_i16s(&mut oracle_input, &[x, y]);
            ported_results.push(u8::from(in_shipyard(x, y)));
        }
    }
    assert_matches_original("inShipyard", &oracle_input, &ported_results);
}

/// Every order of both lists and the numbers around them, for the first stop of the first
/// route, the last stop of the last and one between, given goods inside the half byte, past
/// it, negative and at the ends of what 16 bits hold.
///
/// Left out: orders so far from the lists that their byte lies outside the route table,
/// which the port refuses.
#[test]
fn set_order_matches_the_original() {
    const ROUTES_AND_STOPS: [(i16, i16); 3] = [(0, 0), (5, 1), (11, 3)];
    const GOODS: [i16; 10] = [-1, 0, 1, 5, 15, 16, 0x1f, 0x100, i16::MIN, i16::MAX];

    let mut patterned_game = Game::blank();
    for (index, route) in patterned_game.routes.iter_mut().enumerate() {
        for (offset, byte) in route.0.iter_mut().enumerate() {
            *byte = pattern_byte(
                index * ROUTE_RECORD_BYTES + offset,
                ORDERED_ROUTE_PATTERN_SALT,
            );
        }
    }
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (route, stop) in ROUTES_AND_STOPS {
        for order in -8..=18 {
            for goods in GOODS {
                extend_with_i16s(&mut oracle_input, &[route, stop, order, goods]);
                let mut game = patterned_game.clone();
                set_dest(&mut game, route);
                set_route(&mut game, stop);
                set_order(&mut game, order, goods);
                ported_results.extend(game.routes.iter().flat_map(|route| route.0));
            }
        }
    }
    assert_matches_original("set_order", &oracle_input, &ported_results);
}

/// Each of the first units as the one the player is giving orders to.
///
/// Left out: "no unit", whose record the port refuses to write before the table.
#[test]
fn orders_sentry_matches_the_original() {
    let mut patterned_game = Game::blank();
    for (index, unit) in patterned_game.units.records[..SENTRY_UNIT_COUNT]
        .iter_mut()
        .enumerate()
    {
        for (offset, byte) in unit.0.iter_mut().enumerate() {
            *byte = pattern_byte(index * UNIT_RECORD_BYTES + offset, SENTRY_UNIT_PATTERN_SALT);
        }
    }
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for selected_unit in 0..SENTRY_UNIT_COUNT as i16 {
        extend_with_i16s(&mut oracle_input, &[selected_unit]);
        let mut game = patterned_game.clone();
        set_header_i16(&mut game, HEADER_SELECTED_UNIT_OFFSET, selected_unit);
        orders_sentry(&mut game);
        let reported_units = &game.units.records[..SENTRY_UNIT_COUNT];
        ported_results.extend(reported_units.iter().flat_map(|unit| unit.0));
    }
    assert_matches_original("orders_sentry", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "orders_sentry")]
fn no_unit_is_not_put_on_sentry_duty() {
    let mut game = Game::blank();
    set_header_i16(&mut game, HEADER_SELECTED_UNIT_OFFSET, -1);
    orders_sentry(&mut game);
}

/// Every speciality, numbers around them and one whose low byte is a criminal's, before and
/// after independence is declared and with every other flag of the game set.
#[test]
fn next_improve_matches_the_original() {
    const HEADER_GAME_FLAGS_OFFSET: usize = 2;
    const GAME_FLAGS: [i16; 4] = [0, 1, 0x7ffe, -1];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for game_flags in GAME_FLAGS {
        let mut game = Game::blank();
        set_header_i16(&mut game, HEADER_GAME_FLAGS_OFFSET, game_flags);
        for specialty in (-1..=30).chain([0x100 + 26]) {
            extend_with_i16s(&mut oracle_input, &[game_flags, specialty]);
            extend_with_i16s(&mut ported_results, &[next_improve(&game, specialty)]);
        }
    }
    assert_matches_original("next_improve", &oracle_input, &ported_results);
}

#[test]
fn purchase_available_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for kind in (-1..=25).chain([i16::MIN, i16::MAX]) {
        extend_with_i16s(&mut oracle_input, &[kind]);
        extend_with_i16s(&mut ported_results, &[i16::from(purchase_available(kind))]);
    }
    assert_matches_original("purchase_available", &oracle_input, &ported_results);
}

/// States with the lowest bit set and clear, negative and not, with taps of each sign. The
/// original is handed the place the state is kept and leaves it as it was.
#[test]
fn crc_matches_the_original() {
    const NUMBERS: [i16; 10] = [i16::MIN, -19_456, -2, -1, 0, 1, 2, 3, 0x4000, i16::MAX];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for state in NUMBERS {
        for taps in NUMBERS {
            extend_with_i16s(&mut oracle_input, &[state, taps]);
            extend_with_i16s(&mut ported_results, &[crc(state, taps), state]);
        }
    }
    assert_matches_original("crc", &oracle_input, &ported_results);
}

/// Each European power as the current one, with the mark alone, without it, among every
/// other flag and with none.
#[test]
fn assess_upkeep_matches_the_original() {
    const UPKEEP_NATION_PATTERN_SALT: usize = 173;
    const NATION_RECORD_BYTES: usize = 316;
    const NATION_FLAGS_OFFSET: usize = 0;
    const FLAG_BYTES: [u8; 5] = [0x00, 0x10, 0xff, 0xef, 0x31];

    let mut patterned_game = Game::blank();
    for (index, nation) in patterned_game.nations.iter_mut().enumerate() {
        for (offset, byte) in nation.0.iter_mut().enumerate() {
            *byte = pattern_byte(
                index * NATION_RECORD_BYTES + offset,
                UPKEEP_NATION_PATTERN_SALT,
            );
        }
    }
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for nation in 0..patterned_game.nations.len() {
        for flags in FLAG_BYTES {
            extend_with_i16s(&mut oracle_input, &[nation as i16, i16::from(flags)]);
            let mut game = patterned_game.clone();
            game.nations[nation].0[NATION_FLAGS_OFFSET] = flags;
            set_europe(&mut game, nation as i16);
            assess_upkeep(&mut game);
            ported_results.extend(game.nations.iter().flat_map(|nation| nation.0));
        }
    }
    assert_matches_original("assess_upkeep", &oracle_input, &ported_results);
}

/// Squares that are the same, apart along a column, along a row and along both, each way
/// round.
///
/// Left out: squares so far apart that the difference of their columns or rows does not
/// fit sixteen bits, where the original's wider numbers would not wrap as the game's did.
#[test]
fn chebyshev_distance_xy_matches_the_original() {
    const COORDINATES: [i16; 9] = [-16_000, -300, -1, 0, 1, 5, 57, 255, 16_000];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for x in COORDINATES {
        for y in COORDINATES {
            for other_x in COORDINATES {
                for other_y in COORDINATES {
                    extend_with_i16s(&mut oracle_input, &[x, y, other_x, other_y]);
                    let distance = chebyshev_distance_xy(x, y, other_x, other_y);
                    extend_with_i16s(&mut ported_results, &[distance]);
                }
            }
        }
    }
    assert_matches_original("chebyshev_distance_xy", &oracle_input, &ported_results);
}

/// Places before, inside, at the end of and past lists of no, one and several entries, and
/// lists of a negative number of entries.
///
/// Left out: a list of the least number sixteen bits hold, where the original's wider
/// numbers would not wrap as the game's did.
#[test]
fn wrap_index_matches_the_original() {
    const PLACES: [i16; 11] = [i16::MIN, -2, -1, 0, 1, 2, 4, 5, 6, 300, i16::MAX];
    const COUNTS: [i16; 9] = [-32_767, -5, -1, 0, 1, 2, 5, 300, i16::MAX];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for place in PLACES {
        for count in COUNTS {
            extend_with_i16s(&mut oracle_input, &[place, count]);
            extend_with_i16s(&mut ported_results, &[wrap_index(place, count)]);
        }
    }
    assert_matches_original("wrap_index", &oracle_input, &ported_results);
}

/// Every terrain byte and numbers around them, which only their low five bits tell apart.
#[test]
fn terrain_tile_index_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for terrain in (-33..=300).chain([i16::MIN, i16::MAX]) {
        extend_with_i16s(&mut oracle_input, &[terrain]);
        let tile = i16::from(terrain_tile_index(terrain));
        extend_with_i16s(&mut ported_results, &[tile]);
    }
    assert_matches_original("terrain_tile_index", &oracle_input, &ported_results);
}

/// Every goods number, numbers around them, and the least and greatest numbers that stay
/// inside sixteen bits when moved down.
#[test]
fn fold_goods_index_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for goods in (-3..=40).chain([i16::MIN, i16::MAX]) {
        extend_with_i16s(&mut oracle_input, &[goods]);
        extend_with_i16s(&mut ported_results, &[fold_goods_index(goods)]);
    }
    assert_matches_original("fold_goods_index", &oracle_input, &ported_results);
}

const COLONY_LIST_ENTRIES: usize = 32;
const COLONY_JOBS_OFFSET: usize = 32;
const COLONY_SPECIALTIES_OFFSET: usize = 64;
const COLONY_TEACHING_PROGRESS_OFFSET: usize = 96;

/// The same colonies, with people who all do the job they are specialists in, the jobs a
/// speciality counts for and those past them; people of whom some do another job; and
/// people who are all plain colonists or just short of it.
#[test]
fn experts_at_work_matches_the_original() {
    type List = [u8; COLONY_LIST_ENTRIES];

    let all_at_their_job: (List, List) = (
        std::array::from_fn(|entry| (entry % 24) as u8),
        std::array::from_fn(|entry| (entry % 24) as u8),
    );
    let some_at_another_job: (List, List) = (
        std::array::from_fn(|entry| (entry % 20) as u8),
        std::array::from_fn(|entry| ((entry + usize::from(entry % 3 != 0)) % 20) as u8),
    );
    let around_plain_colonist: (List, List) = (
        std::array::from_fn(|entry| 18 + (entry % 2) as u8),
        std::array::from_fn(|entry| 18 + (entry % 4 / 2) as u8),
    );

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for population in POPULATIONS {
        for (jobs, specialties) in [all_at_their_job, some_at_another_job, around_plain_colonist] {
            extend_with_i16s(&mut oracle_input, &[i16::from(population)]);
            oracle_input.extend(jobs);
            oracle_input.extend(specialties);
            let mut game = game_with_patterned_colony(population);
            game.colonies[0].0[COLONY_JOBS_OFFSET..][..COLONY_LIST_ENTRIES].copy_from_slice(&jobs);
            game.colonies[0].0[COLONY_SPECIALTIES_OFFSET..][..COLONY_LIST_ENTRIES]
                .copy_from_slice(&specialties);
            extend_with_i16s(&mut ported_results, &[experts_at_work(&game)]);
        }
    }
    assert_matches_original("experts_at_work", &oracle_input, &ported_results);
}

/// The same colonies, whose colonists have got every distance there is, in turn, towards a
/// speciality; asked about each colonist, one before the first and some past the last.
#[test]
fn spec_nibble_tier_matches_the_original() {
    const PROGRESS_BYTES: usize = 16;

    let progress: [u8; PROGRESS_BYTES] = std::array::from_fn(|byte| {
        let even_colonists = (2 * byte % 16) as u8;
        let odd_colonists = ((2 * byte + 1) % 16) as u8;
        odd_colonists << 4 | even_colonists
    });
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for population in POPULATIONS {
        let mut game = game_with_patterned_colony(population);
        game.colonies[0].0[COLONY_TEACHING_PROGRESS_OFFSET..][..PROGRESS_BYTES]
            .copy_from_slice(&progress);
        for colonist in -1..=34 {
            extend_with_i16s(&mut oracle_input, &[i16::from(population), colonist]);
            oracle_input.extend(progress);
            extend_with_i16s(&mut ported_results, &[spec_nibble_tier(&game, colonist)]);
        }
    }
    assert_matches_original("spec_nibble_tier", &oracle_input, &ported_results);
}

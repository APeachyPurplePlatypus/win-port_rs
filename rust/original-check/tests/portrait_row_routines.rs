//! The colony screen's row of portraits is read as in the original.
//!
//! Every position along each row is asked about, from before the first portrait to past
//! the last. Every number the routine works out for these rows fits 16 bits.

use colonization_rules::colony::{JOBS_OFFSET, POPULATION_OFFSET, SPECIALTIES_OFFSET};
use colonization_rules::game::Game;
use colonization_rules::icon::get_icon;
use colonization_rules::portrait_row::which_colonist;
use colonization_rules::unit::{UnitKind, SPECIALTY_OFFSET};
use original_check::assert_matches_original;

/// Matches `oracle/groups/portrait_row.c`.
const PEOPLE_INSIDE: usize = 8;
const UNITS_ON_SQUARE: usize = 4;
const COLONIST_JOB: u8 = 19;
const NO_UNIT: i16 = -1;

/// A colonist's job inside; with no speciality, a job past the colonist's shows the
/// picture drawn at half its width.
const COLONIST: u8 = 0;
const HALF_WIDTH_JOB: u8 = 36;
/// A job whose picture lies past the last one.
const JOB_PAST_THE_PICTURES: u8 = 78;

const FIRST_POSITION: i16 = -4;
const LAST_POSITION: i16 = 400;

/// One row of portraits: the colony's people and the colonists on its square, and how wide
/// each one's picture is drawn.
struct PortraitRow {
    population: i8,
    square_colonists: i16,
    gap: i8,
    jobs_inside: [u8; PEOPLE_INSIDE],
    widths: &'static [i16],
}

impl PortraitRow {
    /// Each person inside and on the square has a picture of its own: those inside by
    /// speciality 0 to 7, those on the square by speciality 9 to 12.
    fn specialty_inside(person: usize) -> u8 {
        person as u8
    }

    fn square_specialty(unit_index: usize) -> i8 {
        9 + unit_index as i8
    }

    fn unit_below(unit_index: usize) -> i16 {
        if unit_index + 1 == UNITS_ON_SQUARE {
            NO_UNIT
        } else {
            unit_index as i16 + 1
        }
    }

    fn game(&self) -> Game {
        let mut game = Game::blank();
        game.current.colony_record = 0;
        let colony = &mut game.colonies[0];
        colony.0[POPULATION_OFFSET] = self.population as u8;
        for person in 0..PEOPLE_INSIDE {
            colony.0[JOBS_OFFSET + person] = self.jobs_inside[person];
            colony.0[SPECIALTIES_OFFSET + person] = Self::specialty_inside(person);
        }
        game.colony_square_first_unit = 0;
        let units_on_square = game.units.records.iter_mut().take(UNITS_ON_SQUARE);
        for (unit_index, unit) in units_on_square.enumerate() {
            unit.set_unit_below(Self::unit_below(unit_index));
            unit.set_kind(UnitKind(0));
            unit.0[SPECIALTY_OFFSET] = Self::square_specialty(unit_index) as u8;
        }
        game.unit_type_jobs[0].0[0] = COLONIST_JOB;
        game.colony_square_colonists = self.square_colonists;
        game.portrait_gap = self.gap;
        let mut pictures_used = Vec::new();
        for (person, width) in self.widths.iter().enumerate() {
            let picture = get_icon(&game, person as i16);
            assert!(
                !pictures_used.contains(&picture),
                "two people of the row share picture {picture}"
            );
            pictures_used.push(picture);
            game.icon_sprites[picture as usize].area.right = *width;
        }
        game
    }

    fn oracle_input(&self, game: &Game, across: i16) -> Vec<u8> {
        let mut input = Vec::new();
        let numbers = [
            i16::from(self.population),
            self.square_colonists,
            i16::from(self.gap),
            across,
        ];
        input.extend(numbers.iter().flat_map(|number| number.to_le_bytes()));
        input.extend(self.jobs_inside);
        input.extend((0..PEOPLE_INSIDE).map(Self::specialty_inside));
        input.extend((0..UNITS_ON_SQUARE).map(|unit| Self::square_specialty(unit) as u8));
        let right_edges = game.icon_sprites.iter().map(|sprite| sprite.area.right);
        input.extend(right_edges.flat_map(i16::to_le_bytes));
        input
    }
}

const ALL_COLONISTS: [u8; PEOPLE_INSIDE] = [COLONIST; PEOPLE_INSIDE];
const SECOND_AT_HALF_WIDTH: [u8; PEOPLE_INSIDE] = {
    let mut jobs = ALL_COLONISTS;
    jobs[1] = HALF_WIDTH_JOB;
    jobs
};

/// Rows of usual widths; with the picture drawn at half width, odd and below nought; with
/// steps below the narrowest, of exactly the narrowest and of none, and with room owed that
/// later portraits pay back in part and in full; with nobody inside, nobody on the square,
/// a full colony, no people at all, fewer than none, and fewer than none inside.
fn rows() -> Vec<PortraitRow> {
    vec![
        PortraitRow {
            population: 3,
            square_colonists: 2,
            gap: 2,
            jobs_inside: ALL_COLONISTS,
            widths: &[10, 12, 9, 11, 10],
        },
        PortraitRow {
            population: 3,
            square_colonists: 1,
            gap: 1,
            jobs_inside: SECOND_AT_HALF_WIDTH,
            widths: &[10, 21, 9, 8],
        },
        PortraitRow {
            population: 2,
            square_colonists: 2,
            gap: 0,
            jobs_inside: SECOND_AT_HALF_WIDTH,
            widths: &[6, -3, 7, 9],
        },
        PortraitRow {
            population: 3,
            square_colonists: 2,
            gap: -12,
            jobs_inside: ALL_COLONISTS,
            widths: &[10, 5, 20, 30, 3],
        },
        PortraitRow {
            population: 4,
            square_colonists: 3,
            gap: -2,
            jobs_inside: ALL_COLONISTS,
            widths: &[3, 2, 7, 1, 2, 4, 30],
        },
        PortraitRow {
            population: 0,
            square_colonists: 4,
            gap: 3,
            jobs_inside: ALL_COLONISTS,
            widths: &[15, 16, 17, 18],
        },
        PortraitRow {
            population: 8,
            square_colonists: 0,
            gap: 1,
            jobs_inside: SECOND_AT_HALF_WIDTH,
            widths: &[20, 30, 25, 24, 23, 22, 21, 26],
        },
        PortraitRow {
            population: 1,
            square_colonists: 0,
            gap: 127,
            jobs_inside: ALL_COLONISTS,
            widths: &[10],
        },
        PortraitRow {
            population: 2,
            square_colonists: 1,
            gap: -128,
            jobs_inside: ALL_COLONISTS,
            widths: &[130, 140, 200],
        },
        PortraitRow {
            population: 0,
            square_colonists: 0,
            gap: 2,
            jobs_inside: ALL_COLONISTS,
            widths: &[],
        },
        PortraitRow {
            population: 0,
            square_colonists: -2,
            gap: 2,
            jobs_inside: ALL_COLONISTS,
            widths: &[],
        },
        PortraitRow {
            population: -1,
            square_colonists: 3,
            gap: 2,
            jobs_inside: ALL_COLONISTS,
            widths: &[],
        },
    ]
}

#[test]
fn which_colonist_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for row in rows() {
        let game = row.game();
        for across in FIRST_POSITION..=LAST_POSITION {
            oracle_input.extend(row.oracle_input(&game, across));
            ported_results.extend(which_colonist(&game, across).to_le_bytes());
        }
    }
    assert_matches_original("WhichColonist", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "WhichColonist reads the width of picture 132")]
fn a_picture_past_the_last_is_refused() {
    let mut jobs_inside = ALL_COLONISTS;
    jobs_inside[0] = JOB_PAST_THE_PICTURES;
    let row = PortraitRow {
        population: 1,
        square_colonists: 0,
        gap: 0,
        jobs_inside,
        widths: &[],
    };
    which_colonist(&row.game(), LAST_POSITION);
}

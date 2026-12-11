//! Making a colour table and letting go of one.

use crate::host::Drawing;
use crate::random::RandomGenerator;
use crate::window_ref::ColorTable;

/// What a seed of the table may never be.
const NO_SEED: i16 = 0;
/// The bits of a random number that a seed keeps.
const SEED_BITS: i16 = 0x7fff;

/// The original's `CTable::CTable`: a table of the system's colours with a palette of its
/// own, seeded from the game's random numbers.
pub fn ctable_ctor(random: &mut RandomGenerator, host: &mut impl Drawing) -> ColorTable {
    let mut table = ColorTable {
        palette: host.make_palette(),
        seed: NO_SEED,
    };
    ctable_reseed(&mut table, random);
    table
}

/// The original's `CTable_Reseed`: gives the table a new seed, drawing random numbers until
/// one is not nought.
pub fn ctable_reseed(table: &mut ColorTable, random: &mut RandomGenerator) {
    table.seed = NO_SEED;
    while table.seed == NO_SEED {
        table.seed = random.next_value() & SEED_BITS;
    }
}

/// The original's `CTable::~CTable`: lets go of the table's palette.
///
/// The original also lets go of the blocks of memory a table keeps colours in; no table the
/// port makes keeps any yet.
pub fn ctable_dtor(host: &mut impl Drawing, table: &ColorTable) {
    host.delete_palette(table.palette);
}

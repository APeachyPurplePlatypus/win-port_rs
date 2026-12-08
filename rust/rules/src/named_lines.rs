//! Adding the name of something in the game to a line of text.

use crate::colonist::{self, any_spec, job_index, Specialty};
use crate::game::Game;
use crate::message_arguments::set_name_slot_1050_8e3a;
use crate::nation::EUROPEAN_NATION_COUNT;
use crate::record::{field_position, table_i16};
use crate::terrain::{self, TerrainFacts};
use crate::text::{append_text, say_number, say_string, space_string, strings, terminated_text};
use crate::unit::{Specialty as UnitSpecialty, UnitKind};
use crate::unit_table::UNIT_TABLE_CAPACITY;

const MISC_EXPERT: usize = 4;
const MISC_THE: usize = 36;
const MISC_LAKE: usize = 40;
const MISC_VETERAN: usize = 65;
const FEATURE_FOREST: usize = 0;
const FOUNDING_FREEDOM: usize = 5;

const FIRST_FORESTED_TERRAIN: i16 = 8;
const TERRAIN_AFTER_THE_FORESTED: i16 = 0x18;

/// The original's `say_terrain`: adds the name of a kind of terrain to the line, with
/// "forest" after the name of a forested kind. A negative kind is a lake.
pub fn say_terrain(line: &mut [u8], game: &Game, terrain_kind: i16) {
    const ROUTINE: &str = "say_terrain";

    let name = if terrain_kind >= 0 {
        let position = field_position::<TerrainFacts>(terrain_kind, terrain::NAME_OFFSET);
        table_i16(&game.terrain_facts, position, ROUTINE)
    } else {
        game.misc_words[MISC_LAKE]
    };
    say_string(line, &game.text_pool, name);
    if (FIRST_FORESTED_TERRAIN..TERRAIN_AFTER_THE_FORESTED).contains(&terrain_kind) {
        space_string(line);
        say_string(line, &game.text_pool, game.feature_words[FEATURE_FOREST]);
    }
}

/// The power whose country's name takes "the" before it.
const NATION_NAMED_WITH_THE: i16 = 3;
const HIGHEST_PLAIN_CHARACTER: u8 = 0x7f;

/// The original's `say_country`: adds the name of a European power's country to the line,
/// with "The" before the fourth power's. When `capital_kept` is 0 the "The" is to become
/// "the".
///
/// Panics for a nation that is no European power, whose name the original would read from
/// beside the table, and for a line that starts with a character above 0x7f when a letter
/// is to be made small: what the 1995 runtime library makes of one is not known.
pub fn say_country(game: &Game, nation: i16, capital_kept: i16, line: &mut [u8]) {
    if nation == NATION_NAMED_WITH_THE {
        say_string(line, &game.text_pool, game.misc_words[MISC_THE]);
        space_string(line);
        if capital_kept == 0 {
            // The letter made small is the first of the line. The game's one caller passes
            // an empty line, where that is the first letter of the "The" just added.
            assert!(
                line[0] <= HIGHEST_PLAIN_CHARACTER,
                "say_country makes character {:#04x} small, which the library may not know",
                line[0]
            );
            line[0] = line[0].to_ascii_lowercase();
        }
    }
    assert!(
        (0..i16::from(EUROPEAN_NATION_COUNT)).contains(&nation),
        "say_country reads the name of nation {nation} in a table that holds \
         {EUROPEAN_NATION_COUNT}"
    );
    say_string(line, &game.text_pool, game.nation_names[nation as usize]);
}

const NO_TEXT: i16 = -1;

/// The original's `say_special`: adds what a unit's colonist is trained as to the line, or
/// nothing. A unit that is not plain colonists, with someone untrained, says nothing unless
/// `untrained_named` is not 0. Soldiers and dragoons with a trained soldier are "veteran";
/// scouts with a trained scout and missionaries with a trained missionary are "expert".
///
/// Panics for a unit outside the unit table.
pub fn say_special(line: &mut [u8], game: &Game, unit_index: i16, untrained_named: i16) {
    const ROUTINE: &str = "say_special";

    assert!(
        (0..UNIT_TABLE_CAPACITY as i32).contains(&i32::from(unit_index)),
        "{ROUTINE} reads unit {unit_index} of a table that holds {UNIT_TABLE_CAPACITY}"
    );
    let unit = &game.units.records[unit_index as usize];
    let kind = unit.kind();
    let specialty = job_index(i16::from(unit.specialty().0));

    let position = field_position::<Specialty>(specialty, colonist::NAME_OFFSET);
    let mut name = table_i16(&game.specialties, position, ROUTINE);
    if kind != UnitKind::COLONISTS && untrained_named == 0 && !any_spec(specialty) {
        name = NO_TEXT;
    }
    let is_armed = kind == UnitKind::SOLDIERS || kind == UnitKind::DRAGOONS;
    if is_armed && specialty == i16::from(UnitSpecialty::SOLDIER.0) {
        name = game.misc_words[MISC_VETERAN];
    }
    let is_scout_scouting =
        kind == UnitKind::SCOUTS && specialty == i16::from(UnitSpecialty::SCOUT.0);
    let is_missionary_preaching =
        kind == UnitKind::MISSIONARIES && specialty == i16::from(UnitSpecialty::MISSIONARY.0);
    if is_scout_scouting || is_missionary_preaching {
        name = game.misc_words[MISC_EXPERT];
    }
    if name >= 0 {
        say_string(line, &game.text_pool, name);
    }
}

/// The founding fathers are numbered after this many other things the same list holds.
const THINGS_LISTED_BEFORE_THE_FATHERS: i16 = 24;

/// The original's `freedom_name`: writes a line of its own, the fathers' screen's word and a
/// number counted from where the fathers start in their list.
pub fn freedom_name(game: &Game, listed_number: i16, line: &mut [u8]) {
    line[0] = 0;
    say_string(line, &game.text_pool, game.founding_words[FOUNDING_FREEDOM]);
    space_string(line);
    say_number(
        line,
        listed_number.wrapping_sub(THINGS_LISTED_BEFORE_THE_FATHERS),
    );
}

/// The original builds the country's name in a buffer of this many bytes.
const COUNTRY_LINE_BYTES: usize = 0x50;

/// The original's `popup_country`: puts a nation's country, as [`say_country`] names it,
/// into a name slot.
pub fn popup_country(game: &mut Game, slot: i16, capital_kept: i16, nation: i16) {
    let mut line = [0; COUNTRY_LINE_BYTES];
    say_country(game, nation, capital_kept, &mut line);
    let name = terminated_text(&line, 0, "popup_country");
    set_name_slot_1050_8e3a(&mut game.message_arguments, slot, name);
}

/// How many bytes the original keeps for the name the encyclopedia shows.
pub const DISPLAY_NAME_BYTES: usize = 80;

/// An entry of the encyclopedia: the stored text of its name, which list it is in, and
/// its place in that list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PediaEntry {
    pub name: i16,
    pub category: i16,
    pub index: i16,
}

const PEDIA_TERRAIN_CATEGORY: i16 = 2;
const PEDIA_TERRAIN_AFTER_THE_FORESTED: i16 = 0x10;

fn is_forested_terrain_entry(entry: &PediaEntry) -> bool {
    entry.category == PEDIA_TERRAIN_CATEGORY
        && (FIRST_FORESTED_TERRAIN..PEDIA_TERRAIN_AFTER_THE_FORESTED).contains(&entry.index)
}

/// The original's `PediaWin_PediaName`: writes the name the encyclopedia shows for an
/// entry, with "forest" after the name of a forested kind of terrain, and gives it.
///
/// Panics for a name longer than the original keeps room for.
pub fn pedia_win_pedia_name<'a>(game: &'a mut Game, entry: &PediaEntry) -> &'a [u8] {
    const ROUTINE: &str = "PediaWin_PediaName";

    game.display_name[0] = 0;
    append_text(
        &mut game.display_name,
        strings(&game.text_pool, entry.name),
        ROUTINE,
    );
    if is_forested_terrain_entry(entry) {
        space_string(&mut game.display_name);
        say_string(
            &mut game.display_name,
            &game.text_pool,
            game.feature_words[FEATURE_FOREST],
        );
    }
    terminated_text(&game.display_name, 0, ROUTINE)
}

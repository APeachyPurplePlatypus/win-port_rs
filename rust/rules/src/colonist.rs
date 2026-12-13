//! What a colonist's speciality says about it.

use crate::game::Game;
use crate::record::{field_position, table_i16, Record};

pub const SPECIALTY_RECORD_BYTES: usize = 8;
pub const SPECIALTY_COUNT: usize = 28;

pub const NAME_OFFSET: usize = 0;
pub const EXPERT_NAME_OFFSET: usize = 2;
pub const SCHOOL_OFFSET: usize = 4;
pub const PRICE_OFFSET: usize = 6;

/// What the game's files say of a speciality: its name, and the school that teaches it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Specialty(pub [u8; SPECIALTY_RECORD_BYTES]);

impl Record for Specialty {
    const BYTE_COUNT: usize = SPECIALTY_RECORD_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl Specialty {
    pub const BLANK: Specialty = Specialty([0; SPECIALTY_RECORD_BYTES]);
}

pub type SpecialtyTable = [Specialty; SPECIALTY_COUNT];

pub const FARMER: i16 = 0;
pub const DISTILLER: i16 = 9;
pub const TOBACCONIST: i16 = 10;
pub const WEAVER: i16 = 11;
pub const FUR_TRADER: i16 = 12;
pub const CARPENTER: i16 = 13;
pub const BLACKSMITH: i16 = 14;
pub const GUNSMITH: i16 = 15;
pub const PREACHER: i16 = 16;
pub const STATESMAN: i16 = 17;
pub const COLONIST: i16 = 19;
const PIONEER: i16 = 20;
pub const SOLDIER: i16 = 21;
pub const SCOUT: i16 = 22;
pub const DRAGOON: i16 = 23;
pub const MISSIONARY: i16 = 24;
pub const INDENTURED_SERVANT: i16 = 25;
pub const CRIMINAL: i16 = 26;
pub const CONVERT: i16 = 27;
/// A second number for a plain colonist, given to some recruits on the docks.
pub const COLONIST_FROM_DOCKS: i16 = 28;

/// The original's `any_spec`: whether a speciality is a trained one, which a plain colonist,
/// an indentured servant, a criminal and a convert are not.
pub fn any_spec(specialty: i16) -> bool {
    !matches!(
        specialty,
        COLONIST | COLONIST_FROM_DOCKS | INDENTURED_SERVANT | CRIMINAL | CONVERT
    )
}

const PIONEER_ICON: i16 = 0x3b;
const SOLDIER_ICON: i16 = 0x3c;
const SCOUT_ICON: i16 = 0x3d;
const MISSIONARY_ICON: i16 = 0x3e;
const INDENTURED_SERVANT_ICON: i16 = 0x6b;
const CRIMINAL_ICON: i16 = 0x6c;
const CONVERT_ICON: i16 = 0x43;
const COLONIST_ICON: i16 = 0x65;
/// The other specialities' icons follow one another from this number.
const FIRST_ICON_IN_SPECIALTY_ORDER: i16 = 0x52;

/// The original's `ColonistIcon`: the number of the picture that shows a speciality.
pub fn colonist_icon(specialty: i16) -> i16 {
    match specialty {
        PIONEER => PIONEER_ICON,
        SOLDIER => SOLDIER_ICON,
        SCOUT => SCOUT_ICON,
        MISSIONARY => MISSIONARY_ICON,
        INDENTURED_SERVANT => INDENTURED_SERVANT_ICON,
        CRIMINAL => CRIMINAL_ICON,
        CONVERT => CONVERT_ICON,
        COLONIST | COLONIST_FROM_DOCKS => COLONIST_ICON,
        _ => specialty.wrapping_add(FIRST_ICON_IN_SPECIALTY_ORDER),
    }
}

/// The original's `job_index`: a speciality with the docks' second number for a plain
/// colonist turned into the usual one.
pub fn job_index(specialty: i16) -> i16 {
    if specialty == COLONIST_FROM_DOCKS {
        COLONIST
    } else {
        specialty
    }
}

/// The original's `job_name`: the text number of a speciality's name.
pub fn job_name(game: &Game, specialty: i16) -> i16 {
    let position = field_position::<Specialty>(job_index(specialty), NAME_OFFSET);
    table_i16(&game.specialties, position, "job_name")
}

/// The original's `job_desc`: the text number of the name an expert in a speciality goes by.
pub fn job_desc(game: &Game, specialty: i16) -> i16 {
    let position = field_position::<Specialty>(job_index(specialty), EXPERT_NAME_OFFSET);
    table_i16(&game.specialties, position, "job_desc")
}

/// The original's `next_improve`: the speciality a person is raised to: a criminal becomes
/// a servant, a servant a colonist, a convert stays one, and anyone else becomes a soldier,
/// or -1 for a soldier once independence is declared.
pub fn next_improve(game: &Game, specialty: i16) -> i16 {
    const NOTHING_HIGHER: i16 = -1;

    match specialty {
        CRIMINAL => INDENTURED_SERVANT,
        INDENTURED_SERVANT => COLONIST_FROM_DOCKS,
        CONVERT => CONVERT,
        SOLDIER if game.header.is_independence_declared() => NOTHING_HIGHER,
        _ => SOLDIER,
    }
}

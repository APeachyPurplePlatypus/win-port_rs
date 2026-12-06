//! Who plays a nation, and which nations are European powers.

/// Nations numbered below this are the four European powers; the rest are native tribes.
pub const EUROPEAN_NATION_COUNT: u8 = 4;

/// The byte the game keeps per European power to say who is playing it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NationControl(pub i8);

impl NationControl {
    pub const HUMAN: NationControl = NationControl(0);
    pub const COMPUTER: NationControl = NationControl(1);
    pub const DEFEATED: NationControl = NationControl(2);
}

pub type EuropeanControls = [NationControl; EUROPEAN_NATION_COUNT as usize];

pub fn is_played_by_human(nation: u8, controls: &EuropeanControls) -> bool {
    nation < EUROPEAN_NATION_COUNT && controls[nation as usize] == NationControl::HUMAN
}

//! The temper of each European power's leader, which the computer player consults.

/// One leader's traits, as the original keeps them: a signed byte each and a byte unused.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LeaderTraits(pub [u8; LEADER_TRAITS_BYTES]);

pub const LEADER_TRAITS_BYTES: usize = 4;
const AGGRESSION_OFFSET: usize = 0;
const EXPANSION_OFFSET: usize = 1;
const RESTRAINT_OFFSET: usize = 2;
/// The three traits the game's files give, in the order the files list them.
pub const LOADED_TRAIT_OFFSETS: [usize; 3] = [0, 1, 2];

impl AsMut<[u8]> for LeaderTraits {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl LeaderTraits {
    /// How readily the leader goes to war.
    pub fn aggression(&self) -> i8 {
        self.0[AGGRESSION_OFFSET] as i8
    }

    /// How eagerly the leader founds colonies.
    pub fn expansion(&self) -> i8 {
        self.0[EXPANSION_OFFSET] as i8
    }

    /// How few armed units the leader keeps in a colony.
    pub fn restraint(&self) -> i8 {
        self.0[RESTRAINT_OFFSET] as i8
    }
}

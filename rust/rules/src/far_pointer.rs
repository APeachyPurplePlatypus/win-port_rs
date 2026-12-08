//! Where the original keeps something the rules never look inside.

/// The 32 bits of a far pointer, nought for none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FarPointer(pub u32);

impl FarPointer {
    pub const NONE: FarPointer = FarPointer(0);
}

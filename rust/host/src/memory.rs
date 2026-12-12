//! The memory the system lends the drawing library: blocks of bytes, each found by the far
//! pointer the system gave for it.

use colonization_rules::far_pointer::FarPointer;

use crate::blitters::CopyBitmaps;

/// A far pointer holds a block's number in its upper half, as a selector does, and a place
/// within the block in its lower half; a block's own pointer has its place nought. Number
/// nought is no block. A block's number is also the handle the system gives for it. A block
/// of more than 64 kilobytes has a number for each 64 kilobytes of it, one after another, as
/// the tiled selectors of the original's system have.
const BLOCK_NUMBER_SHIFT: u32 = 16;
const PLACE_MASK: u32 = 0xffff;
const TILE_BYTES: usize = 0x1_0000;
const MOST_BLOCKS: usize = 0xffff;

#[derive(Debug, Default)]
pub struct Memory {
    slots: Vec<Slot>,
    free_slots: Vec<usize>,
}

/// What a block number stands for.
#[derive(Debug, Default)]
enum Slot {
    #[default]
    Free,
    /// The first 64 kilobytes of a block, and the block's bytes.
    Block(Vec<u8>),
    /// A later 64 kilobytes of the block whose first number is in `first_slot`.
    LaterTile { first_slot: usize },
}

/// Where a far pointer points: into the block of a slot, so many bytes from its start.
struct Found {
    slot: usize,
    tile: usize,
    offset: usize,
}

impl Memory {
    /// Lends a block of `byte_count` bytes, all nought, and gives its far pointer.
    pub fn allocate(&mut self, byte_count: usize) -> FarPointer {
        let tile_count = byte_count.div_ceil(TILE_BYTES).max(1);
        let block = Slot::Block(vec![0; byte_count]);
        let reused = (tile_count == 1).then(|| self.free_slots.pop()).flatten();
        let slot = match reused {
            Some(slot) => {
                self.slots[slot] = block;
                slot
            }
            None => {
                let first_slot = self.slots.len();
                self.slots.push(block);
                self.slots
                    .extend((1..tile_count).map(|_| Slot::LaterTile { first_slot }));
                first_slot
            }
        };
        assert!(
            self.slots.len() <= MOST_BLOCKS,
            "the system has lent all its blocks"
        );
        pointer_to(slot, 0)
    }

    /// Takes back a block that `allocate` lent.
    pub fn free(&mut self, block: FarPointer, routine: &str) {
        let slot = self.slot_of_block(block, routine, "frees");
        let mut later_slot = slot + 1;
        while matches!(self.slots.get(later_slot), Some(Slot::LaterTile { first_slot }) if *first_slot == slot)
        {
            self.slots[later_slot] = Slot::Free;
            self.free_slots.push(later_slot);
            later_slot += 1;
        }
        self.slots[slot] = Slot::Free;
        self.free_slots.push(slot);
    }

    /// How many blocks the system has lent and not taken back.
    pub fn lent_block_count(&self) -> usize {
        self.slots
            .iter()
            .filter(|slot| matches!(slot, Slot::Block(_)))
            .count()
    }

    /// Whether a far pointer is that of a block the system has lent and not taken back.
    pub fn is_lent(&self, block: FarPointer) -> bool {
        self.found(block)
            .is_some_and(|found| found.offset == 0 && found.tile == 0)
    }

    /// The bytes of a block from the place a far pointer points at to the block's end.
    pub fn bytes(&self, pointer: FarPointer, routine: &str) -> &[u8] {
        let found = self.found_or_stop(pointer, routine);
        let Slot::Block(block) = &self.slots[found.slot] else {
            unreachable!("a pointer is found in a block only");
        };
        &block[offset_within(block, pointer, found.offset, routine)..]
    }

    /// As [`Memory::bytes`], to write.
    pub fn bytes_mut(&mut self, pointer: FarPointer, routine: &str) -> &mut [u8] {
        let found = self.found_or_stop(pointer, routine);
        let Slot::Block(block) = &mut self.slots[found.slot] else {
            unreachable!("a pointer is found in a block only");
        };
        let offset = offset_within(block, pointer, found.offset, routine);
        &mut block[offset..]
    }

    /// The byte a far pointer points at.
    pub fn byte_at(&self, pointer: FarPointer, routine: &str) -> u8 {
        *self
            .bytes(pointer, routine)
            .first()
            .unwrap_or_else(|| panic!("`{routine}` reads at {pointer:x?}, the end of its block"))
    }

    /// Writes the byte a far pointer points at.
    pub fn set_byte(&mut self, pointer: FarPointer, byte: u8, routine: &str) {
        *self
            .bytes_mut(pointer, routine)
            .first_mut()
            .unwrap_or_else(|| {
                panic!("`{routine}` writes at {pointer:x?}, the end of its block")
            }) = byte;
    }

    /// A far pointer moved by `bytes` as the original's huge pointers move: across the 64
    /// kilobytes of a block to the number of the next or the one before.
    pub fn huge_moved_by(&self, pointer: FarPointer, bytes: i32, routine: &str) -> FarPointer {
        let found = self.found_or_stop(pointer, routine);
        let tile_count = self.tile_count(found.slot);
        let moved = (found.offset as i64) + i64::from(bytes);
        let fits = (0..(tile_count * TILE_BYTES) as i64).contains(&moved);
        assert!(
            fits,
            "`{routine}` moves {pointer:x?} by {bytes} bytes, out of its block"
        );
        let moved = moved as usize;
        pointer_to(found.slot + moved / TILE_BYTES, (moved % TILE_BYTES) as u16)
    }

    /// The blocks a copy reads and writes, which may be one block.
    pub fn copy_bitmaps(
        &mut self,
        from: FarPointer,
        onto: FarPointer,
        routine: &str,
    ) -> CopyBitmaps<'_> {
        let from_slot = self.slot_of_block(from, routine, "copies through");
        let onto_slot = self.slot_of_block(onto, routine, "copies through");
        if from_slot == onto_slot {
            return CopyBitmaps::Same(self.bytes_mut(onto, routine));
        }
        let (lower, upper) = self.slots.split_at_mut(from_slot.max(onto_slot));
        let (from_block, onto_block) = if from_slot < onto_slot {
            (&lower[from_slot], &mut upper[0])
        } else {
            (&upper[0], &mut lower[onto_slot])
        };
        let (Slot::Block(from), Slot::Block(onto)) = (from_block, onto_block) else {
            unreachable!("slot_of_block finds blocks only");
        };
        CopyBitmaps::Apart { from, onto }
    }

    fn slot_of(&self, pointer: FarPointer, routine: &str) -> usize {
        self.found_or_stop(pointer, routine).slot
    }

    /// The slot of a block a far pointer is the block's own pointer of.
    fn slot_of_block(&self, block: FarPointer, routine: &str, what_it_does: &str) -> usize {
        let found = self.found_or_stop(block, routine);
        assert!(
            found.offset == 0 && found.tile == 0,
            "`{routine}` {what_it_does} {block:x?}, which points inside a block"
        );
        found.slot
    }

    fn found_or_stop(&self, pointer: FarPointer, routine: &str) -> Found {
        self.found(pointer).unwrap_or_else(|| {
            panic!("`{routine}` uses {pointer:x?}, which is no block the system lent")
        })
    }

    /// The lent block a far pointer points into, wherever in it.
    fn found(&self, pointer: FarPointer) -> Option<Found> {
        let number = (pointer.0 >> BLOCK_NUMBER_SHIFT) as usize;
        let slot = number.checked_sub(1)?;
        let place = (pointer.0 & PLACE_MASK) as usize;
        let (first_slot, tile) = match self.slots.get(slot)? {
            Slot::Free => return None,
            Slot::Block(_) => (slot, 0),
            Slot::LaterTile { first_slot } => (*first_slot, slot - first_slot),
        };
        Some(Found {
            slot: first_slot,
            tile,
            offset: tile * TILE_BYTES + place,
        })
    }

    /// How many numbers the block in a slot has.
    fn tile_count(&self, slot: usize) -> usize {
        1 + self.slots[slot + 1..]
            .iter()
            .take_while(
                |later| matches!(later, Slot::LaterTile { first_slot } if *first_slot == slot),
            )
            .count()
    }
}

fn pointer_to(slot: usize, place: u16) -> FarPointer {
    FarPointer((((slot + 1) as u32) << BLOCK_NUMBER_SHIFT) | u32::from(place))
}

/// Where in its block a far pointer points, which may be the block's end.
fn offset_within(block: &[u8], pointer: FarPointer, offset: usize, routine: &str) -> usize {
    assert!(
        offset <= block.len(),
        "`{routine}` uses {pointer:x?}, past the end of a block of {} bytes",
        block.len()
    );
    offset
}

/// A far pointer moved by `bytes` within its block, the place wrapping at 64 kilobytes, as
/// the original's far pointers do.
pub fn moved_by(pointer: FarPointer, bytes: i32) -> FarPointer {
    let place = (pointer.0 as u16).wrapping_add(bytes as u16);
    FarPointer((pointer.0 & !PLACE_MASK) | u32::from(place))
}

/// The original's `MSAllocateHandle`: lends a block of `size` bytes, all nought, and gives
/// its handle.
pub fn msallocate_handle(memory: &mut Memory, size: u32) -> u16 {
    let block = memory.allocate(size as usize);
    (block.0 >> BLOCK_NUMBER_SHIFT) as u16
}

/// The original's `MSHLock`: where the block with a handle is; none for handle nought.
pub fn mshlock(memory: &Memory, handle: u16) -> FarPointer {
    if handle == 0 {
        return FarPointer::NONE;
    }
    let block = block_of_handle(handle);
    memory.slot_of(block, "MSHLock");
    block
}

/// The original's `MSHUnlock`: lets the block with a handle move again, and gives the
/// pointer to it that is left: none. Blocks here never move.
pub fn mshunlock(_handle: u16) -> FarPointer {
    FarPointer::NONE
}

/// The original's `MSDisposeHandle`: takes back the block with a handle, and gives nought.
/// Handle nought is reported, and nothing is taken back.
pub fn msdispose_handle(memory: &mut Memory, handle: u16) -> u16 {
    if handle == 0 {
        report_error_1070_dc82();
        return 0;
    }
    memory.free(block_of_handle(handle), "MSDisposeHandle");
    0
}

/// The original's `report_error_1070_dc82`: an empty routine; the errors reported through
/// it go nowhere.
pub fn report_error_1070_dc82() {}

/// The original's `MSCopyMem`: copies `count` bytes from where one far pointer points to
/// where another does.
pub fn mscopy_mem(memory: &mut Memory, from: FarPointer, onto: FarPointer, count: i32) {
    hmemcpy(memory, onto, from, count, "MSCopyMem");
}

/// The system's `hmemcpy`: copies `count` bytes from where one pointer points to where
/// another does, across a block's 64 kilobytes as huge pointers move.
pub fn hmemcpy(memory: &mut Memory, onto: FarPointer, from: FarPointer, count: i32, routine: &str) {
    let count = usize::try_from(count)
        .unwrap_or_else(|_| panic!("`{routine}` is asked to copy {count} bytes"));
    let copied = memory.bytes(from, routine).get(..count).map(<[u8]>::to_vec);
    let copied = copied.unwrap_or_else(|| {
        panic!("`{routine}` reads {count} bytes from {from:x?}, past the end of its block")
    });
    let destination = memory.bytes_mut(onto, routine);
    let destination = destination.get_mut(..count).unwrap_or_else(|| {
        panic!("`{routine}` writes {count} bytes at {onto:x?}, past the end of its block")
    });
    destination.copy_from_slice(&copied);
}

fn block_of_handle(handle: u16) -> FarPointer {
    FarPointer(u32::from(handle) << BLOCK_NUMBER_SHIFT)
}

/// The original's `MSBlockSize`: how many bytes a block of memory holds.
pub fn msblock_size(memory: &Memory, block: FarPointer) -> i32 {
    memory.bytes(block, "MSBlockSize").len() as i32
}

/// The original's `block_size`: how many bytes a loaded resource holds.
pub fn block_size(memory: &Memory, resource: FarPointer) -> u32 {
    msblock_size(memory, resource) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_given_back_is_lent_again() {
        let mut memory = Memory::default();
        let first = memory.allocate(4);
        memory.free(first, "test");
        assert_eq!(memory.allocate(8), first);
        assert_eq!(memory.bytes(first, "test").len(), 8);
    }

    #[test]
    fn a_block_of_more_than_64_kilobytes_has_a_number_for_each_64_kilobytes() {
        let mut memory = Memory::default();
        let big = memory.allocate(0x1_8000);
        let next = memory.allocate(1);
        assert_eq!(big, FarPointer(0x1_0000));
        assert_eq!(next, FarPointer(0x3_0000));
        memory.bytes_mut(big, "test")[0x1_0002] = 9;
        assert_eq!(memory.bytes(FarPointer(0x2_0002), "test")[0], 9);
        assert_eq!(memory.bytes(FarPointer(0x2_0002), "test").len(), 0x7ffe);
        assert!(!memory.is_lent(FarPointer(0x2_0000)));
    }

    #[test]
    fn a_huge_pointer_moves_across_64_kilobytes_and_a_far_one_wraps_inside_them() {
        let mut memory = Memory::default();
        let big = memory.allocate(0x2_8000);
        let near_the_end = memory.huge_moved_by(big, 0xfff0, "test");
        assert_eq!(
            memory.huge_moved_by(near_the_end, 0x20, "test"),
            FarPointer(0x2_0010)
        );
        assert_eq!(moved_by(near_the_end, 0x20), FarPointer(0x1_0010));
        let in_the_last = memory.huge_moved_by(big, 0x2_0004, "test");
        assert_eq!(in_the_last, FarPointer(0x3_0004));
        assert_eq!(memory.huge_moved_by(in_the_last, -0x2_0004, "test"), big);
    }

    #[test]
    #[should_panic(expected = "`a routine` moves FarPointer(10000) by -1 bytes, out of its block")]
    fn a_huge_pointer_stops_before_its_block() {
        let mut memory = Memory::default();
        let big = memory.allocate(0x1_8000);
        memory.huge_moved_by(big, -1, "a routine");
    }

    #[test]
    fn the_numbers_of_a_big_block_given_back_are_lent_again() {
        let mut memory = Memory::default();
        let big = memory.allocate(0x1_8000);
        memory.free(big, "test");
        assert_eq!(memory.lent_block_count(), 0);
        assert_eq!(memory.allocate(4), big);
        assert_eq!(memory.allocate(4), FarPointer(0x2_0000));
    }

    #[test]
    #[should_panic(expected = "`a routine` uses FarPointer(0), which is no block")]
    fn no_block_is_found_at_nought() {
        Memory::default().bytes(FarPointer::NONE, "a routine");
    }

    #[test]
    fn a_copy_between_two_blocks_reads_one_and_writes_the_other() {
        let mut memory = Memory::default();
        let first = memory.allocate(1);
        let second = memory.allocate(1);
        for (from, onto) in [(first, second), (second, first)] {
            memory.bytes_mut(from, "test")[0] = 7;
            match memory.copy_bitmaps(from, onto, "test") {
                CopyBitmaps::Apart { from, onto } => onto[0] = from[0] + 1,
                CopyBitmaps::Same(_) => panic!("two blocks are apart"),
            }
            assert_eq!(memory.bytes(onto, "test")[0], 8);
        }
    }
}

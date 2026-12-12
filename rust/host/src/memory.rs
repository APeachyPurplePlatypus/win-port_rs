//! The memory the system lends the drawing library: blocks of bytes, each found by the far
//! pointer the system gave for it.

use colonization_rules::far_pointer::FarPointer;

use crate::blitters::CopyBitmaps;

/// A far pointer holds a block's number in its upper half, as a selector does, and a place
/// within the block in its lower half; a block's own pointer has its place nought. Number
/// nought is no block. A block's number is also the handle the system gives for it.
const BLOCK_NUMBER_SHIFT: u32 = 16;
const PLACE_MASK: u32 = 0xffff;
const MOST_BLOCKS: usize = 0xffff;

#[derive(Debug, Default)]
pub struct Memory {
    blocks: Vec<Option<Vec<u8>>>,
    free_slots: Vec<usize>,
}

impl Memory {
    /// Lends a block of `byte_count` bytes, all nought, and gives its far pointer.
    pub fn allocate(&mut self, byte_count: usize) -> FarPointer {
        let block = Some(vec![0; byte_count]);
        let slot = match self.free_slots.pop() {
            Some(slot) => {
                self.blocks[slot] = block;
                slot
            }
            None => {
                self.blocks.push(block);
                self.blocks.len() - 1
            }
        };
        assert!(slot < MOST_BLOCKS, "the system has lent all its blocks");
        FarPointer(((slot + 1) as u32) << BLOCK_NUMBER_SHIFT)
    }

    /// Takes back a block that `allocate` lent.
    pub fn free(&mut self, block: FarPointer, routine: &str) {
        let slot = self.slot_of(block, routine);
        assert!(
            block.0 & PLACE_MASK == 0,
            "`{routine}` frees {block:x?}, which points inside a block"
        );
        self.blocks[slot] = None;
        self.free_slots.push(slot);
    }

    /// How many blocks the system has lent and not taken back.
    pub fn lent_block_count(&self) -> usize {
        self.blocks.iter().filter(|block| block.is_some()).count()
    }

    /// Whether a far pointer is that of a block the system has lent and not taken back.
    pub fn is_lent(&self, block: FarPointer) -> bool {
        block.0 & PLACE_MASK == 0 && self.lent_slot(block).is_some()
    }

    /// The bytes of a block from the place a far pointer points at to the block's end.
    pub fn bytes(&self, pointer: FarPointer, routine: &str) -> &[u8] {
        let slot = self.slot_of(pointer, routine);
        let block = self.blocks[slot]
            .as_deref()
            .expect("slot_of finds lent blocks only");
        &block[place_within(block, pointer, routine)..]
    }

    /// As [`Memory::bytes`], to write.
    pub fn bytes_mut(&mut self, pointer: FarPointer, routine: &str) -> &mut [u8] {
        let slot = self.slot_of(pointer, routine);
        let block = self.blocks[slot]
            .as_deref_mut()
            .expect("slot_of finds lent blocks only");
        let place = place_within(block, pointer, routine);
        &mut block[place..]
    }

    /// The blocks a copy reads and writes, which may be one block.
    pub fn copy_bitmaps(
        &mut self,
        from: FarPointer,
        onto: FarPointer,
        routine: &str,
    ) -> CopyBitmaps<'_> {
        for pointer in [from, onto] {
            assert!(
                pointer.0 & PLACE_MASK == 0,
                "`{routine}` copies through {pointer:x?}, which points inside a block"
            );
        }
        let from_slot = self.slot_of(from, routine);
        let onto_slot = self.slot_of(onto, routine);
        if from_slot == onto_slot {
            return CopyBitmaps::Same(self.bytes_mut(onto, routine));
        }
        let (lower, upper) = self.blocks.split_at_mut(from_slot.max(onto_slot));
        let (from_block, onto_block) = if from_slot < onto_slot {
            (&lower[from_slot], &mut upper[0])
        } else {
            (&upper[0], &mut lower[onto_slot])
        };
        CopyBitmaps::Apart {
            from: from_block
                .as_deref()
                .expect("slot_of finds lent blocks only"),
            onto: onto_block
                .as_deref_mut()
                .expect("slot_of finds lent blocks only"),
        }
    }

    fn slot_of(&self, block: FarPointer, routine: &str) -> usize {
        self.lent_slot(block).unwrap_or_else(|| {
            panic!("`{routine}` uses {block:x?}, which is no block the system lent")
        })
    }

    /// The slot of the lent block a far pointer points into, wherever in it.
    fn lent_slot(&self, pointer: FarPointer) -> Option<usize> {
        let number = (pointer.0 >> BLOCK_NUMBER_SHIFT) as usize;
        let slot = number.checked_sub(1)?;
        self.blocks
            .get(slot)
            .is_some_and(Option::is_some)
            .then_some(slot)
    }
}

/// The place within its block a far pointer points at, which may be the block's end.
fn place_within(block: &[u8], pointer: FarPointer, routine: &str) -> usize {
    let place = (pointer.0 & PLACE_MASK) as usize;
    assert!(
        place <= block.len(),
        "`{routine}` uses {pointer:x?}, past the end of a block of {} bytes",
        block.len()
    );
    place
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
    const ROUTINE: &str = "MSCopyMem";
    let count = usize::try_from(count)
        .unwrap_or_else(|_| panic!("`{ROUTINE}` is asked to copy {count} bytes"));
    let copied = memory.bytes(from, ROUTINE).get(..count).map(<[u8]>::to_vec);
    let copied = copied.unwrap_or_else(|| {
        panic!("`{ROUTINE}` reads {count} bytes from {from:x?}, past the end of its block")
    });
    let destination = memory.bytes_mut(onto, ROUTINE);
    let destination = destination.get_mut(..count).unwrap_or_else(|| {
        panic!("`{ROUTINE}` writes {count} bytes at {onto:x?}, past the end of its block")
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

//! The memory the system lends the drawing library: blocks of bytes, each found by the far
//! pointer the system gave for it.

use colonization_rules::far_pointer::FarPointer;

use crate::blitters::CopyBitmaps;

/// A block's far pointer holds the block's number in its upper half, as a selector does,
/// and nought in its lower half. Number nought is no block.
const BLOCK_NUMBER_SHIFT: u32 = 16;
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
        self.blocks[slot] = None;
        self.free_slots.push(slot);
    }

    /// Whether a far pointer is that of a block the system has lent and not taken back.
    pub fn is_lent(&self, block: FarPointer) -> bool {
        self.lent_slot(block).is_some()
    }

    pub fn bytes(&self, block: FarPointer, routine: &str) -> &[u8] {
        let slot = self.slot_of(block, routine);
        self.blocks[slot]
            .as_deref()
            .expect("slot_of finds lent blocks only")
    }

    pub fn bytes_mut(&mut self, block: FarPointer, routine: &str) -> &mut [u8] {
        let slot = self.slot_of(block, routine);
        self.blocks[slot]
            .as_deref_mut()
            .expect("slot_of finds lent blocks only")
    }

    /// The blocks a copy reads and writes, which may be one block.
    pub fn copy_bitmaps(
        &mut self,
        from: FarPointer,
        onto: FarPointer,
        routine: &str,
    ) -> CopyBitmaps<'_> {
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

    fn lent_slot(&self, block: FarPointer) -> Option<usize> {
        let number = (block.0 >> BLOCK_NUMBER_SHIFT) as usize;
        let slot = number.checked_sub(1)?;
        let is_lent = self.blocks.get(slot).is_some_and(Option::is_some);
        (block.0 & 0xffff == 0 && is_lent).then_some(slot)
    }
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

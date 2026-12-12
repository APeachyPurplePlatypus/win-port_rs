//! The game's own heaps: a block of memory handed out piece by piece from its start.
//!
//! The original asks Windows for the block and locks it to learn where it is. The port
//! holds the block's bytes itself: asking for one always succeeds, and it starts as zeros,
//! which is how the original asks Windows to hand it over.

use crate::far_pointer::FarPointer;

/// What the heap routines answer when nothing went wrong.
const NO_ERROR: i16 = 0;

/// How many bytes a place in a block takes where a block holds it. The original holds a
/// far pointer there: where in its segment, then the segment.
pub const HELD_PLACE_BYTES: usize = 4;
/// What stands for the segment of a held place: the port has one block to point into.
const IN_THE_BLOCK: u16 = 1;
/// What stands for the segment where no place is held, as in the original's null pointer.
const NOWHERE: u16 = 0;
const FAR_POINTER_BYTES: usize = 4;

/// A place in a block, or none, as the bytes a block holds it in.
///
/// Panics when the place is further into the block than 16 bits can say.
pub fn held_place_bytes(held: Option<usize>) -> [u8; HELD_PLACE_BYTES] {
    let Some(place) = held else {
        return [0; HELD_PLACE_BYTES];
    };
    let offset = u16::try_from(place)
        .unwrap_or_else(|_| panic!("no heap's block reaches as far as byte {place}"));
    let [low, high] = offset.to_le_bytes();
    let [segment_low, segment_high] = IN_THE_BLOCK.to_le_bytes();
    [low, high, segment_low, segment_high]
}

/// One heap: its block, and how much of the block has been handed out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heap {
    /// What the heap is for, as the routine that made it numbered it.
    pub kind: u8,
    /// Whether giving the heap up gives its block up too.
    pub owns_memory: bool,
    /// The block, once there is one.
    pub memory: Option<Vec<u8>>,
    /// Whether the block is locked in place, which it must be to be read or written.
    pub is_locked: bool,
    /// How many bytes have been handed out.
    pub used: u16,
    /// How many bytes the block was asked for with.
    pub size: u16,
    /// How many bytes are left to hand out.
    pub avail: u16,
}

impl Default for Heap {
    fn default() -> Heap {
        Heap::unallocated()
    }
}

impl Heap {
    /// A heap that has no block yet.
    pub fn unallocated() -> Heap {
        Heap {
            kind: 0,
            owns_memory: false,
            memory: None,
            is_locked: false,
            used: 0,
            size: 0,
            avail: 0,
        }
    }

    /// A heap locked over `memory`, with none of it handed out.
    ///
    /// Panics when the block is larger than the 16-bit count of its bytes can say.
    pub fn locked_over(memory: Vec<u8>) -> Heap {
        let size = u16::try_from(memory.len())
            .unwrap_or_else(|_| panic!("a heap cannot hold {} bytes", memory.len()));
        Heap {
            kind: 0,
            owns_memory: true,
            memory: Some(memory),
            is_locked: true,
            used: 0,
            size,
            avail: size,
        }
    }

    /// The block's bytes.
    ///
    /// Panics, naming `reader`, when the block is not locked: the original would read
    /// through a null pointer.
    pub(crate) fn locked_memory(&self, reader: &str) -> &[u8] {
        match &self.memory {
            Some(memory) if self.is_locked => memory,
            _ => panic!("{reader} reads a heap whose block is not locked"),
        }
    }

    /// `count` bytes of the block from `start`.
    ///
    /// Panics, naming `reader`, when they are not all in the block.
    fn bytes_at(&self, start: usize, count: usize, reader: &str) -> &[u8] {
        self.locked_memory(reader)
            .get(start..start + count)
            .unwrap_or_else(|| panic!("{reader} reads past the end of a heap's block"))
    }

    /// `count` bytes of the block from `start`, to write.
    ///
    /// Panics, naming `writer`, when they are not all in the block.
    fn bytes_at_mut(&mut self, start: usize, count: usize, writer: &str) -> &mut [u8] {
        self.locked_memory_mut(writer)
            .get_mut(start..start + count)
            .unwrap_or_else(|| panic!("{writer} writes past the end of a heap's block"))
    }

    /// The 16-bit number the block holds at `place`.
    pub(crate) fn number_at(&self, place: usize, reader: &str) -> i16 {
        let bytes = self.bytes_at(place, 2, reader);
        i16::from_le_bytes([bytes[0], bytes[1]])
    }

    /// Puts a 16-bit number in the block at `place`.
    pub(crate) fn set_number_at(&mut self, place: usize, number: i16, writer: &str) {
        self.bytes_at_mut(place, 2, writer)
            .copy_from_slice(&number.to_le_bytes());
    }

    /// The place in the block that the block itself holds at `place`, if it holds one.
    pub(crate) fn place_at(&self, place: usize, reader: &str) -> Option<usize> {
        let bytes = self.bytes_at(place, HELD_PLACE_BYTES, reader);
        let is_held = u16::from_le_bytes([bytes[2], bytes[3]]) != NOWHERE;
        is_held.then(|| usize::from(u16::from_le_bytes([bytes[0], bytes[1]])))
    }

    /// Puts a place in the block, or none, in the block at `place`.
    pub(crate) fn set_place_at(&mut self, place: usize, held: Option<usize>, writer: &str) {
        self.bytes_at_mut(place, HELD_PLACE_BYTES, writer)
            .copy_from_slice(&held_place_bytes(held));
    }

    /// The far pointer the block holds at `place`.
    pub(crate) fn far_pointer_at(&self, place: usize, reader: &str) -> FarPointer {
        let bytes = self.bytes_at(place, FAR_POINTER_BYTES, reader);
        FarPointer(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    /// Puts a far pointer in the block at `place`.
    pub(crate) fn set_far_pointer_at(&mut self, place: usize, pointer: FarPointer, writer: &str) {
        self.bytes_at_mut(place, FAR_POINTER_BYTES, writer)
            .copy_from_slice(&pointer.0.to_le_bytes());
    }

    /// Puts `text` and the zero byte that ends it in the block at `place`.
    pub(crate) fn set_text_at(&mut self, place: usize, text: &[u8], writer: &str) {
        let bytes = self.bytes_at_mut(place, text.len() + 1, writer);
        bytes[..text.len()].copy_from_slice(text);
        bytes[text.len()] = 0;
    }

    /// Puts `count` zero bytes in the block from `place`.
    pub(crate) fn clear_bytes_at(&mut self, place: usize, count: usize, writer: &str) {
        self.bytes_at_mut(place, count, writer).fill(0);
    }

    /// The block's bytes, to write.
    ///
    /// Panics, naming `writer`, when the block is not locked: the original would write
    /// through a null pointer.
    pub(crate) fn locked_memory_mut(&mut self, writer: &str) -> &mut [u8] {
        match &mut self.memory {
            Some(memory) if self.is_locked => memory,
            _ => panic!("{writer} writes a heap whose block is not locked"),
        }
    }
}

/// The original's `memblock_hook`: does nothing. The heap routines hand it their error
/// messages, and its body is empty.
pub fn memblock_hook() {}

/// The original's `report_error_1040_aa02`: does nothing. `heap_get` hands it "No more
/// heap", and its body is empty.
pub fn report_error_1040_aa02() {}

/// The original's `heap_create`: gives the heap a new block of `size` zero bytes, none of
/// them handed out, and notes what the heap is for. Only the low eight bits of `kind` are
/// kept. Answers 0: the port's block is always there to be had.
pub fn heap_create(heap: &mut Heap, kind: i16, size: u16) -> i16 {
    heap.kind = kind as u8;
    heap.memory = Some(vec![0; usize::from(size)]);
    heap.owns_memory = true;
    heap.used = 0;
    heap.avail = size;
    heap.size = size;
    heap.is_locked = false;
    NO_ERROR
}

/// The original's `heap_lock`: locks the heap's block in place unless it is locked
/// already. A heap without a block stays unlocked. Answers 0 either way.
pub fn heap_lock(heap: &mut Heap) -> i16 {
    if !heap.is_locked {
        heap.is_locked = heap.memory.is_some();
        if !heap.is_locked {
            memblock_hook();
        }
    }
    NO_ERROR
}

/// The original's `heap_release`: unlocks the heap's block.
pub fn heap_release(heap: &mut Heap) {
    heap.is_locked = false;
}

/// The original's `heap_destroy`: gives up the block of a heap that owns one, and leaves
/// the heap with nothing handed out and nothing to hand out. A heap that does not own its
/// block keeps it, locked or not.
pub fn heap_destroy(heap: &mut Heap) {
    if heap.owns_memory {
        heap_release(heap);
        heap.memory = None;
    }
    heap.used = 0;
    heap.avail = 0;
    heap.size = 0;
}

/// The original's `heap_get`: hands out the next `byte_count` bytes of the heap's block,
/// locking the block first, and gives the place in the block they start at.
///
/// Panics when the heap has no block to lock: the original would hand out the memory
/// that many bytes above a null pointer.
pub fn heap_get(heap: &mut Heap, byte_count: u16) -> usize {
    // BUG(1995) B61: asking for more than is left is reported to a routine that does
    // nothing, and the bytes are handed out all the same, past the end of the block.
    if heap.avail < byte_count {
        report_error_1040_aa02();
    }
    heap_lock(heap);
    assert!(
        heap.is_locked,
        "heap_get hands out memory of a heap that has no block"
    );
    let start = usize::from(heap.used);
    heap.used = heap.used.wrapping_add(byte_count);
    heap.avail = heap.avail.wrapping_sub(byte_count);
    start
}

/// The original's `init_record`: sets a heap up over a block that is not the heap's own to
/// give up, with nothing handed out and `size` bytes to hand out. The block is whatever
/// the caller has, locked or not, or none.
pub fn init_record(
    heap: &mut Heap,
    kind: i16,
    memory: Option<Vec<u8>>,
    is_locked: bool,
    size: i16,
) {
    *heap = Heap {
        kind: kind as u8,
        owns_memory: false,
        memory,
        is_locked,
        used: 0,
        size: size as u16,
        avail: size as u16,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    const READER: &str = "the test";

    #[test]
    fn the_start_of_a_block_is_a_place_a_block_can_hold() {
        let mut heap = Heap::locked_over(vec![0xff; 8]);
        heap.set_place_at(4, Some(0), READER);
        assert_eq!(heap.place_at(4, READER), Some(0));
        heap.set_place_at(4, None, READER);
        assert_eq!(heap.place_at(4, READER), None);
    }

    #[test]
    fn a_text_put_in_a_block_is_ended_with_a_zero_byte() {
        let mut heap = Heap::locked_over(vec![0xff; 4]);
        heap.set_text_at(1, b"ab", READER);
        assert_eq!(heap.memory, Some(vec![0xff, b'a', b'b', 0]));
    }

    #[test]
    #[should_panic(expected = "the test writes past the end of a heap's block")]
    fn a_text_that_does_not_fit_the_block_is_refused() {
        let mut heap = Heap::locked_over(vec![0; 2]);
        heap.set_text_at(0, b"ab", READER);
    }
}

//! The game's own heaps: a block of memory handed out piece by piece from its start.
//!
//! The original asks Windows for the block and locks it to learn where it is. The port
//! holds the block's bytes itself: asking for one always succeeds, and it starts as zeros,
//! which is how the original asks Windows to hand it over.

/// What the heap routines answer when nothing went wrong.
const NO_ERROR: i16 = 0;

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

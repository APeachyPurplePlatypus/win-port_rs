//! The routines that keep one of the game's own heaps give the same results as the
//! original ones.
//!
//! The original asks the host for a block of memory, to lock it, to unlock it and to give
//! it up. The oracle links stand-ins for those calls that always succeed, as the port's
//! own block does, so the paths the original takes when the host refuses are not compared.
//!
//! The original keeps a block's handle after giving the block up. The port has no handle,
//! only the block or none, so the comparisons of `heap_destroy` leave the handle out.

use colonization_rules::heap::{
    heap_create, heap_destroy, heap_get, heap_lock, heap_release, init_record, memblock_hook,
    report_error_1040_aa02, Heap,
};
use original_check::assert_matches_original;

/// The oracle's block, large enough for every place a 16-bit count can name.
const BLOCK_BYTES: usize = 0x10000;
const COUNTS: [u16; 6] = [0, 1, 100, 0x1af4, 0xfffe, 0xffff];
const KINDS: [u8; 3] = [0, 2, 0xff];

fn heap_bytes(heap: &Heap) -> Vec<u8> {
    let mut bytes = vec![
        heap.kind,
        u8::from(heap.owns_memory),
        u8::from(heap.memory.is_some()),
        u8::from(heap.is_locked),
    ];
    bytes.extend(heap.used.to_le_bytes());
    bytes.extend(heap.size.to_le_bytes());
    bytes.extend(heap.avail.to_le_bytes());
    bytes
}

/// A heap of each kind, owning its block or not, with a block or none, locked or not,
/// with each pairing of the counts for what is handed out and what is left.
fn every_heap() -> Vec<Heap> {
    let mut heaps = Vec::new();
    for kind in KINDS {
        for owns_memory in [false, true] {
            for has_block in [false, true] {
                for is_locked in [false, true] {
                    for used in COUNTS {
                        for avail in COUNTS {
                            heaps.push(Heap {
                                kind,
                                owns_memory,
                                memory: has_block.then(|| vec![0; BLOCK_BYTES]),
                                is_locked,
                                used,
                                size: used.wrapping_add(avail),
                                avail,
                            });
                        }
                    }
                }
            }
        }
    }
    heaps
}

/// Every heap, made anew for kinds whose low eight bits and whose higher bits differ, with
/// each size. The block the port makes is as long as the size asked of the host.
#[test]
fn heap_create_matches_the_original() {
    const NEW_KINDS: [i16; 5] = [0, 2, 0x7f, 0x1ff, -1];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for heap in every_heap().into_iter().step_by(7) {
        for kind in NEW_KINDS {
            for size in COUNTS {
                let mut heap = heap.clone();
                oracle_input.extend(heap_bytes(&heap));
                oracle_input.extend(kind.to_le_bytes());
                oracle_input.extend(size.to_le_bytes());

                ported_results.extend(heap_create(&mut heap, kind, size).to_le_bytes());
                ported_results.extend(heap_bytes(&heap));
                let block_length = heap.memory.as_ref().map_or(0, Vec::len);
                ported_results.extend((block_length as u16).to_le_bytes());
            }
        }
    }
    assert_matches_original("heap_create", &oracle_input, &ported_results);
}

/// Every third heap, set up for kinds whose low eight bits and whose higher bits differ,
/// over a block or none, locked or not, with sizes on both sides of nought.
#[test]
fn init_record_matches_the_original() {
    const NEW_KINDS: [i16; 5] = [0, 2, 0x7f, 0x1ff, -1];
    const SIZES: [i16; 5] = [0, 1, 0x1af4, i16::MAX, -1];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for heap in every_heap().into_iter().step_by(3) {
        for kind in NEW_KINDS {
            for has_block in [false, true] {
                for is_locked in [false, true] {
                    for size in SIZES {
                        let mut heap = heap.clone();
                        oracle_input.extend(heap_bytes(&heap));
                        oracle_input.extend(kind.to_le_bytes());
                        oracle_input.extend([has_block, is_locked].map(u8::from));
                        oracle_input.extend(size.to_le_bytes());

                        let memory = has_block.then(|| vec![0; BLOCK_BYTES]);
                        init_record(&mut heap, kind, memory, is_locked, size);
                        ported_results.extend(heap_bytes(&heap));
                    }
                }
            }
        }
    }
    assert_matches_original("init_record", &oracle_input, &ported_results);
}

#[test]
fn heap_create_gives_a_block_of_zeros() {
    let mut heap = Heap::locked_over(vec![7; 4]);
    heap_create(&mut heap, 2, 3);
    assert_eq!(heap.memory, Some(vec![0; 3]));
}

#[test]
fn heap_lock_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for mut heap in every_heap() {
        oracle_input.extend(heap_bytes(&heap));
        ported_results.extend(heap_lock(&mut heap).to_le_bytes());
        ported_results.extend(heap_bytes(&heap));
    }
    assert_matches_original("heap_lock", &oracle_input, &ported_results);
}

/// The original asks the host to unlock only a block that is locked.
#[test]
fn heap_release_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for mut heap in every_heap() {
        oracle_input.extend(heap_bytes(&heap));
        let unlocks_asked = u8::from(heap.is_locked);
        heap_release(&mut heap);
        ported_results.extend(heap_bytes(&heap));
        ported_results.push(unlocks_asked);
    }
    assert_matches_original("heap_release", &oracle_input, &ported_results);
}

/// The original asks the host to give up the block of every heap that owns one, so a heap
/// that owned a block must have none afterwards and any other must keep what it had.
#[test]
fn heap_destroy_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for mut heap in every_heap() {
        oracle_input.extend(heap_bytes(&heap));
        let owned_block = heap.owns_memory;
        let had_block = heap.memory.is_some();
        heap_destroy(&mut heap);
        let expected_to_have_block = had_block && !owned_block;
        assert_eq!(heap.memory.is_some(), expected_to_have_block);

        ported_results.push(u8::from(heap.is_locked));
        ported_results.extend(heap.used.to_le_bytes());
        ported_results.extend(heap.size.to_le_bytes());
        ported_results.extend(heap.avail.to_le_bytes());
        ported_results.push(u8::from(owned_block));
    }
    assert_matches_original("heap_destroy", &oracle_input, &ported_results);
}

/// Every heap that has a block or is locked already, asked for each count of bytes: fewer
/// than are left, exactly as many, and more.
///
/// Left out: a heap with no block that is not locked, where the original hands out memory
/// above a null pointer. The port refuses it.
#[test]
fn heap_get_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for heap in every_heap() {
        if heap.memory.is_none() && !heap.is_locked {
            continue;
        }
        for byte_count in COUNTS {
            let mut heap = heap.clone();
            oracle_input.extend(heap_bytes(&heap));
            oracle_input.extend(byte_count.to_le_bytes());
            let start = heap_get(&mut heap, byte_count);
            ported_results.extend((start as u16).to_le_bytes());
            ported_results.extend(heap_bytes(&heap));
        }
    }
    assert_matches_original("heap_get", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "heap_get hands out memory of a heap that has no block")]
fn heap_get_refuses_a_heap_without_a_block() {
    heap_get(&mut Heap::unallocated(), 1);
}

#[test]
fn the_empty_reporters_match_the_original() {
    const MARKER: [u8; 1] = [0x5a];

    memblock_hook();
    report_error_1040_aa02();
    assert_matches_original("empty_reporters", &MARKER, &MARKER);
}

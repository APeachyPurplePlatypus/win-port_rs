/* heap.c -- oracle runners for the routines that keep one of the game's own heaps.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 *
 * A heap travels as HEAP_STATE_BYTES bytes: what it is for, whether it owns its block,
 * whether it has a block, whether the block is locked (one byte each), then how much is
 * handed out, how large the block is and how much is left (16-bit each).
 */
#include "oracle_support.h"

#define HEAP_HANDLE 5
#define BLOCK_BYTES 0x10000
#define NOT_LOCKED 0
#define LOCKED_ON_THE_BLOCK 1
#define LOCKED_ELSEWHERE 2

static char block[BLOCK_BYTES];
static MemBlock heap;
static unsigned char blocks_given_up;
unsigned char unlocks_asked;
/* Of those, the unlocks of the block MSAllocateHandle gave. */
unsigned char heap_block_unlocks_asked;
static unsigned long size_last_asked_for;

/* The record the heap routines hand the empty reporters; the oracle's globals lack it. */
__attribute__((weak)) int8_t g_error_log;

/* Stand-ins for the host's memory calls. Asking for a block always gives this group's. */
__attribute__((weak)) unsigned MSAllocateHandle(unsigned long size)
{
    size_last_asked_for = size;
    return HEAP_HANDLE;
}

__attribute__((weak)) int MSDisposeHandle(unsigned handle)
{
    (void)handle;
    blocks_given_up++;
    return 0;
}

__attribute__((weak)) void *MSHUnlock(int handle)
{
    unlocks_asked++;
    if (handle == HEAP_HANDLE)
        heap_block_unlocks_asked++;
    return 0;
}

struct heap_state {
    unsigned char kind;
    unsigned char owns_block;
    unsigned char has_block;
    unsigned char is_locked;
    u16 used;
    u16 size;
    u16 avail;
};

static int read_heap(void)
{
    struct heap_state state;

    if (!read_exactly(&state, sizeof state))
        return 0;
    memory_by_handle[HEAP_HANDLE] = block;
    memory_locks_asked = 0;
    blocks_given_up = 0;
    unlocks_asked = 0;
    heap.kind = state.kind;
    heap.owns_handle = (char)state.owns_block;
    heap.handle = state.has_block ? HEAP_HANDLE : 0;
    heap.ptr = state.is_locked ? block : 0;
    heap.used = state.used;
    heap.size = state.size;
    heap.avail = state.avail;
    return 1;
}

static void write_heap(void)
{
    struct heap_state state;

    state.kind = heap.kind;
    state.owns_block = (unsigned char)heap.owns_handle;
    state.has_block = heap.handle != 0;
    state.is_locked = heap.ptr == 0 ? NOT_LOCKED
        : heap.ptr == (void *)block ? LOCKED_ON_THE_BLOCK : LOCKED_ELSEWHERE;
    state.used = heap.used;
    state.size = heap.size;
    state.avail = heap.avail;
    write_exactly(&state, sizeof state);
}

/* case: the heap, what it is to be for (16-bit), the size to ask for (16-bit)
 * answer: the routine's result (16-bit), the heap afterwards, the size asked of the host
 *         (16-bit) */
static void run_heap_create_cases(void)
{
    i16 kind;
    u16 size;

    while (read_heap() && read_exactly(&kind, sizeof kind) && read_exactly(&size, sizeof size)) {
        write_i16(heap_create(&heap, kind, size));
        write_heap();
        write_i16((int)size_last_asked_for);
    }
}

/* case: the heap, what it is to be for (16-bit), whether the caller has a block for it and
 *       whether that block is locked (one byte each), the size to hand out (16-bit)
 * answer: the heap afterwards */
static void run_init_record_cases(void)
{
    struct {
        i16 kind;
        unsigned char has_block;
        unsigned char is_locked;
        i16 size;
    } given;

    while (read_heap() && read_exactly(&given, sizeof given)) {
        init_record(&heap, given.kind, given.has_block ? HEAP_HANDLE : 0,
                    given.is_locked ? (intptr_t)block : 0, given.size);
        write_heap();
    }
}

/* case: the heap
 * answer: the routine's result (16-bit), the heap afterwards */
static void run_heap_lock_cases(void)
{
    while (read_heap()) {
        write_i16(heap_lock(&heap));
        write_heap();
    }
}

/* case: the heap
 * answer: the heap afterwards, how many unlocks were asked of the host (one byte) */
static void run_heap_release_cases(void)
{
    while (read_heap()) {
        heap_release((Resource *)&heap);
        write_heap();
        write_exactly(&unlocks_asked, sizeof unlocks_asked);
    }
}

/* The heap's handle is left as it was, so it is not part of the answer: the block it named
 * is gone once the host was asked to give it up.
 * case: the heap
 * answer: whether the block is still locked (one byte), how much is handed out, how large
 *         the block is and how much is left (16-bit each), how many blocks the host was asked
 *         to give up (one byte) */
static void run_heap_destroy_cases(void)
{
    while (read_heap()) {
        heap_destroy(&heap);
        write_truth(heap.ptr != 0);
        write_i16(heap.used);
        write_i16(heap.size);
        write_i16(heap.avail);
        write_exactly(&blocks_given_up, sizeof blocks_given_up);
    }
}

/* case: the heap, how many bytes to hand out (16-bit)
 * answer: where in the block the bytes start (16-bit), the heap afterwards */
static void run_heap_get_cases(void)
{
    u16 byte_count;

    while (read_heap() && read_exactly(&byte_count, sizeof byte_count)) {
        char *handed_out = heap_get(&heap, byte_count);

        write_i16((int)(handed_out - block));
        write_heap();
    }
}

/* The two routines take what they are given and change nothing, so all this shows is that
 * they return.
 * case: one byte
 * answer: the same byte, written after the calls */
static void run_empty_reporter_cases(void)
{
    unsigned char marker;

    while (read_exactly(&marker, sizeof marker)) {
        memblock_hook(&g_error_log, "Heap Request Failed", 2L);
        report_error_1040_aa02(&g_error_log, "No more heap", 2, 1);
        write_exactly(&marker, sizeof marker);
    }
}

const struct oracle_runner heap_runners[] = {
    { "heap_create", run_heap_create_cases },
    { "init_record", run_init_record_cases },
    { "heap_lock", run_heap_lock_cases },
    { "heap_release", run_heap_release_cases },
    { "heap_destroy", run_heap_destroy_cases },
    { "heap_get", run_heap_get_cases },
    { "empty_reporters", run_empty_reporter_cases },
};
const unsigned heap_runner_count = sizeof heap_runners / sizeof heap_runners[0];

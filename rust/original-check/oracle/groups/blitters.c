/* blitters.c -- oracle runners for the blitters at the bottom of the drawing library.
 *
 * The original's blitters are assembly; src/asm/seg19_blit.c holds the C that the C port
 * checks against them, block by block, and is built here as it stands. Each case carries its
 * bitmaps whole, and each answer is the bitmap written, so every byte a blitter touches is
 * compared. See oracle_support.h.
 */
#include "oracle_support.h"

/* Other groups bring their own weak stand-ins for these routines, so the originals are built
 * under names of this group's own. */
#define asm_fill_rect original_asm_fill_rect
#define asm_copy_bits original_asm_copy_bits
#define asm_draw_sprite original_asm_draw_sprite
#define asm_draw_mono_sprite original_asm_draw_mono_sprite
#define asm_wipe_rows original_asm_wipe_rows
#include "../../../../src/asm/seg19_blit.c"

#define BITMAP_BYTES 768
#define SPRITE_BYTES 512
#define SCALE_MAP_ENTRIES 128
#define ORDER_BYTES 256
#define ROW_TABLE_ENTRIES 32

/* case: the bitmap; colour, left, top, width, height, stride and height of the bitmap (16-bit)
 * answer: the bitmap afterwards */
static void run_asm_fill_rect_cases(void)
{
    static unsigned char bitmap[BITMAP_BYTES];
    i16 a[7];

    while (read_exactly(bitmap, sizeof bitmap) && read_exactly(a, sizeof a)) {
        asm_fill_rect((uintptr_t)bitmap, a[0], a[1], a[2], a[3], a[4], a[5], a[6]);
        write_exactly(bitmap, sizeof bitmap);
    }
}

/* case: the bitmap read and the bitmap written; whether the copy is within the written bitmap,
 * then the source's left and top, where the copy goes across and down, its width and height,
 * the heights and the strides of the two bitmaps (16-bit)
 * answer: the bitmap written afterwards */
static void run_asm_copy_bits_cases(void)
{
    static unsigned char from[BITMAP_BYTES];
    static unsigned char onto[BITMAP_BYTES];
    i16 a[11];

    while (read_exactly(from, sizeof from) && read_exactly(onto, sizeof onto) && read_exactly(a, sizeof a)) {
        asm_copy_bits(a[0] ? onto : from, onto, a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10]);
        write_exactly(onto, sizeof onto);
    }
}

/* case: the picture's rows, the scale map, the bitmap; the key, where the picture goes across
 * and down, the stride and height of the bitmap, the columns and rows drawn, how far the clip
 * moved it across and down, the inset across (unread), the first row, the scaled insets
 * across and down, the ink (16-bit)
 * answer: the bitmap afterwards */
static void run_sprite_cases(int mono)
{
    static unsigned char sprite[SPRITE_BYTES];
    static i16 scale_map[SCALE_MAP_ENTRIES];
    static unsigned char bitmap[BITMAP_BYTES];
    i16 a[14];

    while (read_exactly(sprite, sizeof sprite) && read_exactly(scale_map, sizeof scale_map)
           && read_exactly(bitmap, sizeof bitmap) && read_exactly(a, sizeof a)) {
        if (mono)
            asm_draw_mono_sprite((intptr_t)sprite, bitmap, (intptr_t)scale_map, (unsigned char)a[0], a[1], a[2], a[3],
                                 a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], (unsigned char)a[13]);
        else
            asm_draw_sprite((intptr_t)sprite, bitmap, (intptr_t)scale_map, (unsigned char)a[0], a[1], a[2], a[3], a[4],
                            a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12]);
        write_exactly(bitmap, sizeof bitmap);
    }
}

static void run_asm_draw_sprite_cases(void)
{
    run_sprite_cases(0);
}

static void run_asm_draw_mono_sprite_cases(void)
{
    run_sprite_cases(1);
}

/* case: the bitmap read, the bitmap written, the order, the two tables of where rows start
 * (32-bit); the first place in the order, the width, the height, the rows of this pass, the
 * source's left and top, where the rows go across and down, the key (16-bit)
 * answer: the bitmap written afterwards */
static void run_asm_wipe_rows_cases(void)
{
    static unsigned char from[BITMAP_BYTES];
    static unsigned char onto[BITMAP_BYTES];
    static unsigned char order[ORDER_BYTES];
    static i32 from_rows[ROW_TABLE_ENTRIES];
    static i32 onto_rows[ROW_TABLE_ENTRIES];
    i16 a[9];

    while (read_exactly(from, sizeof from) && read_exactly(onto, sizeof onto) && read_exactly(order, sizeof order)
           && read_exactly(from_rows, sizeof from_rows) && read_exactly(onto_rows, sizeof onto_rows)
           && read_exactly(a, sizeof a)) {
        asm_wipe_rows((intptr_t)from, (intptr_t)onto, 0, (intptr_t)order, (intptr_t)from_rows, (intptr_t)onto_rows, a[0],
                      a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8]);
        write_exactly(onto, sizeof onto);
    }
}

const struct oracle_runner blitters_runners[] = {
    { "asm_fill_rect", run_asm_fill_rect_cases },
    { "asm_copy_bits", run_asm_copy_bits_cases },
    { "asm_draw_sprite", run_asm_draw_sprite_cases },
    { "asm_draw_mono_sprite", run_asm_draw_mono_sprite_cases },
    { "asm_wipe_rows", run_asm_wipe_rows_cases },
};
const unsigned blitters_runner_count = sizeof blitters_runners / sizeof blitters_runners[0];

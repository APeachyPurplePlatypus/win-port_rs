/* game_data.c -- oracle runners for the routines that fill the game's tables from the lines
 * of its loaded text file.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define LOADED_TEXT_BYTES 128
#define READER_BUFFER_BYTES 80
#define POOL_HANDLE 8
#define POOL_BLOCK_BYTES 128
#define TERRAIN_FACTS_BYTES (29 * 16)
#define TERRAIN_FACTS_PATTERN_SALT 293
#define CLASS_DIGIT 2

extern unsigned char _ctype[257];

static char loaded_text[LOADED_TEXT_BYTES];
static char pool_block[POOL_BLOCK_BYTES];

/* Before each case the terrain facts hold their pattern, the pool is not locked and the
 * line and field buffers hold zeros.
 * case: the loaded text's LOADED_TEXT_BYTES bytes, the pool block's POOL_BLOCK_BYTES bytes,
 *       how much of the block is handed out, the count of stored texts, the kind of terrain
 *       (16-bit each)
 * answer: every byte of the terrain facts, the pool block's bytes, how much of it is handed
 *         out, the count of stored texts, the place in the loaded text, the field cursor's
 *         place in the line buffer (16-bit each), the line buffer's and the field buffer's
 *         READER_BUFFER_BYTES bytes */
static void run_load_terrain_cases(void)
{
    i16 arguments[3];
    int digit;

    for (digit = '0'; digit <= '9'; digit++)
        _ctype[digit + 1] = CLASS_DIGIT;
    while (read_exactly(loaded_text, sizeof loaded_text)
           && read_exactly(pool_block, sizeof pool_block)
           && read_exactly(arguments, sizeof arguments)) {
        fill_with_pattern(g_terrain_rows, TERRAIN_FACTS_BYTES, TERRAIN_FACTS_PATTERN_SALT);
        __builtin_memset(g_text_buf, 0, READER_BUFFER_BYTES);
        __builtin_memset(g_field, 0, READER_BUFFER_BYTES);
        memory_by_handle[POOL_HANDLE] = pool_block;
        g_text_pool.handle = POOL_HANDLE;
        g_text_pool.ptr = 0;
        g_text_pool.used = (u16)arguments[0];
        g_text_pool.size = POOL_BLOCK_BYTES;
        g_text_pool.avail = (u16)(POOL_BLOCK_BYTES - arguments[0]);
        g_text_count = arguments[1];
        g_text_read_ptr = loaded_text;

        load_terrain(arguments[2]);

        write_exactly(g_terrain_rows, TERRAIN_FACTS_BYTES);
        write_exactly(pool_block, sizeof pool_block);
        write_i16(g_text_pool.used);
        write_i16(g_text_count);
        write_i16((int)(g_text_read_ptr - loaded_text));
        write_i16((int)(g_text_cursor - g_text_buf));
        write_exactly(g_text_buf, READER_BUFFER_BYTES);
        write_exactly(g_field, READER_BUFFER_BYTES);
    }
}

const struct oracle_runner game_data_runners[] = {
    { "load_terrain", run_load_terrain_cases },
};
const unsigned game_data_runner_count = sizeof game_data_runners / sizeof game_data_runners[0];

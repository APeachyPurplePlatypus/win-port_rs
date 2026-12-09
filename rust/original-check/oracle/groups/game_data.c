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

#define DATA_FILE_BYTES 16384
#define LOADED_POOL_HANDLE 5
#define LOADED_POOL_BYTES 0x1af4
#define LOAD_DATA_PATTERN_SALT 307

/* From system_resources.c. */
extern void serve_named_texts(const char *texts);

/* Globals the generated list of globals lacks. */
__attribute__((weak)) int g_season_word[2];
__attribute__((weak)) int g_cmisc_word[3];
__attribute__((weak)) int g_eurolabel_word[3];

static char data_file[DATA_FILE_BYTES];
static char loaded_pool[LOADED_POOL_BYTES];
static unsigned table_salt;

static void fill_table(void *bytes, unsigned long byte_count)
{
    fill_with_pattern(bytes, byte_count, table_salt++);
}

/* The words the oracle keeps in 32-bit ints, filled and written as the 16-bit words the
 * game keeps. */
static void fill_int_words(int *words, unsigned count)
{
    i16 pattern[32];
    unsigned index;

    fill_table(pattern, count * sizeof pattern[0]);
    for (index = 0; index < count; index++)
        words[index] = pattern[index];
}

static void write_int_words(const int *words, unsigned count)
{
    unsigned index;

    for (index = 0; index < count; index++)
        write_i16(words[index]);
}

/* Every table the routine fills, in the order the answer gives them; each is filled with
 * the pattern salted with LOAD_DATA_PATTERN_SALT plus its place in this list. Taken in code,
 * not kept in a list of addresses, so that the linker relocates those it aliases. */
#define LOADED_TABLES(TABLE, INT_WORDS) \
    INT_WORDS(g_season_word, 2) \
    TABLE(g_terrain_rows, 29 * sizeof g_terrain_rows[0]) \
    TABLE(g_feature_words, sizeof g_feature_words) \
    TABLE(g_resource_name, sizeof g_resource_name) \
    TABLE(g_resource_value, 14) \
    TABLE(g_nation_name, sizeof g_nation_name) \
    TABLE(g_nation_colour, 4) \
    TABLE(g_nation_adjective, sizeof g_nation_adjective) \
    TABLE(g_nation_abbrev, sizeof g_nation_abbrev) \
    TABLE(g_nation_name_word, sizeof g_nation_name_word) \
    TABLE(g_nation_text, 4 * sizeof g_nation_text[0]) \
    TABLE(g_leader_traits, 4 * sizeof g_leader_traits[0]) \
    TABLE(g_mission_word, sizeof g_mission_word) \
    TABLE(g_difficulty_words, sizeof g_difficulty_words) \
    TABLE(g_class, 8 * sizeof g_class[0]) \
    TABLE(g_buildings, 42 * sizeof g_buildings[0]) \
    TABLE(g_nations, 4 * sizeof g_nations[0]) \
    TABLE(g_spec_recs, 28 * sizeof g_spec_recs[0]) \
    TABLE(g_goods_name_word, sizeof g_goods_name_word) \
    TABLE(g_goods, 16 * sizeof g_goods[0]) \
    TABLE(g_unit_types, 24 * sizeof g_unit_types[0]) \
    TABLE(g_order_word, sizeof g_order_word) \
    TABLE(g_order_letter, 13) \
    TABLE(g_action_word, sizeof g_action_word) \
    TABLE(g_value_word, sizeof g_value_word) \
    TABLE(g_attitude_word, sizeof g_attitude_word) \
    TABLE(g_attitudinal_word, sizeof g_attitudinal_word) \
    TABLE(g_level, 5 * sizeof g_level[0]) \
    TABLE(g_tribe, 8 * sizeof g_tribe[0]) \
    TABLE(g_tribe_colour, 8) \
    TABLE(g_founding_word, sizeof g_founding_word) \
    TABLE(g_fathers, 25 * sizeof g_fathers[0]) \
    TABLE(g_colour_table, 10) \
    TABLE(g_info_label, sizeof g_info_label) \
    TABLE(g_misc_words, sizeof g_misc_words) \
    TABLE(g_route_label, 9 * sizeof g_route_label[0]) \
    INT_WORDS(g_cmisc_word, 3) \
    TABLE(g_ctitle_word, sizeof g_ctitle_word) \
    TABLE(g_colony_message_words, sizeof g_colony_message_words) \
    INT_WORDS(g_eurolabel_word, 3) \
    INT_WORDS(&g_pedia_count, 1) \
    TABLE(g_pedia_word, sizeof g_pedia_word)

#define FILL_TABLE(table, byte_count) fill_table(table, byte_count);
#define FILL_INT_WORDS(words, count) fill_int_words(words, count);
#define WRITE_TABLE(table, byte_count) write_exactly(table, byte_count);
#define WRITE_INT_WORDS(words, count) write_int_words(words, count);

extern void load_data(void);

/* Before each case every table the routine fills holds its pattern (see LOADED_TABLES),
 * resources are looked up as texts and the text pool's new block is zeros.
 * case: the data file's DATA_FILE_BYTES bytes, laid out as serve_named_texts takes them
 * answer: how much of the pool's block is handed out and the count of stored texts (16-bit
 *         each), the block's LOADED_POOL_BYTES bytes, then every table as LOADED_TABLES
 *         gives them */
static void run_load_data_cases(void)
{
    int digit;

    for (digit = '0'; digit <= '9'; digit++)
        _ctype[digit + 1] = CLASS_DIGIT;
    while (read_exactly(data_file, sizeof data_file)) {
        table_salt = LOAD_DATA_PATTERN_SALT;
        LOADED_TABLES(FILL_TABLE, FILL_INT_WORDS)
        __builtin_memset(loaded_pool, 0, sizeof loaded_pool);
        memory_by_handle[LOADED_POOL_HANDLE] = loaded_pool;
        __builtin_memcpy(g_restype_text_open, "TEXT", sizeof g_restype_text_open);
        serve_named_texts(data_file);

        load_data();

        serve_named_texts(0);
        write_i16(g_text_pool.used);
        write_i16(g_text_count);
        write_exactly(loaded_pool, sizeof loaded_pool);
        LOADED_TABLES(WRITE_TABLE, WRITE_INT_WORDS)
    }
}

const struct oracle_runner game_data_runners[] = {
    { "load_terrain", run_load_terrain_cases },
    { "load_data", run_load_data_cases },
};
const unsigned game_data_runner_count = sizeof game_data_runners / sizeof game_data_runners[0];

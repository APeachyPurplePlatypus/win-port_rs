/* text_reader.c -- oracle runners for the routines that read the loaded text a line at a
 * time and a line a field at a time.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define LOADED_TEXT_BYTES 128
#define READER_BUFFER_BYTES 80
#define CLASS_DIGIT 2
#define POOL_HANDLE 7
#define POOL_BLOCK_BYTES 128

extern unsigned char _ctype[257];
extern int text_item_number(void);

/* Stand-ins for what these routines take from the 1995 runtime library. */
__attribute__((weak)) char *STRCHR(const char *text, int wanted)
{
    for (; *text != 0; text++)
        if (*text == (char)wanted)
            return (char *)text;
    return 0;
}

__attribute__((weak)) unsigned STRLEN(const char *text)
{
    unsigned length = 0;

    while (text[length] != 0)
        length++;
    return length;
}

/* case: the loaded text's LOADED_TEXT_BYTES bytes, the place in it to read from (16-bit),
 *       the line buffer's READER_BUFFER_BYTES bytes
 * answer: the line buffer's bytes afterwards, the place in the loaded text afterwards
 *         (16-bit), the field cursor's place in the line buffer (16-bit), the returned
 *         pointer's place in the line buffer (16-bit) */
static void run_text_get_cases(void)
{
    static char loaded_text[LOADED_TEXT_BYTES];
    i16 read_position;

    while (read_exactly(loaded_text, sizeof loaded_text)
           && read_exactly(&read_position, sizeof read_position)
           && read_exactly(g_text_buf, READER_BUFFER_BYTES)) {
        char *returned;

        g_text_read_ptr = loaded_text + read_position;
        g_text_cursor = 0;
        returned = text_get();
        write_exactly(g_text_buf, READER_BUFFER_BYTES);
        write_i16((int)(g_text_read_ptr - loaded_text));
        write_i16((int)(g_text_cursor - g_text_buf));
        write_i16((int)(returned - g_text_buf));
    }
}

/* case: the line buffer's READER_BUFFER_BYTES bytes, the field cursor's place in it
 *       (16-bit), the field buffer's READER_BUFFER_BYTES bytes
 * answer: the field buffer's bytes afterwards, the field cursor's place afterwards
 *         (16-bit), the returned pointer's place in the field buffer (16-bit), the line
 *         buffer's bytes afterwards */
static void run_text_item_get_cases(void)
{
    i16 cursor;

    while (read_exactly(g_text_buf, READER_BUFFER_BYTES) && read_exactly(&cursor, sizeof cursor)
           && read_exactly(g_field, READER_BUFFER_BYTES)) {
        char *returned;

        g_text_cursor = g_text_buf + cursor;
        returned = text_item_get();
        write_exactly(g_field, READER_BUFFER_BYTES);
        write_i16((int)(g_text_cursor - g_text_buf));
        write_i16((int)(returned - g_field));
        write_exactly(g_text_buf, READER_BUFFER_BYTES);
    }
}

/* case: as for text_item_get
 * answer: the number read (16-bit), the field buffer's bytes afterwards, the field cursor's
 *         place afterwards (16-bit) */
static void run_field_number_cases(int (*read_field_number)(void))
{
    i16 cursor;
    int digit;

    for (digit = '0'; digit <= '9'; digit++)
        _ctype[digit + 1] = CLASS_DIGIT;
    while (read_exactly(g_text_buf, READER_BUFFER_BYTES) && read_exactly(&cursor, sizeof cursor)
           && read_exactly(g_field, READER_BUFFER_BYTES)) {
        g_text_cursor = g_text_buf + cursor;
        write_i16(read_field_number());
        write_exactly(g_field, READER_BUFFER_BYTES);
        write_i16((int)(g_text_cursor - g_text_buf));
    }
}

static int text_item_binary_as_int(void) { return text_item_binary(); }
static void run_text_item_number_cases(void) { run_field_number_cases(text_item_number); }
static void run_text_item_binary_cases(void) { run_field_number_cases(text_item_binary_as_int); }

static char pool_block[POOL_BLOCK_BYTES];

/* The pool's part of a case: how much of its block is handed out (16-bit), the count of
 * stored texts (16-bit), the block's POOL_BLOCK_BYTES bytes. */
static int read_pool_part(void)
{
    u16 used;
    i16 count;

    if (!read_exactly(&used, sizeof used) || !read_exactly(&count, sizeof count)
        || !read_exactly(pool_block, sizeof pool_block))
        return 0;
    memory_by_handle[POOL_HANDLE] = pool_block;
    g_text_pool.handle = POOL_HANDLE;
    g_text_pool.ptr = 0;
    g_text_pool.used = used;
    g_text_pool.size = POOL_BLOCK_BYTES;
    g_text_pool.avail = (u16)(POOL_BLOCK_BYTES - used);
    g_text_count = count;
    return 1;
}

/* The pool's part of an answer: the text's number, the count of stored texts, how much of
 * the block is handed out (16-bit each), the block's bytes. */
static void write_pool_part(int text_number)
{
    write_i16(text_number);
    write_i16(g_text_count);
    write_i16(g_text_pool.used);
    write_exactly(pool_block, sizeof pool_block);
}

/* case: as for text_get, then the pool's part
 * answer: the pool's part, the line buffer's bytes afterwards, the place in the loaded
 *         text afterwards (16-bit) */
static void run_text_string_cases(void)
{
    static char loaded_text[LOADED_TEXT_BYTES];
    i16 read_position;

    while (read_exactly(loaded_text, sizeof loaded_text)
           && read_exactly(&read_position, sizeof read_position)
           && read_exactly(g_text_buf, READER_BUFFER_BYTES) && read_pool_part()) {
        g_text_read_ptr = loaded_text + read_position;
        write_pool_part(text_string());
        write_exactly(g_text_buf, READER_BUFFER_BYTES);
        write_i16((int)(g_text_read_ptr - loaded_text));
    }
}

/* case: as for text_item_get, then the pool's part
 * answer: the pool's part, the field buffer's bytes afterwards, the field cursor's place
 *         afterwards (16-bit) */
static void run_text_item_string_cases(void)
{
    i16 cursor;

    while (read_exactly(g_text_buf, READER_BUFFER_BYTES) && read_exactly(&cursor, sizeof cursor)
           && read_exactly(g_field, READER_BUFFER_BYTES) && read_pool_part()) {
        g_text_cursor = g_text_buf + cursor;
        write_pool_part(text_item_string());
        write_exactly(g_field, READER_BUFFER_BYTES);
        write_i16((int)(g_text_cursor - g_text_buf));
    }
}

/* case: the line buffer's READER_BUFFER_BYTES bytes
 * answer: the field cursor's place in the line buffer (16-bit) */
static void run_text_buf_seek_end_cases(void)
{
    while (read_exactly(g_text_buf, READER_BUFFER_BYTES)) {
        g_text_cursor = 0;
        text_buf_seek_end();
        write_i16((int)(g_text_cursor - g_text_buf));
    }
}

const struct oracle_runner text_reader_runners[] = {
    { "text_get", run_text_get_cases },
    { "text_item_get", run_text_item_get_cases },
    { "text_item_number", run_text_item_number_cases },
    { "text_item_binary", run_text_item_binary_cases },
    { "text_string", run_text_string_cases },
    { "text_item_string", run_text_item_string_cases },
    { "text_buf_seek_end", run_text_buf_seek_end_cases },
};
const unsigned text_reader_runner_count =
    sizeof text_reader_runners / sizeof text_reader_runners[0];

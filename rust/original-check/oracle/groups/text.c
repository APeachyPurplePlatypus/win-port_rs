/* text.c -- oracle runners for the routines that fetch a stored text and build a line of text.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

/* Stand-ins for the routines of the 1995 runtime library that these routines call. They
 * follow the C port's src/host/borland_rtl.c: the number is taken as a 16-bit int. */
__attribute__((weak)) char *STRCAT(char *destination, char *source)
{
    char *end = destination;

    while (*end != 0)
        end++;
    while ((*end++ = *source++) != 0)
        ;
    return destination;
}

__attribute__((weak)) char *STRCPY(char *destination, char *source)
{
    char *end = destination;

    while ((*end++ = *source++) != 0)
        ;
    return destination;
}

__attribute__((weak)) unsigned STRLEN(const char *text)
{
    unsigned length = 0;

    while (text[length] != 0)
        length++;
    return length;
}

#define MOST_DIGITS 16

__attribute__((weak)) char *LTOA1(int value, char *buffer, int radix)
{
    char reversed_digits[MOST_DIGITS];
    int digit_count = 0;
    long as_sixteen_bits = radix == 10 ? (long)(short)value : (long)(unsigned short)value;
    int is_negative = radix == 10 && as_sixteen_bits < 0;
    unsigned long magnitude = (unsigned long)(is_negative ? -as_sixteen_bits : as_sixteen_bits);
    char *out = buffer;

    do {
        int digit = (int)(magnitude % (unsigned)radix);
        reversed_digits[digit_count++] = (char)(digit < 10 ? '0' + digit : 'a' + digit - 10);
        magnitude /= (unsigned)radix;
    } while (magnitude != 0);
    if (is_negative)
        *out++ = '-';
    while (digit_count != 0)
        *out++ = reversed_digits[--digit_count];
    *out = 0;
    return buffer;
}

/* The library's 32-bit number to text: with a minus sign in base 10, and as a number
 * without a sign in any other base, in small letters. */
__attribute__((weak)) void ltoa_rtl(long value, char *buffer, int radix)
{
    char reversed_digits[2 * MOST_DIGITS + 1];
    int digit_count = 0;
    int is_negative = radix == 10 && value < 0;
    unsigned long magnitude = is_negative ? 0UL - (unsigned long)value : (unsigned long)value;
    char *out = buffer;

    do {
        int digit = (int)(magnitude % (unsigned)radix);
        reversed_digits[digit_count++] = (char)(digit < 10 ? '0' + digit : 'a' + digit - 10);
        magnitude /= (unsigned)radix;
    } while (magnitude != 0);
    if (is_negative)
        *out++ = '-';
    while (digit_count != 0)
        *out++ = reversed_digits[--digit_count];
    *out = 0;
}

#define POOL_BYTES 32
#define BEYOND_COUNT_TEXT_BYTES 5
#define ANSWER_FROM_BEYOND_COUNT_TEXT (-1)

/* case: the pool's POOL_BYTES bytes, the count of stored texts (16-bit), the
 *       BEYOND_COUNT_TEXT_BYTES bytes of the text for a number past the count, the number
 *       asked for (16-bit)
 * answer: where in the pool the text starts, or ANSWER_FROM_BEYOND_COUNT_TEXT (16-bit); its
 *         length (16-bit); the text in POOL_BYTES bytes, padded with zeros */
static void run_strings_cases(void)
{
    static char pool[POOL_BYTES];
    i16 count;
    i16 asked_for;
    char text_bytes[POOL_BYTES];
    char *text;
    int length;

    g_text_pool.ptr = pool;
    while (read_exactly(pool, sizeof pool) && read_exactly(&count, sizeof count)
           && read_exactly(g_str_null, BEYOND_COUNT_TEXT_BYTES)
           && read_exactly(&asked_for, sizeof asked_for)) {
        g_text_count = count;
        text = strings(asked_for);
        length = (int)__builtin_strlen(text);
        __builtin_memset(text_bytes, 0, sizeof text_bytes);
        __builtin_memcpy(text_bytes, text, (unsigned long)length);
        write_i16(text == g_str_null ? ANSWER_FROM_BEYOND_COUNT_TEXT : (int)(text - pool));
        write_i16(length);
        write_exactly(text_bytes, sizeof text_bytes);
    }
}

#define LINE_BYTES 24

/* The next eight add a fixed piece to a line.
 * case: the line buffer's LINE_BYTES bytes
 * answer: the same bytes afterwards */
static void run_piece_cases(void (*add_piece)(char *))
{
    char line[LINE_BYTES];

    while (read_exactly(line, sizeof line)) {
        add_piece(line);
        write_exactly(line, sizeof line);
    }
}

static void run_space_string_cases(void) { run_piece_cases(space_string); }
static void run_comma_string_cases(void) { run_piece_cases(comma_string); }
static void run_colon_string_cases(void) { run_piece_cases(colon_string); }
static void run_percent_string_cases(void) { run_piece_cases(percent_string); }
static void run_open_string_cases(void) { run_piece_cases(open_string); }
static void run_close_string_cases(void) { run_piece_cases(close_string); }
static void run_period_string_cases(void) { run_piece_cases(period_string); }
static void run_plus_string_cases(void) { run_piece_cases(plus_string); }
static void run_minus_string_cases(void) { run_piece_cases(minus_string); }

static void run_append_lbrace_cases(void) { run_piece_cases(append_lbrace); }
static void run_append_rbrace_cases(void) { run_piece_cases(append_rbrace); }
static void run_times_string_cases(void) { run_piece_cases(times_string); }
static void run_append_newline_cases(void) { run_piece_cases(append_newline); }

/* case: the line buffer's LINE_BYTES bytes, the number (16-bit)
 * answer: the line buffer's bytes afterwards */
static void run_say_binary_cases(void)
{
    char line[LINE_BYTES];
    i16 number;

    while (read_exactly(line, sizeof line) && read_exactly(&number, sizeof number)) {
        say_binary(line, number);
        write_exactly(line, sizeof line);
    }
}

/* case: the line buffer's LINE_BYTES bytes, the number (16-bit), the count of digits (16-bit)
 * answer: the line buffer's bytes afterwards */
static void run_append_number_padded_cases(void)
{
    char line[LINE_BYTES];
    i16 number;
    i16 digit_count;

    while (read_exactly(line, sizeof line) && read_exactly(&number, sizeof number)
           && read_exactly(&digit_count, sizeof digit_count)) {
        append_number_padded(line, number, digit_count);
        write_exactly(line, sizeof line);
    }
}

/* case: the line buffer's LINE_BYTES bytes, the number (16-bit)
 * answer: the line buffer's bytes afterwards */
static void run_say_number_cases(void)
{
    char line[LINE_BYTES];
    i16 number;

    while (read_exactly(line, sizeof line) && read_exactly(&number, sizeof number)) {
        say_number(line, number);
        write_exactly(line, sizeof line);
    }
}

/* case: the line buffer's LINE_BYTES bytes, the number (32-bit)
 * answer: the line buffer's bytes afterwards */
static void run_say_long_cases(void)
{
    char line[LINE_BYTES];
    i32 number;

    while (read_exactly(line, sizeof line) && read_exactly(&number, sizeof number)) {
        say_long(line, number);
        write_exactly(line, sizeof line);
    }
}

/* case: the line buffer's LINE_BYTES bytes, the amount (32-bit)
 * answer: the line buffer's bytes afterwards */
static void run_say_bucks_cases(void)
{
    char line[LINE_BYTES];
    i32 amount;

    while (read_exactly(line, sizeof line) && read_exactly(&amount, sizeof amount)) {
        say_bucks(line, amount);
        write_exactly(line, sizeof line);
    }
}

#define RICH_NATION 2

extern void say_my_bucks(int nation, char *buf);

/* case: the line buffer's LINE_BYTES bytes, the gold of nation RICH_NATION (32-bit)
 * answer: the line buffer's bytes afterwards */
static void run_say_my_bucks_cases(void)
{
    char line[LINE_BYTES];
    i32 gold;

    while (read_exactly(line, sizeof line) && read_exactly(&gold, sizeof gold)) {
        g_nations[RICH_NATION].gold = gold;
        say_my_bucks(RICH_NATION, line);
        write_exactly(line, sizeof line);
    }
}

/* case: the line buffer's LINE_BYTES bytes, how many spaces (16-bit)
 * answer: the line buffer's bytes afterwards */
static void run_spacer_cases(void)
{
    char line[LINE_BYTES];
    i16 count;

    while (read_exactly(line, sizeof line) && read_exactly(&count, sizeof count)) {
        spacer(line, count);
        write_exactly(line, sizeof line);
    }
}

/* case: the pool's POOL_BYTES bytes, the count of stored texts (16-bit), the
 *       BEYOND_COUNT_TEXT_BYTES bytes of the text for a number past the count, the line
 *       buffer's LINE_BYTES bytes, the number of the text to add (16-bit)
 * answer: the line buffer's bytes afterwards */
static void run_say_string_cases(void)
{
    static char pool[POOL_BYTES];
    i16 count;
    char line[LINE_BYTES];
    i16 asked_for;

    g_text_pool.ptr = pool;
    while (read_exactly(pool, sizeof pool) && read_exactly(&count, sizeof count)
           && read_exactly(g_str_null, BEYOND_COUNT_TEXT_BYTES)
           && read_exactly(line, sizeof line) && read_exactly(&asked_for, sizeof asked_for)) {
        g_text_count = count;
        say_string(line, asked_for);
        write_exactly(line, sizeof line);
    }
}

/* case: as for say_string
 * answer: the line buffer's bytes afterwards */
static void run_say_braced_cases(void)
{
    static char pool[POOL_BYTES];
    i16 count;
    char line[LINE_BYTES];
    i16 asked_for;

    g_text_pool.ptr = pool;
    while (read_exactly(pool, sizeof pool) && read_exactly(&count, sizeof count)
           && read_exactly(g_str_null, BEYOND_COUNT_TEXT_BYTES)
           && read_exactly(line, sizeof line) && read_exactly(&asked_for, sizeof asked_for)) {
        g_text_count = count;
        say_braced(line, asked_for);
        write_exactly(line, sizeof line);
    }
}

#define STORE_HANDLE 6
#define STORE_BLOCK_BYTES 64
#define STORED_TEXT_BYTES 16

/* The pool's heap travels as: whether it owns its block, whether it has one, whether the
 * block is locked (one byte each), how much is handed out, how large the block is and how
 * much is left (16-bit each); then the count of stored texts (16-bit). */
struct pool_state {
    unsigned char owns_block;
    unsigned char has_block;
    unsigned char is_locked;
    unsigned char kind;
    u16 used;
    u16 size;
    u16 avail;
    i16 count;
};

static char store_block[STORE_BLOCK_BYTES];

static int read_pool(void)
{
    struct pool_state state;

    if (!read_exactly(&state, sizeof state))
        return 0;
    memory_by_handle[STORE_HANDLE] = store_block;
    g_text_pool.kind = state.kind;
    g_text_pool.owns_handle = (char)state.owns_block;
    g_text_pool.handle = state.has_block ? STORE_HANDLE : 0;
    g_text_pool.ptr = state.is_locked ? store_block : 0;
    g_text_pool.used = state.used;
    g_text_pool.size = state.size;
    g_text_pool.avail = state.avail;
    g_text_count = state.count;
    return 1;
}

static void write_pool(void)
{
    struct pool_state state;

    state.owns_block = (unsigned char)g_text_pool.owns_handle;
    state.has_block = g_text_pool.handle != 0;
    state.is_locked = g_text_pool.ptr != 0;
    state.kind = g_text_pool.kind;
    state.used = g_text_pool.used;
    state.size = g_text_pool.size;
    state.avail = g_text_pool.avail;
    state.count = (i16)g_text_count;
    write_exactly(&state, sizeof state);
}

/* case: the pool, the size to ask for (16-bit)
 * answer: the pool afterwards */
static void run_strings_init_cases(void)
{
    u16 size;

    while (read_pool() && read_exactly(&size, sizeof size)) {
        strings_init(size);
        write_pool();
    }
}

/* The heap's handle is left as it was, so whether the pool has a block is not part of the
 * answer.
 * case: the pool
 * answer: whether the block is still locked (one byte), how much is handed out, how large
 *         the block is and how much is left (16-bit each), the count of stored texts (16-bit) */
static void run_strings_shutdown_cases(void)
{
    while (read_pool()) {
        strings_shutdown();
        write_truth(g_text_pool.ptr != 0);
        write_i16(g_text_pool.used);
        write_i16(g_text_pool.size);
        write_i16(g_text_pool.avail);
        write_i16(g_text_count);
    }
}

/* case: the pool, its block's STORE_BLOCK_BYTES bytes, the text's STORED_TEXT_BYTES bytes
 * answer: the text's number (16-bit), the pool afterwards, the block's bytes afterwards */
static void run_strings_store_cases(void)
{
    char text[STORED_TEXT_BYTES];

    while (read_pool() && read_exactly(store_block, sizeof store_block)
           && read_exactly(text, sizeof text)) {
        write_i16(strings_store(text));
        write_pool();
        write_exactly(store_block, sizeof store_block);
    }
}

/* text_close takes nothing and changes nothing, so all this shows is that it returns.
 * case: one byte
 * answer: the same byte, written after the call */
static void run_text_close_cases(void)
{
    unsigned char marker;

    while (read_exactly(&marker, sizeof marker)) {
        text_close();
        write_exactly(&marker, sizeof marker);
    }
}

/* clean_up
 * Every plane has a block, locked, and there is a seam block, as when a game ends. The
 * handles are left out of the answer: the port keeps none.
 * case: the pool
 * answer: whether each of the four planes is still locked and whether the seam block is
 *         still held (one byte each), then as for strings_shutdown */
#define FIRST_PLANE_HANDLE 11
#define SEAM_BLOCK_HANDLE 15

static unsigned char planes_of_the_map[4][8];

static void run_clean_up_cases(void)
{
    unsigned char **planes[4] = { &g_plane0, &g_plane1, &g_plane2, &g_plane3 };
    short *plane_handles[4] = { &g_plane0_handle, &g_plane1_handle, &g_plane2_handle,
                                &g_plane3_handle };
    int plane;

    while (read_pool()) {
        for (plane = 0; plane < 4; plane++) {
            *planes[plane] = planes_of_the_map[plane];
            *plane_handles[plane] = (short)(FIRST_PLANE_HANDLE + plane);
        }
        g_seam_handle = SEAM_BLOCK_HANDLE;
        clean_up();
        for (plane = 0; plane < 4; plane++)
            write_truth(*planes[plane] != 0);
        write_truth(g_seam_handle != 0);
        write_truth(g_text_pool.ptr != 0);
        write_i16(g_text_pool.used);
        write_i16(g_text_pool.size);
        write_i16(g_text_pool.avail);
        write_i16(g_text_count);
    }
}

const struct oracle_runner text_runners[] = {
    { "strings", run_strings_cases },
    { "space_string", run_space_string_cases },
    { "comma_string", run_comma_string_cases },
    { "colon_string", run_colon_string_cases },
    { "percent_string", run_percent_string_cases },
    { "open_string", run_open_string_cases },
    { "close_string", run_close_string_cases },
    { "period_string", run_period_string_cases },
    { "plus_string", run_plus_string_cases },
    { "minus_string", run_minus_string_cases },
    { "say_number", run_say_number_cases },
    { "say_long", run_say_long_cases },
    { "say_bucks", run_say_bucks_cases },
    { "say_my_bucks", run_say_my_bucks_cases },
    { "spacer", run_spacer_cases },
    { "say_string", run_say_string_cases },
    { "say_braced", run_say_braced_cases },
    { "strings_init", run_strings_init_cases },
    { "strings_shutdown", run_strings_shutdown_cases },
    { "clean_up", run_clean_up_cases },
    { "strings_store", run_strings_store_cases },
    { "text_close", run_text_close_cases },
    { "append_lbrace", run_append_lbrace_cases },
    { "append_rbrace", run_append_rbrace_cases },
    { "times_string", run_times_string_cases },
    { "append_newline", run_append_newline_cases },
    { "say_binary", run_say_binary_cases },
    { "append_number_padded", run_append_number_padded_cases },
};
const unsigned text_runner_count = sizeof text_runners / sizeof text_runners[0];

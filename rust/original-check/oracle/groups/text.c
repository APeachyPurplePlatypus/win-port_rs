/* text.c -- oracle runners for the routines that fetch a stored text and build a line of text.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

/* Stand-ins for the two routines of the 1995 runtime library that these routines call. They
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

/* The library's 32-bit number to text, for base 10 only, which is all say_long asks for. */
__attribute__((weak)) void ltoa_rtl(long value, char *buffer, int radix)
{
    char reversed_digits[MOST_DIGITS];
    int digit_count = 0;
    unsigned long magnitude = value < 0 ? 0UL - (unsigned long)value : (unsigned long)value;
    char *out = buffer;

    (void)radix;
    do {
        reversed_digits[digit_count++] = (char)('0' + magnitude % 10);
        magnitude /= 10;
    } while (magnitude != 0);
    if (value < 0)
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
    { "text_close", run_text_close_cases },
    { "append_lbrace", run_append_lbrace_cases },
    { "append_rbrace", run_append_rbrace_cases },
    { "times_string", run_times_string_cases },
    { "append_newline", run_append_newline_cases },
    { "say_binary", run_say_binary_cases },
    { "append_number_padded", run_append_number_padded_cases },
};
const unsigned text_runner_count = sizeof text_runners / sizeof text_runners[0];

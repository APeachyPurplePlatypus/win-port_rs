/* held_text_lines.c -- oracle runner for the routine that reads a text held in memory a
 * line at a time.
 *
 * The runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layout is written above it. See oracle_support.h.
 */
#include "oracle_support.h"

extern char *read_line(char *text);

/* The reader's globals, which the oracle's globals lack. */
__attribute__((weak)) char *g_cursor;
__attribute__((weak)) char g_line[256];
__attribute__((weak)) char *g_line_text;

#define TEXT_COUNT 2
#define TEXT_BYTES 320
#define CALL_COUNT 10
#define NO_TEXT 0
#define RESULT_NONE 0
#define RESULT_LINE 1
#define RESULT_ELSEWHERE 2

static char texts[TEXT_COUNT][TEXT_BYTES];

static char *text_numbered(int number)
{
    return number == NO_TEXT ? 0 : texts[number - 1];
}

static i16 number_of_text(const char *text)
{
    int number;

    for (number = 1; number <= TEXT_COUNT; number++)
        if (text == texts[number - 1])
            return (i16)number;
    return NO_TEXT;
}

static i16 result_kind(const char *result)
{
    if (result == 0)
        return RESULT_NONE;
    return result == g_line ? RESULT_LINE : RESULT_ELSEWHERE;
}

/* Each case starts with no text read and every byte of the line buffer zero.
 * case: the bytes of the TEXT_COUNT texts, then for each of CALL_COUNT calls the text it
 *       asks for, NO_TEXT for none or the text's number from 1 (16-bit each)
 * answer: for each call, what the routine gave (RESULT_NONE, RESULT_LINE or
 *         RESULT_ELSEWHERE), the number of the text being read afterwards, how far into it
 *         the cursor stands (0 when no text is being read) (16-bit each), then every byte
 *         of the line buffer */
struct held_text_case {
    char texts[TEXT_COUNT][TEXT_BYTES];
    i16 calls[CALL_COUNT];
};

static void run_read_line_cases(void)
{
    struct held_text_case held;
    int call;

    while (read_exactly(&held, sizeof held)) {
        __builtin_memcpy(texts, held.texts, sizeof texts);
        g_line_text = 0;
        g_cursor = 0;
        __builtin_memset(g_line, 0, sizeof g_line);
        for (call = 0; call < CALL_COUNT; call++) {
            char *result = read_line(text_numbered(held.calls[call]));

            write_i16(result_kind(result));
            write_i16(number_of_text(g_line_text));
            write_i16(g_line_text == 0 ? 0 : (i16)(g_cursor - g_line_text));
            write_exactly(g_line, sizeof g_line);
        }
    }
}

const struct oracle_runner held_text_lines_runners[] = {
    { "read_line", run_read_line_cases },
};
const unsigned held_text_lines_runner_count =
    sizeof held_text_lines_runners / sizeof held_text_lines_runners[0];

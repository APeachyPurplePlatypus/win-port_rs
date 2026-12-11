/* text_lines.c -- oracle runner for the routine that reads a line of a file of text through
 * the system.
 *
 * The runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layout is written above it. See oracle_support.h.
 */
#include "oracle_support.h"

#define GIVEN_TEXT_BYTES 8
#define LINE_BYTES 16
#define UNTOUCHED_LINE_BYTE 0x5a

static struct {
    i16 handle;
    i16 writable;
    i16 most;
    i16 answer;
    char text[GIVEN_TEXT_BYTES];
} __attribute__((packed)) text_line_given;

static i16 noted_handle;
static i16 noted_most;

/* The system's line reader notes the file's handle and the most it was asked for, puts the
 * case's text where the line goes and answers the case's answer. */
__attribute__((weak)) int read_text_line(MSFile *file, char *line, int most)
{
    noted_handle = (i16)file->handle;
    noted_most = (i16)most;
    __builtin_memcpy(line, text_line_given.text, GIVEN_TEXT_BYTES);
    return text_line_given.answer;
}

/* The line holds UNTOUCHED_LINE_BYTE throughout.
 * case: the file's handle and whether it may be written, the most asked for, what the
 *       system answers (16-bit each), then the GIVEN_TEXT_BYTES bytes it puts in the line
 * answer: the routine's result, the handle and the most the system was given (16-bit each),
 *         then the LINE_BYTES bytes of the line */
static void run_read_text_line_1040_a89b_cases(void)
{
    char line[LINE_BYTES];
    MSFile file = { 0 };

    while (read_exactly(&text_line_given, sizeof text_line_given)) {
        __builtin_memset(line, UNTOUCHED_LINE_BYTE, sizeof line);
        file.handle = text_line_given.handle;
        file.writable = text_line_given.writable;
        noted_handle = 0;
        noted_most = 0;
        write_i16((i16)read_text_line_1040_a89b(&file, line, text_line_given.most));
        write_i16(noted_handle);
        write_i16(noted_most);
        write_exactly(line, sizeof line);
    }
}

const struct oracle_runner text_lines_runners[] = {
    { "read_text_line_1040_a89b", run_read_text_line_1040_a89b_cases },
};
const unsigned text_lines_runner_count =
    sizeof text_lines_runners / sizeof text_lines_runners[0];

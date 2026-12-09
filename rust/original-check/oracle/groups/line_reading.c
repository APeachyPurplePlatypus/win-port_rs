/* line_reading.c -- oracle runner for the routine that reads a file of text a line at a
 * time.
 *
 * The runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layout is written above it. See oracle_support.h.
 */
#include "oracle_support.h"

#define SCRIPT_BYTES 300
#define LINE_BYTES 260
#define UNTOUCHED_LINE_BYTE 0x5a

/* From files.c. */
extern void serve_reads_from(const unsigned char *bytes, int failing_read);
extern int scripted_reads_asked(void);

/* The line holds UNTOUCHED_LINE_BYTE throughout.
 * case: the number of the read that fails, counted from nought (16-bit), then the
 *       SCRIPT_BYTES bytes the file hands out in turn
 * answer: the routine's result (one byte), the reads asked (16-bit), then the LINE_BYTES
 *         bytes of the line */
static void run_read_line_1040_6141_cases(void)
{
    i16 failing_read;
    unsigned char script[SCRIPT_BYTES];
    char line[LINE_BYTES];
    MSFile file = { 0 };

    while (read_exactly(&failing_read, sizeof failing_read) &&
           read_exactly(script, sizeof script)) {
        __builtin_memset(line, UNTOUCHED_LINE_BYTE, sizeof line);
        serve_reads_from(script, failing_read);
        write_truth(read_line_1040_6141(line, &file));
        write_i16((i16)scripted_reads_asked());
        serve_reads_from(0, 0);
        write_exactly(line, sizeof line);
    }
}

const struct oracle_runner line_reading_runners[] = {
    { "read_line_1040_6141", run_read_line_1040_6141_cases },
};
const unsigned line_reading_runner_count =
    sizeof line_reading_runners / sizeof line_reading_runners[0];

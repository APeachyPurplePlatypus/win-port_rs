/* text_lines.c -- oracle runners for the routines that read lines of a file of text through
 * the system.
 *
 * The runners read fixed-size cases from standard input and write a fixed-size answer for
 * each; the layout is written above each. See oracle_support.h.
 */
#include "oracle_support.h"

#define SCRIPTED_LINES 6
#define SCRIPTED_TEXT_BYTES 0x100
#define LINE_BYTES 0x100
#define PARAGRAPH_BYTES 0x226
#define UNTOUCHED_BYTE 0x5a
#define PARAGRAPH_FILE_HANDLE 7

extern void read_text_paragraph(char *paragraph, void *file);

/* A line the system's line reader hands out: what it answers, then the text it puts where
 * the line goes, up to and with its zero byte. */
struct scripted_line {
    i16 answer;
    char text[SCRIPTED_TEXT_BYTES];
} __attribute__((packed));

static struct scripted_line script[SCRIPTED_LINES];
static int reads_asked;
static i16 noted_handle;
static i16 noted_most;

/* The system's line reader notes the file's handle and the most it was last asked for and
 * hands out the script's lines in turn; past the last it answers nought with an empty line. */
__attribute__((weak)) int read_text_line(MSFile *file, char *line, int most)
{
    const struct scripted_line *given;

    noted_handle = (i16)file->handle;
    noted_most = (i16)most;
    if (reads_asked >= SCRIPTED_LINES) {
        reads_asked++;
        line[0] = 0;
        return 0;
    }
    given = &script[reads_asked++];
    __builtin_memcpy(line, given->text, __builtin_strlen(given->text) + 1);
    return given->answer;
}

static void start_the_script(void)
{
    reads_asked = 0;
    noted_handle = 0;
    noted_most = 0;
}

static void write_what_the_reader_was_given(void)
{
    write_i16((i16)reads_asked);
    write_i16(noted_handle);
    write_i16(noted_most);
}

/* For a runner of another group whose routine reads lines of text: serves the
 * SCRIPTED_LINES lines of `lines`, laid out as the cases of read_text_paragraph give them. */
void serve_text_lines(const void *lines)
{
    __builtin_memcpy(script, lines, sizeof script);
    start_the_script();
}

/* For such a runner: writes the reads asked, the handle and the most the reader was last
 * given (16-bit each). */
void write_text_line_reads(void) { write_what_the_reader_was_given(); }

/* The line holds UNTOUCHED_BYTE throughout.
 * case: the file's handle and whether it may be written, the most asked for (16-bit each),
 *       then the one line of the script
 * answer: the routine's result (16-bit), the reads asked, the handle and the most the reader
 *         was last given (16-bit each), then the LINE_BYTES bytes of the line */
static void run_read_text_line_1040_a89b_cases(void)
{
    struct {
        i16 handle;
        i16 writable;
        i16 most;
    } __attribute__((packed)) given;
    char line[LINE_BYTES];
    MSFile file = { 0 };

    while (read_exactly(&given, sizeof given) && read_exactly(script, sizeof script[0])) {
        __builtin_memset(line, UNTOUCHED_BYTE, sizeof line);
        file.handle = given.handle;
        file.writable = given.writable;
        start_the_script();
        write_i16((i16)read_text_line_1040_a89b(&file, line, given.most));
        write_what_the_reader_was_given();
        write_exactly(line, sizeof line);
    }
}

/* The file's handle is PARAGRAPH_FILE_HANDLE, and the paragraph holds UNTOUCHED_BYTE
 * throughout.
 * case: the SCRIPTED_LINES lines of the script
 * answer: the reads asked, the handle and the most the reader was last given (16-bit each),
 *         then the PARAGRAPH_BYTES bytes of the paragraph */
static void run_read_text_paragraph_cases(void)
{
    char paragraph[PARAGRAPH_BYTES];
    MSFile file = { 0 };

    file.handle = PARAGRAPH_FILE_HANDLE;
    while (read_exactly(script, sizeof script)) {
        __builtin_memset(paragraph, UNTOUCHED_BYTE, sizeof paragraph);
        start_the_script();
        read_text_paragraph(paragraph, &file);
        write_what_the_reader_was_given();
        write_exactly(paragraph, sizeof paragraph);
    }
}

const struct oracle_runner text_lines_runners[] = {
    { "read_text_line_1040_a89b", run_read_text_line_1040_a89b_cases },
    { "read_text_paragraph", run_read_text_paragraph_cases },
};
const unsigned text_lines_runner_count =
    sizeof text_lines_runners / sizeof text_lines_runners[0];

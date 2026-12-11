/* data_files.c -- oracle runners for opening the game's data files as streams.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

typedef unsigned int far_ref;

#define PART_BYTES 8
#define MODE_BYTES 4
#define NOTED_PATH_BYTES 24

/* The window-closing group's stand-in for the runtime library's routine that closes a
 * file. */
extern i16 files_closed;
extern FILE *last_file_closed;

static far_ref stream_to_give;
static unsigned char streams_opened;
static char noted_path[NOTED_PATH_BYTES];
static char noted_mode[MODE_BYTES];

static void copy_text(char *destination, const char *text, int byte_count)
{
    int place;

    __builtin_memset(destination, 0, byte_count);
    for (place = 0; place < byte_count - 1 && text[place] != 0; place++)
        destination[place] = text[place];
}

/* A stand-in for the runtime library's routine that opens a file as a stream: notes the
 * path and the mode and gives the case's stream. */
__attribute__((weak)) FILE *fopen_rtl(char *name, char *mode)
{
    streams_opened++;
    copy_text(noted_path, name, NOTED_PATH_BYTES);
    copy_text(noted_mode, mode, MODE_BYTES);
    return (FILE *)stream_to_give;
}

/* case: one byte that says whether the data folder is used, the folder's PART_BYTES bytes,
 *       the file name's PART_BYTES bytes, and the stream the system gives (32-bit)
 * answer, for both routines: how many streams were opened and closed (one byte each), the
 *       path and the mode the stream was opened with (NOTED_PATH_BYTES and MODE_BYTES bytes,
 *       ended by zero bytes), and the last stream closed (32-bit) */
struct data_file_case {
    unsigned char is_folder_used;
    char folder[PART_BYTES];
    char file_name[PART_BYTES];
    far_ref stream;
} __attribute__((packed));

static int read_data_file_case(struct data_file_case *given)
{
    if (!read_exactly(given, sizeof *given))
        return 0;
    g_use_data_dir = given->is_folder_used;
    __builtin_memcpy(g_data_dir, given->folder, PART_BYTES);
    stream_to_give = given->stream;
    streams_opened = 0;
    files_closed = 0;
    last_file_closed = 0;
    __builtin_memset(noted_path, 0, sizeof noted_path);
    __builtin_memset(noted_mode, 0, sizeof noted_mode);
    return 1;
}

static void write_stream_calls(void)
{
    unsigned char closed = (unsigned char)files_closed;
    far_ref last_closed = (far_ref)last_file_closed;

    write_exactly(&streams_opened, 1);
    write_exactly(&closed, 1);
    write_exactly(noted_path, sizeof noted_path);
    write_exactly(noted_mode, sizeof noted_mode);
    write_exactly(&last_closed, sizeof last_closed);
}

/* case: as above, then the mode's MODE_BYTES bytes, ended by a zero byte
 * answer: as above, then the stream the routine gives (32-bit) */
static void run_open_data_file_cases(void)
{
    struct data_file_case given;
    char mode[MODE_BYTES];

    while (read_data_file_case(&given) && read_exactly(mode, sizeof mode)) {
        far_ref stream = (far_ref)open_data_file(given.file_name, mode);

        write_stream_calls();
        write_exactly(&stream, sizeof stream);
    }
}

/* answer: as above, then what the routine gives (16-bit) */
static void run_file_exists_cases(void)
{
    struct data_file_case given;

    while (read_data_file_case(&given)) {
        i16 answer = (i16)file_exists(given.file_name);

        write_stream_calls();
        write_i16(answer);
    }
}

const struct oracle_runner data_files_runners[] = {
    { "open_data_file", run_open_data_file_cases },
    { "file_exists", run_file_exists_cases },
};
const unsigned data_files_runner_count = sizeof data_files_runners / sizeof data_files_runners[0];

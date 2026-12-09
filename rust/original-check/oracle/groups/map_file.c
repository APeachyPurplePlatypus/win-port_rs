/* map_file.c -- oracle runner for the routine that reads a map from its file.
 *
 * The runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layout is written above it. See oracle_support.h.
 */
#include "oracle_support.h"

#define PLANE_COUNT 3
#define PLANE_BYTES 64
#define FILE_BYTES 256
#define NAME_BYTES 20
#define PLANE_PATTERN_SALT 331
#define MAP_CELLS_NOT_SET 0x5a5a5a5a
#define MAP_ERROR_NOT_SET 0x77

/* From files.c. */
extern void answer_file_calls_with(i32 answer);
extern void write_file_calls_noted(void);
extern void serve_reads_from(const unsigned char *bytes, int failing_read);
extern int scripted_reads_asked(void);

extern int load_map_file(void);

static unsigned char planes[PLANE_COUNT][PLANE_BYTES];

static struct {
    i16 open_answer;
    i16 failing_read;
    i16 map_version;
    i16 map_width;
    i16 map_height;
    char name[NAME_BYTES];
    unsigned char file[FILE_BYTES];
} __attribute__((packed)) given;

/* Before each case the planes hold their pattern, the count of squares and the step that
 * failed hold values no case gives, and every call on the file system but the reads answers
 * the case's answer to opening the file.
 * case: the answer to opening the file, the number of the read that fails (counted from
 *       nought), the version read before, the map's width and height before (16-bit
 *       each), the name of the map file (NAME_BYTES bytes), the file's FILE_BYTES bytes
 * answer: what the routine gives, the step that failed, the map's width and height, the
 *         version (16-bit each), the count of squares (32-bit), the planes' bytes, how many
 *         reads were asked (16-bit), then what the other calls on files left noted (see
 *         files.c) */
static void run_load_map_file_cases(void)
{
    i16 result;

    while (read_exactly(&given, sizeof given)) {
        fill_with_pattern(planes, sizeof planes, PLANE_PATTERN_SALT);
        g_plane0 = planes[0];
        g_plane1 = planes[1];
        g_plane2 = planes[2];
        g_map_cells = MAP_CELLS_NOT_SET;
        g_map_load_error = MAP_ERROR_NOT_SET;
        g_map_version = given.map_version;
        g_map_size.w = given.map_width;
        g_map_size.h = given.map_height;
        __builtin_memset(g_map_file_name, 0, NAME_BYTES);
        __builtin_memcpy(g_map_file_name, given.name, NAME_BYTES);
        answer_file_calls_with(given.open_answer);
        serve_reads_from(given.file, given.failing_read);

        result = (i16)load_map_file();

        write_i16(result);
        write_i16((i16)g_map_load_error);
        write_i16(g_map_size.w);
        write_i16(g_map_size.h);
        write_i16(g_map_version);
        write_exactly(&g_map_cells, 4);
        write_exactly(planes, sizeof planes);
        write_i16((i16)scripted_reads_asked());
        serve_reads_from(0, 0);
        write_file_calls_noted();
    }
}

const struct oracle_runner map_file_runners[] = {
    { "load_map_file", run_load_map_file_cases },
};
const unsigned map_file_runner_count = sizeof map_file_runners / sizeof map_file_runners[0];

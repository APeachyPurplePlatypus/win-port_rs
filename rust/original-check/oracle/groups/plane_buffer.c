/* plane_buffer.c -- oracle runners for the routines that read, write and fill one plane of
 * the map by the handle of its block of memory.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 *
 * The plane is PLANE_BYTES bytes under handle PLANE_HANDLE, filled before each case so that
 * every byte depends on its position.
 */
#include "oracle_support.h"

#define PLANE_BYTES 4176
#define PLANE_HANDLE 1
#define PLANE_PATTERN_SALT 97

static unsigned char plane[PLANE_BYTES];
static long bytes_the_system_reports;

/* A stand-in for the system's answer to how long a block of memory is. */
__attribute__((weak)) long MSBlockSize(int handle)
{
    (void)handle;
    return bytes_the_system_reports;
}

/* A stand-in for the 1995 runtime library's routine that fills memory. */
__attribute__((weak)) void *memset_rtl(void *memory, int value, unsigned count)
{
    return __builtin_memset(memory, value, count);
}

static void prepare_plane(int width)
{
    fill_with_pattern(plane, sizeof plane, PLANE_PATTERN_SALT);
    memory_by_handle[PLANE_HANDLE] = plane;
    g_map_size.w = width;
}

/* case:   the map's width, the column, the row and the byte to write (16-bit each)
 * answer: the plane's bytes afterwards */
static void run_buffer_put_cases(void)
{
    i16 arguments[4];

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_plane(arguments[0]);
        buffer_put(PLANE_HANDLE, arguments[1], arguments[2], (char)arguments[3]);
        write_exactly(plane, sizeof plane);
    }
}

/* case:   the map's width, the column and the row (16-bit each)
 * answer: what the routine gives (one byte) */
static void run_buffer_get_cases(void)
{
    i16 arguments[3];
    unsigned char result;

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_plane(arguments[0]);
        result = buffer_get(PLANE_HANDLE, arguments[1], arguments[2]);
        write_exactly(&result, sizeof result);
    }
}

/* case:   how long the system says the plane's block is, and the byte to fill it with
 *         (16-bit each)
 * answer: the plane's bytes afterwards */
static void run_buffer_fill_cases(void)
{
    i16 arguments[2];

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_plane(0);
        bytes_the_system_reports = arguments[0];
        buffer_fill(PLANE_HANDLE, (char)arguments[1]);
        write_exactly(plane, sizeof plane);
    }
}

/* case:   the map's width, the column, the row, how many bytes of a row and how many rows
 *         to fill, and the byte to fill them with (16-bit each)
 * answer: the plane's bytes afterwards */
static void run_buffer_rect_fill_cases(void)
{
    i16 arguments[6];

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_plane(arguments[0]);
        buffer_rect_fill(PLANE_HANDLE, arguments[1], arguments[2], (unsigned short)arguments[3],
                         arguments[4], (char)arguments[5]);
        write_exactly(plane, sizeof plane);
    }
}

/* case:   the map's width, the column, the row, how many bytes across and how many rows
 *         down the box is, and the byte to draw it in (16-bit each)
 * answer: the plane's bytes afterwards */
static void run_buffer_draw_box_cases(void)
{
    i16 arguments[6];

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_plane(arguments[0]);
        buffer_draw_box(PLANE_HANDLE, arguments[1], arguments[2], arguments[3], arguments[4],
                        (char)arguments[5]);
        write_exactly(plane, sizeof plane);
    }
}

const struct oracle_runner plane_buffer_runners[] = {
    { "buffer_put", run_buffer_put_cases },
    { "buffer_get", run_buffer_get_cases },
    { "buffer_fill", run_buffer_fill_cases },
    { "buffer_rect_fill", run_buffer_rect_fill_cases },
    { "buffer_draw_box", run_buffer_draw_box_cases },
};
const unsigned plane_buffer_runner_count =
    sizeof plane_buffer_runners / sizeof plane_buffer_runners[0];

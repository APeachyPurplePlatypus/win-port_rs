/* portrait_row.c -- oracle runner for the routine that finds which of a colony's people has
 * the portrait under a point of the colony screen's row of people.
 *
 * The runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layout is written above it. See oracle_support.h.
 */
#include "oracle_support.h"

extern int WhichColonist(int px, int unused1);

/* The pictures, which the oracle's globals lack. */
__attribute__((weak)) Sprite g_icon_sprites[0x84];
/* The colony screen's globals, which the oracle's globals lack. */
__attribute__((weak)) int g_tile_colonists;
__attribute__((weak)) signed char g_portrait_gap;

#define PICTURE_COUNT 0x84
#define PEOPLE_INSIDE 8
#define UNITS_ON_SQUARE 4
#define COLONIST_JOB 19
#define NO_UNIT (-1)

/* The first colony record is current, and every byte of it the case does not give is zero.
 * The first UNITS_ON_SQUARE units stand on its square, each on the next, all of unit type 0,
 * whose job is COLONIST_JOB; every other byte of them is zero.
 * case: the byte the colony's population holds, how many colonists stand on the square, the
 *       spacing byte, the position asked about (16-bit each), the job and the speciality of
 *       the first PEOPLE_INSIDE people inside (one byte each), the speciality of each unit on
 *       the square (one signed byte each), then the right edge of each picture's drawn area,
 *       whose left edge is 0 (16-bit each)
 * answer: the routine's result (16-bit) */
struct portrait_row_case {
    i16 population, square_colonists, gap, across;
    unsigned char jobs[PEOPLE_INSIDE];
    unsigned char specialties[PEOPLE_INSIDE];
    signed char square_specialties[UNITS_ON_SQUARE];
    i16 picture_right_edges[PICTURE_COUNT];
};

static void set_up_portrait_row_case(const struct portrait_row_case *row)
{
    int index;

    __builtin_memset(&g_colonies[0], 0, sizeof(Colony));
    g_cur_colony_rec = &g_colonies[0];
    g_cur_colony_rec->pop = (signed char)row->population;
    for (index = 0; index < PEOPLE_INSIDE; index++) {
        g_cur_colony_rec->jobs[index] = row->jobs[index];
        g_cur_colony_rec->spec[index] = row->specialties[index];
    }
    g_tile_first_unit = 0;
    __builtin_memset(g_units, 0, UNITS_ON_SQUARE * sizeof(Unit));
    for (index = 0; index < UNITS_ON_SQUARE; index++) {
        g_units[index].link2 = index + 1 < UNITS_ON_SQUARE ? index + 1 : NO_UNIT;
        g_units[index].spec = row->square_specialties[index];
    }
    g_unit_type_class[0] = COLONIST_JOB;
    g_tile_colonists = row->square_colonists;
    g_portrait_gap = (signed char)row->gap;
    __builtin_memset(g_icon_sprites, 0, sizeof g_icon_sprites);
    for (index = 0; index < PICTURE_COUNT; index++)
        g_icon_sprites[index].area.right = row->picture_right_edges[index];
}

static void run_WhichColonist_cases(void)
{
    struct portrait_row_case row;

    while (read_exactly(&row, sizeof row)) {
        set_up_portrait_row_case(&row);
        write_i16(WhichColonist(row.across, 0));
    }
}

const struct oracle_runner portrait_row_runners[] = {
    { "WhichColonist", run_WhichColonist_cases },
};
const unsigned portrait_row_runner_count =
    sizeof portrait_row_runners / sizeof portrait_row_runners[0];

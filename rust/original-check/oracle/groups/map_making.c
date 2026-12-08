/* map_making.c -- oracle runners for the steps that make a new map.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define PLANE_BYTES 4176
#define TERRAIN_HANDLE 1
#define TERRAIN_PATTERN_SALT 89
#define OCEAN 0x19
/* What the pattern's bytes are changed to where they would be water, so that a case alone
 * says where water is. */
#define NOT_OCEAN 0x18

static unsigned char terrain[PLANE_BYTES];

static unsigned char *square(int width, int x, int y) { return &terrain[y * width + x]; }

/* Before each case no square is water but the corners the case names.
 * case:   the map's width and height, the column and the row; then, for the squares at the
 *         north-west, south-west, north-east and south-east corners of that square,
 *         whether each is water (16-bit each)
 * answer: what the routine gives (16-bit) and the terrain's bytes afterwards */
static void run_ocean_cases(void)
{
    struct {
        i16 size[2];
        i16 place[2];
        i16 is_corner_water[4];
    } given;
    static const int corner_across[4] = { -1, -1, 1, 1 };
    static const int corner_down[4] = { -1, 1, -1, 1 };
    int position;
    int corner;

    while (read_exactly(&given, sizeof given)) {
        fill_with_pattern(terrain, sizeof terrain, TERRAIN_PATTERN_SALT);
        for (position = 0; position < PLANE_BYTES; position++)
            if (terrain[position] == OCEAN)
                terrain[position] = NOT_OCEAN;
        for (corner = 0; corner < 4; corner++)
            if (given.is_corner_water[corner])
                *square(given.size[0], given.place[0] + corner_across[corner],
                        given.place[1] + corner_down[corner]) = OCEAN;
        memory_by_handle[TERRAIN_HANDLE] = terrain;
        g_plane0_handle = TERRAIN_HANDLE;
        g_map_size.w = given.size[0];
        g_map_size.h = given.size[1];
        write_i16(ocean(given.place[0], given.place[1]));
        write_exactly(terrain, sizeof terrain);
    }
}

const struct oracle_runner map_making_runners[] = {
    { "ocean", run_ocean_cases },
};
const unsigned map_making_runner_count =
    sizeof map_making_runners / sizeof map_making_runners[0];

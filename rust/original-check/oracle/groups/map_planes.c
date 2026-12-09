/* map_planes.c -- oracle runners for the routines that read and change the map's four planes
 * of one byte for each square, and for routines about the units and the places on it.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define PLANE_COUNT 4
#define PLANE_BYTES 4176
#define MAP_PLANE_PATTERN_SALT 211

extern unsigned char map_get(int x, int y);
extern unsigned char feature_get(int x, int y);
extern unsigned char continent_get(int x, int y);
extern unsigned char continent_at(int x, int y);
extern unsigned char site_get(int x, int y);
extern unsigned char *map_loc(int x, int y);
extern unsigned char *feature_loc(int x, int y);
extern unsigned char *continent_loc(int x, int y);
extern unsigned char *site_loc(int x, int y);
extern void feature_set(int x, int y, int mask, int on);
extern int map_plane1_test_bits(int x, int y, unsigned char mask);
extern void square_region_set(int x, int y, int region);
extern void site_routine(void);
extern int terrain_is_ocean(int x, int y);
extern int land_region_at(int x, int y);
extern int terrain_at(int x, int y);
extern char owner_of(int x, int y);
extern int stack_check(int unit, int kind);
extern int get_unit_region(int u);
extern void pick_up_unit(int u);
extern int find_close_colony(int x, int y, int nation, int land);
extern int find_close_village(int x, int y, int nation, int land);
extern int is_city(int x, int y);
extern int is_colony(int x, int y);
extern int is_village(int x, int y);
extern int is_unit(int x, int y);
extern int is_hostile(int x, int y, int me);
extern int is_forest(int x, int y);
extern void owner_set(int x, int y, int n);
extern int lost_city_at(int x, int y);
extern int find_village(int x, int y);
extern void move_to_bottom(int u);
extern void delete_unit(int u);
extern void intern(int nation);
extern void kill_stack(int u);
extern void blow_fake_unit(void);
extern int cargo_check(int u, int need, int last_ship);
extern int is_anything(int x, int y);
extern int get_valid_square(int corner_x, int y0, int *px, int *py, int want);
extern int which_move(int dx, int dy);
extern int field_index(int x, int y);
extern int in_view(int x, int y, int nation);
extern int water_access(int x, int y);
extern int zoc_4(int x, int y, int nation);
extern int resource_bonus(int resource, int goods);
extern int resource_at(int x, int y);
extern int region_build_factor(int nation, int region);
extern void set_course_for_europe(int u);
extern int get_voyage_delay(int u, int tile_x, int unused1);
extern char get_field(int x, int y);
extern int colonist_find(char colonist, int *px, int *py);
extern int colony_owns_tile(int x, int y);
extern int eligible_to_build(int item);
extern int count_eligible_builds(void);
extern int nth_eligible_build(int nth);
extern int get_indian(int x, int y);
extern int get_spotting(int x, int y, int nation);
extern void set_indian(int x, int y, int bits);
extern void unfortify(int nation, int owner);
extern void possibly_spot_stack(int u);
extern int zoc(int x, int y, int n);
extern int try_to_build(int item);
extern void map_init(void);
extern int create_village(int nation, int x, int y);
extern int compute_yield(int col, int row, int *kind_out, int flag);

__attribute__((weak)) MapSize g_map_size;
__attribute__((weak)) unsigned char g_nation_unit_count[EUROPEAN_NATION_COUNT];
__attribute__((weak)) i16 g_scenery_seed;
__attribute__((weak)) signed char g_dir_dx[9];
__attribute__((weak)) signed char g_dir_dy[9];
__attribute__((weak)) signed char g_ring_dx[21];
__attribute__((weak)) signed char g_ring_dy[21];
__attribute__((weak)) int g_ocean_x;
__attribute__((weak)) int g_ocean_y;
__attribute__((weak)) int g_foreign_owner;
__attribute__((weak)) int g_terrain_bonus[32];
__attribute__((weak)) i16 g_region_size[16];
__attribute__((weak)) unsigned char g_region_settlements[16];
__attribute__((weak)) unsigned char g_region_colony_count[EUROPEAN_NATION_COUNT][16];
__attribute__((weak)) unsigned char g_nation_ship_count[EUROPEAN_NATION_COUNT];
__attribute__((weak)) unsigned char g_nation_ships_in_transit[EUROPEAN_NATION_COUNT];

static unsigned char planes[PLANE_COUNT][PLANE_BYTES];

/* Every plane holds its pattern, the pattern of plane N salted with the shared salt plus N.
 * A plane the case leaves unlocked has no pointer yet, so the routine locks it itself. */
static void prepare_planes(int width, int height, int are_locked)
{
    int plane;

    for (plane = 0; plane < PLANE_COUNT; plane++)
        fill_with_pattern(planes[plane], PLANE_BYTES, MAP_PLANE_PATTERN_SALT + (unsigned)plane);
    g_map_size.w = width;
    g_map_size.h = height;
    for (plane = 0; plane < PLANE_COUNT; plane++)
        memory_by_handle[plane + 1] = planes[plane];
    g_plane0_handle = 1;
    g_plane1_handle = 2;
    g_plane2_handle = 3;
    g_plane3_handle = 4;
    g_plane0 = are_locked ? planes[0] : 0;
    g_plane1 = are_locked ? planes[1] : 0;
    g_plane2 = are_locked ? planes[2] : 0;
    g_plane3 = are_locked ? planes[3] : 0;
}

#define MAP_CELLS_NOT_SET 0x5a5a5a5a

/* The planes are locked and hold their patterns; the count of squares is MAP_CELLS_NOT_SET.
 * case: the map's width and height (16-bit each)
 * answer: the routine's result, the map's width and height (16-bit each), the count of
 *         squares (32-bit), then every byte of the four planes */
static void run_map_alloc_cases(void)
{
    i16 arguments[2];
    i32 map_cells;

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_planes(0, 0, 1);
        g_map_cells = MAP_CELLS_NOT_SET;
        write_i16(map_alloc(arguments[0], arguments[1]));
        write_i16(g_map_size.w);
        write_i16(g_map_size.h);
        map_cells = (i32)g_map_cells;
        write_exactly(&map_cells, sizeof map_cells);
        write_exactly(planes, sizeof planes);
    }
}

/* case: the map's width and height, the column, the row, whether the planes are already
 *       locked (16-bit each)
 * answer: the routine's result (one byte) */
static void run_square_reader_cases(unsigned char (*read_square)(int, int))
{
    i16 arguments[5];
    unsigned char result;

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_planes(arguments[0], arguments[1], arguments[4]);
        result = read_square(arguments[2], arguments[3]);
        write_exactly(&result, sizeof result);
    }
}

static void run_map_get_cases(void) { run_square_reader_cases(map_get); }
static void run_feature_get_cases(void) { run_square_reader_cases(feature_get); }
static void run_continent_get_cases(void) { run_square_reader_cases(continent_get); }
static void run_continent_at_cases(void) { run_square_reader_cases(continent_at); }
static void run_site_get_cases(void) { run_square_reader_cases(site_get); }

/* case: as for the readers
 * answer: how far into its plane the routine's result points (32-bit) */
static void run_square_pointer_cases(unsigned char *(*point_at_square)(int, int), int plane)
{
    i16 arguments[5];
    i32 position;

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_planes(arguments[0], arguments[1], arguments[4]);
        position = (i32)(point_at_square(arguments[2], arguments[3]) - planes[plane]);
        write_exactly(&position, sizeof position);
    }
}

static void run_map_loc_cases(void) { run_square_pointer_cases(map_loc, 0); }
static void run_feature_loc_cases(void) { run_square_pointer_cases(feature_loc, 1); }
static void run_continent_loc_cases(void) { run_square_pointer_cases(continent_loc, 2); }
static void run_site_loc_cases(void) { run_square_pointer_cases(site_loc, 3); }

/* case: the map's width and height, the column, the row, the bits, whether to set them
 *       (16-bit each)
 * answer: the feature plane's bytes afterwards */
static void run_feature_set_cases(void)
{
    i16 arguments[6];

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_planes(arguments[0], arguments[1], 1);
        feature_set(arguments[2], arguments[3], arguments[4], arguments[5]);
        write_exactly(planes[1], PLANE_BYTES);
    }
}

/* case: the map's width and height, the column, the row, the bits (16-bit each)
 * answer: one byte of truth */
static void run_map_plane1_test_bits_cases(void)
{
    i16 arguments[5];

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_planes(arguments[0], arguments[1], 1);
        write_truth(map_plane1_test_bits(arguments[2], arguments[3],
                                         (unsigned char)arguments[4]));
    }
}

/* case: the map's width and height, the column, the row, the region (16-bit each)
 * answer: the continent plane's bytes afterwards */
static void run_square_region_set_cases(void)
{
    i16 arguments[5];

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_planes(arguments[0], arguments[1], 1);
        square_region_set(arguments[2], arguments[3], arguments[4]);
        write_exactly(planes[2], PLANE_BYTES);
    }
}

/* site_routine takes nothing and changes nothing, so all this shows is that it returns.
 * case: one byte
 * answer: the same byte, written after the call */
static void run_site_routine_cases(void)
{
    unsigned char marker;

    while (read_exactly(&marker, sizeof marker)) {
        site_routine();
        write_exactly(&marker, sizeof marker);
    }
}

/* Puts the case's terrain byte on the case's square when the square is on the map. */
static void prepare_terrain_case(const i16 *arguments)
{
    prepare_planes(arguments[0], arguments[1], 1);
    if (arguments[2] >= 0 && arguments[2] < arguments[0] && arguments[3] >= 0
        && arguments[3] < arguments[1])
        planes[0][arguments[2] + arguments[3] * arguments[0]] = (unsigned char)arguments[4];
}

/* case: the map's width and height, the column, the row, the square's terrain byte (16-bit
 *       each)
 * answer: one byte of truth */
static void run_terrain_is_ocean_cases(void)
{
    i16 arguments[5];

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_terrain_case(arguments);
        write_truth(terrain_is_ocean(arguments[2], arguments[3]));
    }
}

/* case: as for terrain_is_ocean
 * answer: the routine's result (16-bit) */
static void run_land_region_at_cases(void)
{
    i16 arguments[5];

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_terrain_case(arguments);
        write_i16(land_region_at(arguments[2], arguments[3]));
    }
}

/* case: as for terrain_is_ocean
 * answer: the routine's result (16-bit) */
static void run_terrain_at_cases(void)
{
    i16 arguments[5];

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_terrain_case(arguments);
        write_i16(terrain_at(arguments[2], arguments[3]));
    }
}

static unsigned char owner_of_as_byte(int x, int y)
{
    return (unsigned char)owner_of(x, y);
}

static void run_owner_of_cases(void) { run_square_reader_cases(owner_of_as_byte); }

#define SMALL_MAP_WIDTH 8
#define SMALL_MAP_HEIGHT 8
#define SMALL_MAP_BYTES (SMALL_MAP_WIDTH * SMALL_MAP_HEIGHT)

/* Makes the map the small one, with the given bytes for its terrain and its continents. */
static void prepare_small_map(const unsigned char *terrain, const unsigned char *continents)
{
    prepare_planes(SMALL_MAP_WIDTH, SMALL_MAP_HEIGHT, 1);
    __builtin_memcpy(planes[0], terrain, SMALL_MAP_BYTES);
    __builtin_memcpy(planes[2], continents, SMALL_MAP_BYTES);
}

#define STACK_UNIT_COUNT 8
#define UNIT_TYPE_COUNT 24
#define FATHER_BYTES 4
#define COMBAT_SIDE_COUNT 2

struct stack_unit {
    i16 above;
    i16 below;
    unsigned char x;
    unsigned char y;
    unsigned char type;
    unsigned char owner_and_flags;
    unsigned char condition;
    unsigned char cargo_count;
    unsigned char specialty;
    unsigned char unused;
};

/* The start of every case about a square's units on the small map: every byte of the first
 * STACK_UNIT_COUNT units that the case does not give is zero.
 *   the small map's terrain and its continents; for each of the first STACK_UNIT_COUNT
 *   units the units above and below it (16-bit each), its column, row, type, owner and
 *   flags, condition flags, cargo count and specialty and one unused byte; the attack,
 *   defence, cargo slots and hammers of every unit type (one byte each); each European
 *   nation's father bits */
struct stack_case {
    unsigned char terrain[SMALL_MAP_BYTES];
    unsigned char continents[SMALL_MAP_BYTES];
    struct stack_unit units[STACK_UNIT_COUNT];
    unsigned char type_attack[UNIT_TYPE_COUNT];
    unsigned char type_defence[UNIT_TYPE_COUNT];
    unsigned char type_holds[UNIT_TYPE_COUNT];
    unsigned char type_hammers[UNIT_TYPE_COUNT];
    unsigned char father_bits[EUROPEAN_NATION_COUNT][FATHER_BYTES];
};

static int read_stack_case(struct stack_case *stack_case)
{
    int index;

    if (!read_exactly(stack_case, sizeof *stack_case))
        return 0;
    prepare_small_map(stack_case->terrain, stack_case->continents);
    __builtin_memset(g_units, 0, STACK_UNIT_COUNT * sizeof(Unit));
    for (index = 0; index < STACK_UNIT_COUNT; index++) {
        const struct stack_unit *given = &stack_case->units[index];
        Unit *unit = &g_units[index];

        unit->link = given->above;
        unit->link2 = given->below;
        unit->x = given->x;
        unit->y = given->y;
        unit->type = given->type;
        unit->flags = given->owner_and_flags;
        unit->flags2 = given->condition;
        unit->cargo_count = given->cargo_count;
        unit->spec = (char)given->specialty;
    }
    for (index = 0; index < UNIT_TYPE_COUNT; index++) {
        g_unit_types[index].attack = stack_case->type_attack[index];
        g_unit_types[index].defence = stack_case->type_defence[index];
        g_unit_types[index].holds = stack_case->type_holds[index];
        g_unit_types[index].hammers = stack_case->type_hammers[index];
    }
    for (index = 0; index < EUROPEAN_NATION_COUNT; index++)
        __builtin_memcpy(g_nations[index].father_bits, stack_case->father_bits[index],
                         FATHER_BYTES);
    return 1;
}

/* Before each case nothing is noted about either side of a fight.
 * case: a stack case, the unit, the tally (16-bit each)
 * answer: the routine's result, then what is noted about each side: both flag words and
 *         both base strengths (16-bit each) */
static void run_stack_check_cases(void)
{
    struct stack_case stack_case;
    i16 arguments[2];
    int side;

    while (read_stack_case(&stack_case) && read_exactly(arguments, sizeof arguments)) {
        for (side = 0; side < COMBAT_SIDE_COUNT; side++) {
            g_combat_flags[side] = 0;
            g_combat_str[side] = 0;
        }
        write_i16(stack_check(arguments[0], arguments[1]));
        for (side = 0; side < COMBAT_SIDE_COUNT; side++)
            write_i16(g_combat_flags[side]);
        for (side = 0; side < COMBAT_SIDE_COUNT; side++)
            write_i16(g_combat_str[side]);
    }
}

/* case: a stack case, the unit, then the width and the height the map is given in place of
 *       the small map's, the planes staying as they are (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_get_unit_region_cases(void)
{
    struct stack_case stack_case;
    i16 arguments[3];

    while (read_stack_case(&stack_case) && read_exactly(arguments, sizeof arguments)) {
        g_map_size.w = arguments[1];
        g_map_size.h = arguments[2];
        write_i16(get_unit_region(arguments[0]));
    }
}

/* case: a stack case, the unit (16-bit)
 * answer: every byte of the first STACK_UNIT_COUNT units, then the small map's part of the
 *         feature plane */
static void run_pick_up_unit_cases(void)
{
    struct stack_case stack_case;
    i16 unit;

    while (read_stack_case(&stack_case) && read_exactly(&unit, sizeof unit)) {
        pick_up_unit(unit);
        write_exactly(g_units, STACK_UNIT_COUNT * sizeof(Unit));
        write_exactly(planes[1], SMALL_MAP_BYTES);
    }
}

#define LISTED_PLACE_COUNT 6
#define NOT_SET 0x5a5a
#define SETTLEMENT_RECORD_BEFORE 3
#define TRIBE_BEFORE 5

struct place {
    unsigned char x;
    unsigned char y;
    unsigned char owner;
    unsigned char status;
};

/* The start of both cases about the nearest place:
 *   the small map's terrain and its continents; the column, row, owner and status of each
 *   of the first LISTED_PLACE_COUNT places (one byte each); how many places exist, the
 *   square's column and row, the nation, the body of land, the viewing nation (16-bit
 *   each); who controls each European nation (one byte each) */
struct nearest_case {
    unsigned char terrain[SMALL_MAP_BYTES];
    unsigned char continents[SMALL_MAP_BYTES];
    struct place places[LISTED_PLACE_COUNT];
    i16 count;
    i16 x;
    i16 y;
    i16 nation;
    i16 land;
    i16 view_nation;
    signed char controls[EUROPEAN_NATION_COUNT];
};

static int read_nearest_case(struct nearest_case *nearest_case)
{
    int nation;

    if (!read_exactly(nearest_case, sizeof *nearest_case))
        return 0;
    prepare_small_map(nearest_case->terrain, nearest_case->continents);
    g_game.view_nation = nearest_case->view_nation;
    for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++)
        g_nation_text[nation].control = nearest_case->controls[nation];
    g_nearest_dist = NOT_SET;
    return 1;
}

/* Before each case the distance holds NOT_SET and the grid marks are flagged done.
 * case: a nearest case, its places being colonies
 * answer: the routine's result, the distance noted, the colony number remembered, the
 *         colony record chosen (16-bit each), whether it is the viewing player's, whether
 *         the grid marks are still flagged done (one byte each) */
static void run_find_close_colony_cases(void)
{
    struct nearest_case nearest_case;
    int index;

    while (read_nearest_case(&nearest_case)) {
        g_game.colony_count = nearest_case.count;
        for (index = 0; index < LISTED_PLACE_COUNT; index++) {
            g_colonies[index].x = nearest_case.places[index].x;
            g_colonies[index].y = nearest_case.places[index].y;
            g_colonies[index].nation = nearest_case.places[index].owner;
            g_colonies[index].status = nearest_case.places[index].status;
        }
        g_grid_marks_done = 1;
        write_i16(find_close_colony(nearest_case.x, nearest_case.y, nearest_case.nation,
                                    nearest_case.land));
        write_i16(g_nearest_dist);
        write_i16(g_cur_colony_idx);
        write_i16((int)(g_cur_colony_rec - g_colonies));
        write_truth(g_cur_colony_is_players);
        write_truth(g_grid_marks_done);
    }
}

#define SETTLER_UNIT 2
#define POWER_COUNT 4

/* What unit_build_factor reads besides a nearest case: the unit's kind and speciality (one
 * byte each); the count of turns and the count the nation's record keeps as `founded`
 * (16-bit each); then for each power its colonies, its colonists, its ships' holds (one
 * byte each), its colonies with room (one signed byte), its average colony size (16-bit)
 * and its leader's four bytes */
struct settler_case {
    unsigned char kind;
    signed char specialty;
    i16 turn_counter;
    i16 founded;
    unsigned char colony_counts[POWER_COUNT];
    unsigned char populations[POWER_COUNT];
    unsigned char cargo_capacities[POWER_COUNT];
    signed char colonies_with_room[POWER_COUNT];
    i16 average_colony_sizes[POWER_COUNT];
    unsigned char leader_traits[POWER_COUNT][sizeof(LeaderFace)];
} __attribute__((packed));

/* Makes the game what a nearest case and a settler case say, the places being colonies. */
static void apply_settler_case(const struct nearest_case *nearest_case,
                               const struct settler_case *settler_case)
{
    int index;

    g_game.colony_count = nearest_case->count;
    for (index = 0; index < LISTED_PLACE_COUNT; index++) {
        g_colonies[index].x = nearest_case->places[index].x;
        g_colonies[index].y = nearest_case->places[index].y;
        g_colonies[index].nation = nearest_case->places[index].owner;
        g_colonies[index].status = nearest_case->places[index].status;
    }
    g_units[SETTLER_UNIT].x = (unsigned char)nearest_case->x;
    g_units[SETTLER_UNIT].y = (unsigned char)nearest_case->y;
    g_units[SETTLER_UNIT].type = settler_case->kind;
    g_units[SETTLER_UNIT].spec = settler_case->specialty;
    g_game.turn_counter = settler_case->turn_counter;
    g_nations[nearest_case->nation].founded = settler_case->founded;
    __builtin_memcpy(g_nation_colony_count, settler_case->colony_counts, POWER_COUNT);
    __builtin_memcpy(g_nation_population, settler_case->populations, POWER_COUNT);
    __builtin_memcpy(g_nation_cargo_capacity, settler_case->cargo_capacities, POWER_COUNT);
    __builtin_memcpy(g_colonies_with_room, settler_case->colonies_with_room, POWER_COUNT);
    __builtin_memcpy(g_avg_colony_size, settler_case->average_colony_sizes,
                     sizeof settler_case->average_colony_sizes);
    __builtin_memcpy(g_leader_traits, settler_case->leader_traits,
                     sizeof settler_case->leader_traits);
    g_cur_colony_idx = NOT_SET;
}

/* Before each case the distance and the colony number remembered hold NOT_SET. Unit
 * SETTLER_UNIT stands on the nearest case's square.
 * case: a nearest case, its places being colonies, then a settler case
 * answer: the routine's result, the distance noted and the colony number remembered
 *         (16-bit each) */
static void run_unit_build_factor_cases(void)
{
    struct nearest_case nearest_case;
    struct settler_case settler_case;

    while (read_nearest_case(&nearest_case)
           && read_exactly(&settler_case, sizeof settler_case)) {
        apply_settler_case(&nearest_case, &settler_case);
        write_i16(unit_build_factor(nearest_case.nation, SETTLER_UNIT, nearest_case.land));
        write_i16(g_nearest_dist);
        write_i16(g_cur_colony_idx);
    }
}

#define REGION_COUNT 16

/* What region_build_factor reads: how many squares each body of land has (16-bit each); how
 * many native settlements stand on each, then how many colonies each European nation has on
 * each (one byte each) */
struct region_census {
    i16 sizes[REGION_COUNT];
    unsigned char settlements[REGION_COUNT];
    unsigned char colonies[EUROPEAN_NATION_COUNT][REGION_COUNT];
};

static void apply_region_census(const struct region_census *census)
{
    __builtin_memcpy(g_region_size, census->sizes, sizeof census->sizes);
    __builtin_memcpy(g_region_settlements, census->settlements, sizeof census->settlements);
    __builtin_memcpy(g_region_colony_count, census->colonies, sizeof census->colonies);
}

/* Before each case the distance and the colony number remembered hold NOT_SET. Unit
 * SETTLER_UNIT stands on the nearest case's square.
 * case: a nearest case, its places being colonies and its body of land not used, then a
 *       settler case and a region census
 * answer: the routine's result, the distance noted and the colony number remembered
 *         (16-bit each) */
static void run_unit_build_another_cases(void)
{
    struct nearest_case nearest_case;
    struct settler_case settler_case;
    struct region_census census;

    while (read_nearest_case(&nearest_case)
           && read_exactly(&settler_case, sizeof settler_case)
           && read_exactly(&census, sizeof census)) {
        apply_settler_case(&nearest_case, &settler_case);
        apply_region_census(&census);
        write_i16(unit_build_another(nearest_case.nation, SETTLER_UNIT));
        write_i16(g_nearest_dist);
        write_i16(g_cur_colony_idx);
    }
}

/* Before each case the distance and the settlement number remembered hold NOT_SET,
 * settlement record SETTLEMENT_RECORD_BEFORE is current and so is tribe TRIBE_BEFORE.
 * case: a nearest case, its places being settlements; their status is not used
 * answer: the routine's result, the distance noted, the settlement number remembered, the
 *         settlement record chosen, then the current tribe: its number, its nation and its
 *         record (16-bit each) */
static void run_find_close_village_cases(void)
{
    struct nearest_case nearest_case;
    int index;

    while (read_nearest_case(&nearest_case)) {
        g_game.settlement_count = nearest_case.count;
        for (index = 0; index < LISTED_PLACE_COUNT; index++) {
            g_settlements[index].x = nearest_case.places[index].x;
            g_settlements[index].y = nearest_case.places[index].y;
            g_settlements[index].owner = nearest_case.places[index].owner;
        }
        g_cur_settlement = NOT_SET;
        g_cur_settlement_rec = &g_settlements[SETTLEMENT_RECORD_BEFORE];
        set_tribe(TRIBE_BEFORE);
        write_i16(find_close_village(nearest_case.x, nearest_case.y, nearest_case.nation,
                                     nearest_case.land));
        write_i16(g_nearest_dist);
        write_i16(g_cur_settlement);
        write_i16((int)(g_cur_settlement_rec - g_settlements));
        write_i16(g_cur_tribe);
        write_i16(g_cur_tribe_nation);
        write_i16((int)(g_cur_tribe_rec - g_tribes));
    }
}

/* case: as for the readers
 * answer: the routine's result (16-bit) */
static void run_square_holder_cases(int (*holder_of_square)(int, int))
{
    i16 arguments[5];

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_planes(arguments[0], arguments[1], arguments[4]);
        write_i16(holder_of_square(arguments[2], arguments[3]));
    }
}

static void run_is_city_cases(void) { run_square_holder_cases(is_city); }
static void run_is_colony_cases(void) { run_square_holder_cases(is_colony); }
static void run_is_village_cases(void) { run_square_holder_cases(is_village); }
static void run_is_unit_cases(void) { run_square_holder_cases(is_unit); }

/* Puts the case's byte on the case's square of a plane when the square is on the map. */
static void put_on_square(int plane, const i16 *arguments, i16 byte)
{
    if (arguments[2] >= 0 && arguments[2] < arguments[0] && arguments[3] >= 0
        && arguments[3] < arguments[1])
        planes[plane][arguments[2] + arguments[3] * arguments[0]] = (unsigned char)byte;
}

/* case: the map's width and height, the column, the row, the nation, the square's feature
 *       byte and its continent byte (16-bit each), then each European nation's treaty byte
 *       with each European nation
 * answer: the routine's result (16-bit) */
static void run_is_hostile_cases(void)
{
    i16 arguments[7];
    unsigned char treaties[EUROPEAN_NATION_COUNT][EUROPEAN_NATION_COUNT];
    int nation;

    while (read_exactly(arguments, sizeof arguments) && read_exactly(treaties, sizeof treaties)) {
        prepare_planes(arguments[0], arguments[1], 1);
        put_on_square(1, arguments, arguments[5]);
        put_on_square(2, arguments, arguments[6]);
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++)
            __builtin_memcpy(g_nations[nation].rel, treaties[nation], EUROPEAN_NATION_COUNT);
        write_i16(is_hostile(arguments[2], arguments[3], arguments[4]));
    }
}

/* case: as for terrain_is_ocean
 * answer: one byte of truth */
static void run_is_forest_cases(void)
{
    i16 arguments[5];

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_terrain_case(arguments);
        write_truth(is_forest(arguments[2], arguments[3]));
    }
}

/* case: the map's width and height, the column, the row, the nation (16-bit each)
 * answer: the continent plane's bytes afterwards */
static void run_owner_set_cases(void)
{
    i16 arguments[5];

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_planes(arguments[0], arguments[1], 1);
        owner_set(arguments[2], arguments[3], arguments[4]);
        write_exactly(planes[2], PLANE_BYTES);
    }
}

/* case: the map's width and height, the column, the row, the square's terrain byte, its
 *       continent byte, the scenery seed (16-bit each); the two bytes are put on the square
 *       when it is on the map
 * answer: one byte of truth */
static void run_lost_city_at_cases(void)
{
    i16 arguments[7];

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_terrain_case(arguments);
        put_on_square(2, arguments, arguments[5]);
        g_scenery_seed = arguments[6];
        write_truth(lost_city_at(arguments[2], arguments[3]));
    }
}

struct village_square {
    unsigned char x;
    unsigned char y;
};

/* case: the small map's features and its continents; the column and row of each of the
 *       first LISTED_PLACE_COUNT settlements (one byte each); how many settlements exist,
 *       the column, the row (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_find_village_cases(void)
{
    struct {
        unsigned char features[SMALL_MAP_BYTES];
        unsigned char continents[SMALL_MAP_BYTES];
        struct village_square squares[LISTED_PLACE_COUNT];
        i16 count;
        i16 x;
        i16 y;
    } village_case;
    int index;

    while (read_exactly(&village_case, sizeof village_case)) {
        prepare_planes(SMALL_MAP_WIDTH, SMALL_MAP_HEIGHT, 1);
        __builtin_memcpy(planes[1], village_case.features, SMALL_MAP_BYTES);
        __builtin_memcpy(planes[2], village_case.continents, SMALL_MAP_BYTES);
        g_game.settlement_count = village_case.count;
        for (index = 0; index < LISTED_PLACE_COUNT; index++) {
            g_settlements[index].x = village_case.squares[index].x;
            g_settlements[index].y = village_case.squares[index].y;
        }
        write_i16(find_village(village_case.x, village_case.y));
    }
}

/* case: a stack case, the unit (16-bit)
 * answer: as for pick_up_unit */
static void run_move_to_bottom_cases(void)
{
    struct stack_case stack_case;
    i16 unit;

    while (read_stack_case(&stack_case) && read_exactly(&unit, sizeof unit)) {
        move_to_bottom(unit);
        write_exactly(g_units, STACK_UNIT_COUNT * sizeof(Unit));
        write_exactly(planes[1], SMALL_MAP_BYTES);
    }
}

#define SETTLEMENT_FLAGS_BEFORE 0x80

/* The start of every case about removing units; before each every one of the first
 * STACK_UNIT_COUNT settlements has the flags SETTLEMENT_FLAGS_BEFORE.
 *   a stack case; the unit, how many units exist, the selected unit (16-bit each); the home
 *   of each of the first STACK_UNIT_COUNT units, then how many units each European nation
 *   has (one byte each) */
static int read_removal_case(i16 *arguments)
{
    struct stack_case stack_case;
    signed char homes[STACK_UNIT_COUNT];
    int index;

    if (!(read_stack_case(&stack_case) && read_exactly(arguments, 3 * sizeof *arguments)
          && read_exactly(homes, sizeof homes)
          && read_exactly(g_nation_unit_count, sizeof g_nation_unit_count)))
        return 0;
    for (index = 0; index < STACK_UNIT_COUNT; index++) {
        g_units[index].home = homes[index];
        g_settlements[index].flags = SETTLEMENT_FLAGS_BEFORE;
    }
    g_game.unit_count = arguments[1];
    g_game.selected_unit = arguments[2];
    return 1;
}

/* The answer of every case about removing units:
 *   every byte of the first STACK_UNIT_COUNT units, the small map's part of the feature
 *   plane, how many units exist, the selected unit (16-bit each), how many units each
 *   European nation has, the flags of each of the first STACK_UNIT_COUNT settlements (one
 *   byte each) */
static void write_removal_answer(void)
{
    int index;

    write_exactly(g_units, STACK_UNIT_COUNT * sizeof(Unit));
    write_exactly(planes[1], SMALL_MAP_BYTES);
    write_i16(g_game.unit_count);
    write_i16(g_game.selected_unit);
    write_exactly(g_nation_unit_count, sizeof g_nation_unit_count);
    for (index = 0; index < STACK_UNIT_COUNT; index++)
        write_exactly(&g_settlements[index].flags, 1);
}

static void run_delete_unit_cases(void)
{
    i16 arguments[3];

    while (read_removal_case(arguments)) {
        delete_unit(arguments[0]);
        write_removal_answer();
    }
}

/* case: a removal case whose unit is the nation to take out; the player's nation, the
 *       mother country (16-bit each); the treaties each European nation holds with each of
 *       the four, then who plays each (one byte each)
 * answer: a removal answer; the treaties each European nation holds with each of the four,
 *         then who plays each (one byte each) */
static void run_intern_cases(void)
{
    i16 arguments[3];
    i16 sides[2];
    unsigned char treaties[EUROPEAN_NATION_COUNT][sizeof g_nations[0].rel];
    signed char controls[EUROPEAN_NATION_COUNT];
    int nation;

    while (read_removal_case(arguments) && read_exactly(sides, sizeof sides)
           && read_exactly(treaties, sizeof treaties) && read_exactly(controls, sizeof controls)) {
        g_game.player_nation = sides[0];
        g_game.mother_country_idx = sides[1];
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++) {
            __builtin_memcpy(g_nations[nation].rel, treaties[nation], sizeof treaties[nation]);
            g_nation_text[nation].control = controls[nation];
        }
        intern(arguments[0]);
        write_removal_answer();
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++)
            write_exactly(g_nations[nation].rel, sizeof g_nations[nation].rel);
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++)
            write_exactly(&g_nation_text[nation].control, 1);
    }
}

static void run_kill_stack_cases(void)
{
    i16 arguments[3];

    while (read_removal_case(arguments)) {
        kill_stack(arguments[0]);
        write_removal_answer();
    }
}

/* The unit of the case is not used. */
static void run_blow_fake_unit_cases(void)
{
    i16 arguments[3];

    while (read_removal_case(arguments)) {
        blow_fake_unit();
        write_removal_answer();
    }
}

/* case: a stack case; the size of every unit type (one byte each); the unit, the room
 *       needed, whether only the last ship counts (16-bit each)
 * answer: the routine's result (16-bit), every byte of the first STACK_UNIT_COUNT units,
 *         the small map's part of the feature plane */
static void run_cargo_check_cases(void)
{
    struct stack_case stack_case;
    unsigned char sizes[UNIT_TYPE_COUNT];
    i16 arguments[3];
    int index;

    while (read_stack_case(&stack_case) && read_exactly(sizes, sizeof sizes)
           && read_exactly(arguments, sizeof arguments)) {
        for (index = 0; index < UNIT_TYPE_COUNT; index++)
            g_unit_types[index].size = sizes[index];
        write_i16(cargo_check(arguments[0], arguments[1], arguments[2]));
        write_exactly(g_units, STACK_UNIT_COUNT * sizeof(Unit));
        write_exactly(planes[1], SMALL_MAP_BYTES);
    }
}

static void run_is_anything_cases(void) { run_square_holder_cases(is_anything); }

#define DIRECTION_STEPS 9
#define FIELD_STEPS 21

/* The start of every case about what lies around a square of the small map:
 *   the column step and the row step of each direction, then of each square of the ring
 *   around a colony (one signed byte each); the small map's terrain, its features and its
 *   continents; three numbers the routine is given (16-bit each) */
struct surroundings_case {
    signed char column_steps[DIRECTION_STEPS];
    signed char row_steps[DIRECTION_STEPS];
    signed char field_column_steps[FIELD_STEPS];
    signed char field_row_steps[FIELD_STEPS];
    unsigned char terrain[SMALL_MAP_BYTES];
    unsigned char features[SMALL_MAP_BYTES];
    unsigned char continents[SMALL_MAP_BYTES];
    i16 arguments[3];
};

static int read_surroundings_case(struct surroundings_case *surroundings)
{
    if (!read_exactly(surroundings, sizeof *surroundings))
        return 0;
    __builtin_memcpy(g_dir_dx, surroundings->column_steps, DIRECTION_STEPS);
    __builtin_memcpy(g_dir_dy, surroundings->row_steps, DIRECTION_STEPS);
    __builtin_memcpy(g_ring_dx, surroundings->field_column_steps, FIELD_STEPS);
    __builtin_memcpy(g_ring_dy, surroundings->field_row_steps, FIELD_STEPS);
    prepare_small_map(surroundings->terrain, surroundings->continents);
    __builtin_memcpy(planes[1], surroundings->features, SMALL_MAP_BYTES);
    return 1;
}

/* case: a surroundings case: the difference of columns and of rows, one number not used
 * answer: the routine's result (16-bit) */
static void run_which_move_cases(void)
{
    struct surroundings_case surroundings;

    while (read_surroundings_case(&surroundings))
        write_i16(which_move(surroundings.arguments[0], surroundings.arguments[1]));
}

/* case: a surroundings case: the column, the row, one number not used
 * answer: the routine's result (16-bit) */
static void run_field_index_cases(void)
{
    struct surroundings_case surroundings;

    while (read_surroundings_case(&surroundings))
        write_i16(field_index(surroundings.arguments[0], surroundings.arguments[1]));
}

/* case: a surroundings case: the column, the row, the nation
 * answer: one byte of truth */
static void run_in_view_cases(void)
{
    struct surroundings_case surroundings;

    while (read_surroundings_case(&surroundings))
        write_truth(in_view(surroundings.arguments[0], surroundings.arguments[1],
                            surroundings.arguments[2]));
}

/* Before each case the ocean square noted holds NOT_SET twice.
 * case: a surroundings case: the column, the row, one number not used
 * answer: one byte of truth, then the ocean square noted: its column and row (16-bit each) */
static void run_water_access_cases(void)
{
    struct surroundings_case surroundings;

    while (read_surroundings_case(&surroundings)) {
        g_ocean_x = NOT_SET;
        g_ocean_y = NOT_SET;
        write_truth(water_access(surroundings.arguments[0], surroundings.arguments[1]));
        write_i16(g_ocean_x);
        write_i16(g_ocean_y);
    }
}

/* Before each case the nation noted holds NOT_SET.
 * case: a surroundings case: the column, the row, the nation
 * answer: one byte of truth, then the nation noted (16-bit) */
static void run_zoc_4_cases(void)
{
    struct surroundings_case surroundings;

    while (read_surroundings_case(&surroundings)) {
        g_foreign_owner = NOT_SET;
        write_truth(zoc_4(surroundings.arguments[0], surroundings.arguments[1],
                          surroundings.arguments[2]));
        write_i16(g_foreign_owner);
    }
}

/* Before each case the square to be given holds NOT_SET twice.
 * case: a surroundings case: the block's first column and row, what is wanted
 * answer: one byte of truth, then the square given: its column and row (16-bit each) */
static void run_get_valid_square_cases(void)
{
    struct surroundings_case surroundings;
    int x;
    int y;

    while (read_surroundings_case(&surroundings)) {
        x = NOT_SET;
        y = NOT_SET;
        write_truth(get_valid_square(surroundings.arguments[0], surroundings.arguments[1], &x,
                                     &y, surroundings.arguments[2]));
        write_i16(x);
        write_i16(y);
    }
}

/* Before each case the square to be given holds NOT_SET twice.
 * case: a surroundings case: the block's first column and row, what is wanted
 * answer: the routine's result, then the square given: its column and row (16-bit each) */
static void run_get_valid_square_2_cases(void)
{
    struct surroundings_case surroundings;
    int x;
    int y;

    while (read_surroundings_case(&surroundings)) {
        x = NOT_SET;
        y = NOT_SET;
        write_i16(get_valid_square_2(surroundings.arguments[0], surroundings.arguments[1], &x,
                                     &y, surroundings.arguments[2]));
        write_i16(x);
        write_i16(y);
    }
}

/* The unit asked about is the first.
 * case: a surroundings case: the column, the row, the byte the unit keeps its nation in
 * answer: one byte of truth */
static void run_square_ok_cases(void)
{
    struct surroundings_case surroundings;

    while (read_surroundings_case(&surroundings)) {
        g_units[0].flags = (unsigned char)surroundings.arguments[2];
        write_truth(square_ok(0, surroundings.arguments[0], surroundings.arguments[1]));
    }
}

/* case: a surroundings case: the column, the row, then the lowest terrain byte wanted in
 *       the low byte of the third number and the highest in its high byte
 * answer: one byte of truth */
static void run_scan_for_one_terrain_cases(void)
{
    struct surroundings_case surroundings;

    while (read_surroundings_case(&surroundings))
        write_truth(scan_for_one_terrain(surroundings.arguments[0], surroundings.arguments[1],
                                         (unsigned char)surroundings.arguments[2],
                                         (unsigned char)(surroundings.arguments[2] >> 8)));
}

/* case: a surroundings case: the column, the row, the features looked for
 * answer: the routine's result (16-bit) */
static void run_count_plane1_around_cases(void)
{
    struct surroundings_case surroundings;

    while (read_surroundings_case(&surroundings))
        write_i16(count_plane1_around(surroundings.arguments[0], surroundings.arguments[1],
                                      surroundings.arguments[2]));
}

/* case: as for scan_for_one_terrain
 * answer: the routine's result (16-bit) */
static void run_scan_for_terrain_cases(void)
{
    struct surroundings_case surroundings;

    while (read_surroundings_case(&surroundings))
        write_i16(scan_for_terrain(surroundings.arguments[0], surroundings.arguments[1],
                                   (unsigned char)surroundings.arguments[2],
                                   (unsigned char)(surroundings.arguments[2] >> 8)));
}

/* Before each case the nation noted holds NOT_SET.
 * case: a surroundings case: the column, the row, the nation
 * answer: one byte of truth, then the nation noted (16-bit) */
static void run_noted_neighbour_cases(int (*find_neighbour)(int, int, int))
{
    struct surroundings_case surroundings;

    while (read_surroundings_case(&surroundings)) {
        g_foreign_owner = NOT_SET;
        write_truth(find_neighbour(surroundings.arguments[0], surroundings.arguments[1],
                                   surroundings.arguments[2]));
        write_i16(g_foreign_owner);
    }
}

static void run_adjacent_foreign_owner_cases(void)
{
    run_noted_neighbour_cases(adjacent_foreign_owner);
}

static void run_zoc_2_cases(void) { run_noted_neighbour_cases(zoc_2); }
static void run_zoc_cases(void) { run_noted_neighbour_cases(zoc); }

/* case: the map's width and height (16-bit each)
 * answer: the continent plane's bytes afterwards */
static void run_map_init_cases(void)
{
    i16 arguments[2];

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_planes(arguments[0], arguments[1], 1);
        map_init();
        write_exactly(planes[2], PLANE_BYTES);
    }
}

#define SETTLEMENT_TABLE_CAPACITY 84
#define NEW_VILLAGE_PATTERN_SALT 229
#define SETTLEMENT_BEFORE_NEW_VILLAGE 7
#define TRIBE_BEFORE_NEW_VILLAGE 2

/* Before each case the planes, the tribes and the settlements hold their patterns, and
 * settlement SETTLEMENT_BEFORE_NEW_VILLAGE and tribe TRIBE_BEFORE_NEW_VILLAGE are current.
 * case: the map's width and height, the nation, the column, the row, the number of
 *       settlements (16-bit each)
 * answer: the routine's result, the number of settlements, the settlement last asked for,
 *         the current settlement's record, the tribe last asked for, the current tribe's
 *         nation and its record (16-bit each); then every byte of the settlements, of the
 *         feature plane and of the continent plane */
static void run_create_village_cases(void)
{
    i16 arguments[6];

    while (read_exactly(arguments, sizeof arguments)) {
        prepare_planes(arguments[0], arguments[1], 1);
        fill_read_only_tables();
        fill_with_pattern(g_settlements, SETTLEMENT_TABLE_CAPACITY * sizeof(Settlement),
                          NEW_VILLAGE_PATTERN_SALT);
        g_game.settlement_count = arguments[5];
        g_cur_settlement = SETTLEMENT_BEFORE_NEW_VILLAGE;
        g_cur_settlement_rec = &g_settlements[SETTLEMENT_BEFORE_NEW_VILLAGE];
        g_cur_tribe = TRIBE_BEFORE_NEW_VILLAGE;
        g_cur_tribe_nation = TRIBE_BEFORE_NEW_VILLAGE + EUROPEAN_NATION_COUNT;
        g_cur_tribe_rec = &g_tribes[TRIBE_BEFORE_NEW_VILLAGE];
        write_i16(create_village(arguments[2], arguments[3], arguments[4]));
        write_i16(g_game.settlement_count);
        write_i16(g_cur_settlement);
        write_i16((int)(g_cur_settlement_rec - g_settlements));
        write_i16(g_cur_tribe);
        write_i16(g_cur_tribe_nation);
        write_i16((int)(g_cur_tribe_rec - g_tribes));
        write_exactly(g_settlements, SETTLEMENT_TABLE_CAPACITY * sizeof(Settlement));
        write_exactly(planes[1], PLANE_BYTES);
        write_exactly(planes[2], PLANE_BYTES);
    }
}

/* The colony's record is given the column and the row as its place.
 * case: a surroundings case: the column, the row, the colony
 * answer: the routine's result (16-bit) */
static void run_colony_tile_nibble_cases(void)
{
    struct surroundings_case surroundings;

    while (read_surroundings_case(&surroundings)) {
        g_colonies[surroundings.arguments[2]].x = (unsigned char)surroundings.arguments[0];
        g_colonies[surroundings.arguments[2]].y = (unsigned char)surroundings.arguments[1];
        write_i16(colony_tile_nibble(surroundings.arguments[2]));
    }
}

#define PORT_UNIT 3
#define PORT_COLONY_COUNT 2
#define COLONY_CURRENT_BEFORE 1

struct port_place {
    unsigned char x;
    unsigned char y;
    unsigned char type_or_nation;
};

/* Before each case there are PORT_COLONY_COUNT colonies, the second of them is current,
 * and the ocean square noted holds NOT_SET twice.
 * case: a surroundings case: the colony, the unit, the nation on turn; then the column,
 *       the row and the type of unit PORT_UNIT, and the column, the row and the nation of
 *       each colony (one byte each)
 * answer: one byte of truth, the ocean square noted: its column and row, then which
 *         colony is current (16-bit each) */
static void run_valid_port_cases(void)
{
    struct surroundings_case surroundings;
    struct port_place unit;
    struct port_place colonies[PORT_COLONY_COUNT];
    int colony;

    while (read_surroundings_case(&surroundings) && read_exactly(&unit, sizeof unit)
           && read_exactly(colonies, sizeof colonies)) {
        g_units[PORT_UNIT].x = unit.x;
        g_units[PORT_UNIT].y = unit.y;
        g_units[PORT_UNIT].type = unit.type_or_nation;
        for (colony = 0; colony < PORT_COLONY_COUNT; colony++) {
            g_colonies[colony].x = colonies[colony].x;
            g_colonies[colony].y = colonies[colony].y;
            g_colonies[colony].nation = colonies[colony].type_or_nation;
        }
        g_game.colony_count = PORT_COLONY_COUNT;
        g_game.turn_nation = surroundings.arguments[2];
        g_cur_colony_rec = &g_colonies[COLONY_CURRENT_BEFORE];
        g_ocean_x = NOT_SET;
        g_ocean_y = NOT_SET;
        write_truth(valid_port(surroundings.arguments[0], surroundings.arguments[1]));
        write_i16(g_ocean_x);
        write_i16(g_ocean_y);
        write_i16(g_cur_colony_rec - g_colonies);
    }
}

/* case: the resource, the goods (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_resource_bonus_cases(void)
{
    i16 arguments[2];

    while (read_exactly(arguments, sizeof arguments))
        write_i16(resource_bonus(arguments[0], arguments[1]));
}

#define TERRAIN_BONUS_COUNT 32

/* case: the map's width and height, the column, the row, the square's terrain byte, its
 *       feature byte, its continent byte, the scenery seed, then the bonus resource of each
 *       kind of terrain (16-bit each); the three bytes are put on the square when it is on
 *       the map
 * answer: the routine's result (16-bit) */
static void run_resource_at_cases(void)
{
    i16 arguments[8];
    i16 bonuses[TERRAIN_BONUS_COUNT];
    int terrain;

    while (read_exactly(arguments, sizeof arguments) && read_exactly(bonuses, sizeof bonuses)) {
        prepare_terrain_case(arguments);
        put_on_square(1, arguments, arguments[5]);
        put_on_square(2, arguments, arguments[6]);
        g_scenery_seed = arguments[7];
        for (terrain = 0; terrain < TERRAIN_BONUS_COUNT; terrain++)
            g_terrain_bonus[terrain] = bonuses[terrain];
        write_i16(resource_at(arguments[2], arguments[3]));
    }
}

/* case: as for resource_at
 * answer: the routine's result (16-bit) */
static void run_ocean_tile_yield_cases(void)
{
    i16 arguments[8];
    i16 bonuses[TERRAIN_BONUS_COUNT];
    int terrain;

    while (read_exactly(arguments, sizeof arguments) && read_exactly(bonuses, sizeof bonuses)) {
        prepare_terrain_case(arguments);
        put_on_square(1, arguments, arguments[5]);
        put_on_square(2, arguments, arguments[6]);
        g_scenery_seed = arguments[7];
        for (terrain = 0; terrain < TERRAIN_BONUS_COUNT; terrain++)
            g_terrain_bonus[terrain] = bonuses[terrain];
        write_i16(ocean_tile_yield(arguments[2], arguments[3]));
    }
}

/* case: a region census; the nation, the body of land (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_region_build_factor_cases(void)
{
    struct {
        struct region_census census;
        i16 nation;
        i16 region;
    } region_case;

    while (read_exactly(&region_case, sizeof region_case)) {
        apply_region_census(&region_case.census);
        write_i16(region_build_factor(region_case.nation, region_case.region));
    }
}

/* Unit 0 is the ship; every other byte of it is zero before each case.
 * case: the small map's terrain, its features and its continents; the ship's column, row,
 *       owner and flags, and orders; who controls each European nation; how many ships of
 *       each are on their way (one byte each)
 * answer: every byte of the ship, then how many ships of each nation are on their way */
static void run_set_course_for_europe_cases(void)
{
    struct {
        unsigned char terrain[SMALL_MAP_BYTES];
        unsigned char features[SMALL_MAP_BYTES];
        unsigned char continents[SMALL_MAP_BYTES];
        unsigned char x;
        unsigned char y;
        unsigned char owner_and_flags;
        unsigned char orders;
        signed char controls[EUROPEAN_NATION_COUNT];
        unsigned char in_transit[EUROPEAN_NATION_COUNT];
    } course_case;
    int nation;

    while (read_exactly(&course_case, sizeof course_case)) {
        prepare_small_map(course_case.terrain, course_case.continents);
        __builtin_memcpy(planes[1], course_case.features, SMALL_MAP_BYTES);
        __builtin_memset(&g_units[0], 0, sizeof(Unit));
        g_units[0].x = course_case.x;
        g_units[0].y = course_case.y;
        g_units[0].flags = course_case.owner_and_flags;
        g_units[0].orders = course_case.orders;
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++) {
            g_nation_text[nation].control = course_case.controls[nation];
            g_nation_ships_in_transit[nation] = course_case.in_transit[nation];
        }
        set_course_for_europe(0);
        write_exactly(&g_units[0], sizeof(Unit));
        write_exactly(g_nation_ships_in_transit, EUROPEAN_NATION_COUNT);
    }
}

#define THIRD_ARGUMENT_NEVER_READ 0x1234

/* Unit 0 is the ship.
 * case: the tick count the clock reports (32-bit); the column (16-bit); the ship's type,
 *       its owner and flags; how many ships each European nation has; each European
 *       nation's father bits; who controls each (one byte each)
 * answer: the routine's result (16-bit), generator state afterwards (32-bit) */
static void run_get_voyage_delay_cases(void)
{
    struct {
        i32 ticks;
        i16 column;
        unsigned char type;
        unsigned char owner_and_flags;
        unsigned char ship_counts[EUROPEAN_NATION_COUNT];
        unsigned char father_bits[EUROPEAN_NATION_COUNT][FATHER_BYTES];
        signed char controls[EUROPEAN_NATION_COUNT];
    } voyage_case;
    int nation;

    while (read_exactly(&voyage_case, sizeof voyage_case)) {
        ticks_to_report = voyage_case.ticks;
        g_units[0].type = voyage_case.type;
        g_units[0].flags = voyage_case.owner_and_flags;
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++) {
            g_nation_ship_count[nation] = voyage_case.ship_counts[nation];
            __builtin_memcpy(g_nations[nation].father_bits, voyage_case.father_bits[nation],
                             FATHER_BYTES);
            g_nation_text[nation].control = voyage_case.controls[nation];
        }
        write_i16(get_voyage_delay(0, voyage_case.column, THIRD_ARGUMENT_NEVER_READ));
        write_generator_state();
    }
}

#define CURRENT_COLONY 1
#define FIELD_COUNT 20

/* The start of both cases about the current colony's fields; colony CURRENT_COLONY is
 * current:
 *   a surroundings case; the colony's column and row; who works each of its fields (one
 *   byte each) */
static int read_field_case(struct surroundings_case *surroundings)
{
    struct {
        unsigned char x;
        unsigned char y;
        signed char workers[FIELD_COUNT];
    } colony;

    if (!(read_surroundings_case(surroundings) && read_exactly(&colony, sizeof colony)))
        return 0;
    g_cur_colony_rec = &g_colonies[CURRENT_COLONY];
    g_cur_colony_rec->x = colony.x;
    g_cur_colony_rec->y = colony.y;
    __builtin_memcpy(g_cur_colony_rec->slots, colony.workers, FIELD_COUNT);
    return 1;
}

#define TERRAIN_FACTS_BYTES (29 * 16)
#define TERRAIN_FACTS_PATTERN_SALT 293
#define YIELD_WORKER_COUNT 3
#define DEPLETION_ROLLS_BEFORE 254
#define DOCKS_BIT 0x40
#define KIND_NOT_SET 0x5555

struct yield_case {
    unsigned char terrain_byte;
    unsigned char feature_byte;
    unsigned char job;
    unsigned char specialty;
    unsigned char population;
    unsigned char nation;
    unsigned char status;
    unsigned char has_docks;
    unsigned char father_bits[FATHER_BYTES];
    i32 bells;
    i32 bells_for_full_support;
    i16 control;
    i16 difficulty;
    i16 scenery_seed;
    i16 is_catch_counted_as_food;
    i16 bonus_resource;
    i16 yield_modulus;
};

/* The facts about the kinds of terrain hold a pattern, each byte reduced modulo the case's
 * modulus. The first YIELD_WORKER_COUNT colonists all have the case's job and speciality.
 * There are no settlements, and DEPLETION_ROLLS_BEFORE rolls are counted beforehand.
 * case: a field case: the column, the row, one number not used; then the terrain byte and
 *       the feature byte put on the place's square, the job, the speciality, the colony's
 *       population, its nation, its status, whether it has docks (one byte each), the
 *       fathers its nation has (four bytes), its bells and the bells it needs for full
 *       support (32-bit each), who controls its nation, the level of difficulty, the
 *       scenery seed, whether the catch is counted as food, the bonus resource of every
 *       kind of terrain and the modulus (16-bit each)
 * answer: the routine's result, the kind it reports (16-bit each), then the rolls counted
 *         (one byte) */
static void run_compute_yield_cases(void)
{
    struct surroundings_case surroundings;
    struct yield_case given;
    int position;
    int x;
    int y;
    int kind;

    while (read_field_case(&surroundings) && read_exactly(&given, sizeof given)) {
        x = g_cur_colony_rec->x + surroundings.arguments[0] - 2;
        y = g_cur_colony_rec->y + surroundings.arguments[1] - 2;
        planes[0][x + y * SMALL_MAP_WIDTH] = given.terrain_byte;
        planes[1][x + y * SMALL_MAP_WIDTH] = given.feature_byte;
        fill_with_pattern(g_terrain_rows, TERRAIN_FACTS_BYTES, TERRAIN_FACTS_PATTERN_SALT);
        for (position = 0; position < TERRAIN_FACTS_BYTES; position++)
            ((unsigned char *)g_terrain_rows)[position] %= given.yield_modulus;
        for (position = 0; position < TERRAIN_BONUS_COUNT; position++)
            g_terrain_bonus[position] = given.bonus_resource;
        for (position = 0; position < YIELD_WORKER_COUNT; position++) {
            g_cur_colony_rec->jobs[position] = given.job;
            g_cur_colony_rec->spec[position] = given.specialty;
        }
        g_cur_colony_idx = CURRENT_COLONY;
        g_cur_colony_rec->pop = (signed char)given.population;
        g_cur_colony_rec->nation = given.nation;
        g_cur_colony_rec->status = given.status;
        g_cur_colony_rec->flags[0] = given.has_docks ? DOCKS_BIT : 0;
        g_cur_colony_rec->bells = given.bells;
        g_cur_colony_rec->bells_cap = given.bells_for_full_support;
        __builtin_memcpy(g_nations[given.nation].father_bits, given.father_bits, FATHER_BYTES);
        g_nation_text[given.nation].control = (signed char)given.control;
        g_game.difficulty = (unsigned char)given.difficulty;
        g_game.settlement_count = 0;
        g_scenery_seed = given.scenery_seed;
        g_depletion_rolls = DEPLETION_ROLLS_BEFORE;
        kind = KIND_NOT_SET;
        write_i16(compute_yield(surroundings.arguments[0], surroundings.arguments[1], &kind,
                                given.is_catch_counted_as_food));
        write_i16(kind);
        write_exactly(&g_depletion_rolls, 1);
    }
}

extern void compute_colony_yield(void);

#define BUILDING_COUNT 42
#define BUILDING_JOB_COUNT 19
#define LAST_TRIBE 7
#define TALLIED_GOODS_COUNT 20
#define PRODUCTION_BEFORE 400
#define CONSUMPTION_BEFORE 100
#define DEFICIT_BEFORE 200
#define SHORTFALL_BEFORE 300
#define BYTE_BEFORE 0x77

struct production_case {
    Colony colony;
    unsigned char nation_flags;
    signed char tax;
    unsigned char father_bits[FATHER_BYTES];
    signed char control;
    unsigned char difficulty;
    TribeName last_tribe_words;
    struct {
        signed char greater_building;
        signed char upkeep;
    } buildings[BUILDING_COUNT];
    signed char building_of_job[BUILDING_JOB_COUNT];
    i16 scenery_seed;
    i16 bonus_resource;
    i16 yield_modulus;
} __attribute__((packed));

static void write_production_tally(const int *tally)
{
    int goods;

    for (goods = 0; goods < TALLIED_GOODS_COUNT; goods++)
        write_i16(tally[goods]);
}

/* Colony CURRENT_COLONY is current. The facts about the kinds of terrain hold their
 * pattern, each byte reduced modulo the case's modulus. There are no settlements. Before
 * each case entry N of what is made holds PRODUCTION_BEFORE + N, and likewise what is used,
 * the deficits and the shortfalls; the bytes the routine keeps hold BYTE_BEFORE.
 * case: a surroundings case, its three numbers not used; then a struct production_case:
 *       the colony's record; its nation's flags, tax rate, founding fathers and control;
 *       the difficulty; the last tribe's words; for each building the building it is built
 *       up into and its upkeep; the building of each job; the scenery seed, the bonus
 *       resource of every kind of terrain and the modulus
 * answer: what is made, what is used, the deficits and the shortfalls, twenty numbers each
 *         (16-bit); then the food and the other goods of the colony's square, how much of
 *         those goods, the fishermen's catch, the rolls counted and the bells the press
 *         adds (one byte each) */
static void run_compute_colony_yield_cases(void)
{
    struct surroundings_case surroundings;
    struct production_case given;
    Nation *owner;
    int position;

    while (read_surroundings_case(&surroundings) && read_exactly(&given, sizeof given)) {
        g_colonies[CURRENT_COLONY] = given.colony;
        g_cur_colony_rec = &g_colonies[CURRENT_COLONY];
        g_cur_colony_idx = CURRENT_COLONY;
        owner = &g_nations[given.colony.nation];
        owner->flags = given.nation_flags;
        owner->tax = given.tax;
        __builtin_memcpy(owner->father_bits, given.father_bits, FATHER_BYTES);
        g_nation_text[given.colony.nation].control = given.control;
        g_game.difficulty = given.difficulty;
        g_game.settlement_count = 0;
        g_tribe[LAST_TRIBE] = given.last_tribe_words;
        for (position = 0; position < BUILDING_COUNT; position++) {
            g_buildings[position].next_level = given.buildings[position].greater_building;
            g_buildings[position].upkeep = given.buildings[position].upkeep;
        }
        for (position = 0; position < BUILDING_JOB_COUNT; position++)
            g_building_of_job[position] = given.building_of_job[position];
        fill_with_pattern(g_terrain_rows, TERRAIN_FACTS_BYTES, TERRAIN_FACTS_PATTERN_SALT);
        for (position = 0; position < TERRAIN_FACTS_BYTES; position++)
            ((unsigned char *)g_terrain_rows)[position] %= given.yield_modulus;
        for (position = 0; position < TERRAIN_BONUS_COUNT; position++)
            g_terrain_bonus[position] = given.bonus_resource;
        g_scenery_seed = given.scenery_seed;
        for (position = 0; position < TALLIED_GOODS_COUNT; position++) {
            g_prod[position] = PRODUCTION_BEFORE + position;
            g_consumption[position] = CONSUMPTION_BEFORE + position;
            g_deficit[position] = DEFICIT_BEFORE + position;
            g_shortfall[position] = SHORTFALL_BEFORE + position;
        }
        g_center_food = BYTE_BEFORE;
        g_center_kind = BYTE_BEFORE;
        g_center_amount = BYTE_BEFORE;
        g_fish_food = BYTE_BEFORE;
        g_depletion_rolls = BYTE_BEFORE;
        g_bells_extra = BYTE_BEFORE;
        compute_colony_yield();
        write_production_tally(g_prod);
        write_production_tally(g_consumption);
        write_production_tally(g_deficit);
        write_production_tally(g_shortfall);
        write_exactly(&g_center_food, 1);
        write_exactly(&g_center_kind, 1);
        write_exactly(&g_center_amount, 1);
        write_exactly(&g_fish_food, 1);
        write_exactly(&g_depletion_rolls, 1);
        write_exactly(&g_bells_extra, 1);
    }
}

extern int village_bribe(int settlement, int nation, int x, int y);
extern int buy_this(int kind, int nation, int x, int y);

#define BRIBE_SETTLEMENT_COUNT 3
#define BRIBE_TRIBE_COUNT 8
#define BRIBE_TRIBE_PATTERN_SALT 331
#define BRIBE_LEVEL_COUNT 4
#define BRIBE_ANGER_STEP 25

struct bribe_case {
    Settlement settlements[BRIBE_SETTLEMENT_COUNT];
    i16 settlement_count;
    i16 settlement;
    i16 turn_nation;
    i16 anger;
    i16 scenery_seed;
    i16 bonus_resource;
    unsigned char level;
    unsigned char land_sales;
    unsigned char difficulty;
    signed char control;
    unsigned char population;
    unsigned char father_bits[FATHER_BYTES];
    unsigned char unused;
};

/* The tribes hold their pattern; then tribe N has the case's level plus N, modulo
 * BRIBE_LEVEL_COUNT, the case's land sold plus N, and the case's anger plus N times
 * BRIBE_ANGER_STEP with the nation whose turn it is. Before each case settlement
 * SETTLEMENT_RECORD_BEFORE and tribe TRIBE_BEFORE are current.
 * case: a surroundings case: the column, the row, the nation; then a struct bribe_case:
 *       the first settlements' records; how many settlements there are, the settlement
 *       asked about, the nation whose turn it is, the tribes' anger with it, the scenery
 *       seed and the bonus resource of every kind of terrain (16-bit each); the tribes'
 *       level and land sold, the difficulty, who controls the nation, its population (one
 *       byte each), its founding fathers (four bytes) and one byte not used
 * answer: the routine's result, the settlement and the tribe made current (16-bit each) */
static int read_bribe_case(struct surroundings_case *surroundings, struct bribe_case *given)
{
    int nation;
    int index;

    if (!(read_surroundings_case(surroundings) && read_exactly(given, sizeof *given)))
        return 0;
    nation = surroundings->arguments[2];
    fill_with_pattern(g_tribes, BRIBE_TRIBE_COUNT * sizeof(Tribe), BRIBE_TRIBE_PATTERN_SALT);
    for (index = 0; index < BRIBE_TRIBE_COUNT; index++) {
        g_tribes[index].level = (given->level + index) % BRIBE_LEVEL_COUNT;
        g_tribes[index].count = given->land_sales + index;
        g_tribes[index].anger[given->turn_nation] = given->anger + index * BRIBE_ANGER_STEP;
    }
    for (index = 0; index < BRIBE_SETTLEMENT_COUNT; index++)
        g_settlements[index] = given->settlements[index];
    g_game.settlement_count = given->settlement_count;
    g_game.turn_nation = given->turn_nation;
    g_game.difficulty = given->difficulty;
    g_nation_text[nation].control = given->control;
    g_nation_population[nation] = given->population;
    __builtin_memcpy(g_nations[nation].father_bits, given->father_bits, FATHER_BYTES);
    g_scenery_seed = given->scenery_seed;
    for (index = 0; index < TERRAIN_BONUS_COUNT; index++)
        g_terrain_bonus[index] = given->bonus_resource;
    g_cur_settlement = NOT_SET;
    g_cur_settlement_rec = &g_settlements[SETTLEMENT_RECORD_BEFORE];
    g_cur_tribe = TRIBE_BEFORE;
    g_cur_tribe_rec = &g_tribes[TRIBE_BEFORE];
    return 1;
}

static void run_village_bribe_cases(void)
{
    struct surroundings_case surroundings;
    struct bribe_case given;

    while (read_bribe_case(&surroundings, &given)) {
        write_i16(village_bribe(given.settlement, surroundings.arguments[2],
                                surroundings.arguments[0], surroundings.arguments[1]));
        write_i16(g_cur_settlement_rec - g_settlements);
        write_i16(g_cur_tribe);
    }
}

/* case: a bribe case, as for village_bribe, then the nation's gold (32-bit)
 * answer: the routine's result (one byte), the nation's gold (32-bit), the land each tribe
 *         has sold (one byte each), then the small map's features */
static void run_buy_this_cases(void)
{
    struct surroundings_case surroundings;
    struct bribe_case given;
    i32 gold;
    int nation;
    int index;

    while (read_bribe_case(&surroundings, &given) && read_exactly(&gold, sizeof gold)) {
        nation = surroundings.arguments[2];
        g_nations[nation].gold = gold;
        write_truth(buy_this(given.settlement, nation, surroundings.arguments[0],
                             surroundings.arguments[1]));
        gold = g_nations[nation].gold;
        write_exactly(&gold, sizeof gold);
        for (index = 0; index < BRIBE_TRIBE_COUNT; index++)
            write_exactly(&g_tribes[index].count, 1);
        write_exactly(planes[1], SMALL_MAP_BYTES);
    }
}

/* case: a field case: the column, the row, one number not used
 * answer: the routine's result (one byte) */
static void run_get_field_cases(void)
{
    struct surroundings_case surroundings;
    char worker;

    while (read_field_case(&surroundings)) {
        worker = get_field(surroundings.arguments[0], surroundings.arguments[1]);
        write_exactly(&worker, sizeof worker);
    }
}

#define WORK_PATTERN_SALT 157
#define WORK_PATTERN_BYTES 64
#define EVERYONE_WORKS_INSIDE 127
#define SPECIALTY_NOT_SET 0x5555

/* The colony's jobs and specialities hold a pattern, and it has more people than any field
 * names.
 * case: a field case: the column, the row, one number not used
 * answer: the routine's result, then the speciality it set or SPECIALTY_NOT_SET (16-bit
 *         each) */
static void run_get_yield_type_cases(void)
{
    struct surroundings_case surroundings;
    int specialty;

    while (read_field_case(&surroundings)) {
        fill_with_pattern(g_cur_colony_rec->jobs, WORK_PATTERN_BYTES, WORK_PATTERN_SALT);
        g_cur_colony_rec->pop = EVERYONE_WORKS_INSIDE;
        specialty = SPECIALTY_NOT_SET;
        write_i16(get_yield_type(surroundings.arguments[0], surroundings.arguments[1],
                                 &specialty));
        write_i16(specialty);
    }
}

/* Before each case the two places the routine sets hold NOT_SET.
 * case: a field case: the colonist, two numbers not used
 * answer: the routine's result, then the column and the row it set (16-bit each) */
static void run_colonist_find_cases(void)
{
    struct surroundings_case surroundings;
    int column;
    int row;
    int is_found;

    while (read_field_case(&surroundings)) {
        column = NOT_SET;
        row = NOT_SET;
        is_found = colonist_find((char)surroundings.arguments[0], &column, &row);
        write_i16(is_found);
        write_i16(column);
        write_i16(row);
    }
}

#define BUILDING_COUNT 42
#define CONSTRUCTION_ITEM_COUNT 49
#define MAP_STATUS_COUNT 4
#define BUILDING_BYTE_COUNT 6
#define SECOND_TOWN_HALL 10
#define THIRD_TOWN_HALL 11
#define NO_BUILDING (-1)

/* What follows the surroundings case in both cases about what a colony builds and reaches. */
struct construction_site {
    unsigned char x;
    unsigned char y;
    signed char population;
    unsigned char status;
    unsigned char nation;
    signed char item_under_construction;
    unsigned char warehouse_level;
    unsigned char first_father_byte;
    unsigned char buildings[BUILDING_BYTE_COUNT];
    unsigned char fields_reached[MAP_STATUS_COUNT];
    signed char least_population;
    signed char lesser_building;
    unsigned char kind_of_unit_numbered_as_item;
    unsigned char unused;
};

/* Colony CURRENT_COLONY is current and every byte of it that the site does not give is
 * zero. No building is built up from or into another, but the second town hall into the
 * third. The site's least population and lesser building are those of the building `item`
 * is, when it is one, and the unit whose number is `item` is of the site's kind, when
 * `item` is a construction item. Of the owner's founding fathers the site gives the first
 * byte, and the rest are none. */
static int read_construction_case(struct surroundings_case *surroundings, int item_is_given)
{
    struct construction_site site;
    Colony *colony = &g_colonies[CURRENT_COLONY];
    int building;
    int item;

    if (!(read_surroundings_case(surroundings) && read_exactly(&site, sizeof site)))
        return 0;
    __builtin_memset(colony, 0, sizeof *colony);
    g_cur_colony_idx = CURRENT_COLONY;
    g_cur_colony_rec = colony;
    colony->x = site.x;
    colony->y = site.y;
    colony->pop = site.population;
    colony->status = site.status;
    colony->nation = site.nation;
    colony->item = site.item_under_construction;
    colony->warehouses = site.warehouse_level;
    __builtin_memcpy(colony->flags, site.buildings, BUILDING_BYTE_COUNT);
    __builtin_memcpy(g_ring_tile_count, site.fields_reached, MAP_STATUS_COUNT);
    for (building = 0; building < BUILDING_COUNT; building++) {
        g_buildings[building].min_pop = 0;
        g_buildings[building].prev_level = NO_BUILDING;
        g_buildings[building].next_level = NO_BUILDING;
    }
    g_buildings[SECOND_TOWN_HALL].next_level = THIRD_TOWN_HALL;
    if (site.nation < EUROPEAN_NATION_COUNT) {
        __builtin_memset(g_nations[site.nation].father_bits, 0, FATHER_BYTES);
        g_nations[site.nation].father_bits[0] = site.first_father_byte;
    }
    item = item_is_given ? surroundings->arguments[0] : NO_BUILDING;
    if (item >= 0 && item < BUILDING_COUNT) {
        g_buildings[item].min_pop = site.least_population;
        g_buildings[item].prev_level = site.lesser_building;
    }
    if (item >= 0 && item < CONSTRUCTION_ITEM_COUNT)
        g_units[item].type = site.kind_of_unit_numbered_as_item;
    return 1;
}

/* case: a construction case: the column, the row, one number not used
 * answer: one byte of truth */
static void run_colony_owns_tile_cases(void)
{
    struct surroundings_case surroundings;

    while (read_construction_case(&surroundings, 0))
        write_truth(colony_owns_tile(surroundings.arguments[0], surroundings.arguments[1]));
}

/* case: a construction case: the item, two numbers not used
 * answer: the routine's result (16-bit) */
static void run_eligible_to_build_cases(void)
{
    struct surroundings_case surroundings;

    while (read_construction_case(&surroundings, 1))
        write_i16(eligible_to_build(surroundings.arguments[0]));
}

/* case: a construction case: the item, two numbers not used
 * answer: one byte of truth, then the item the colony is building and its status (one byte
 *         each) */
static void run_try_to_build_cases(void)
{
    struct surroundings_case surroundings;

    while (read_construction_case(&surroundings, 1)) {
        write_truth(try_to_build(surroundings.arguments[0]));
        write_exactly(&g_cur_colony_rec->item, 1);
        write_exactly(&g_cur_colony_rec->status, 1);
    }
}

/* case: a construction case: three numbers not used
 * answer: the routine's result (16-bit) */
static void run_count_eligible_builds_cases(void)
{
    struct surroundings_case surroundings;

    while (read_construction_case(&surroundings, 0))
        write_i16(count_eligible_builds());
}

/* case: a construction case: the number among the items the colony may build, two numbers
 *       not used
 * answer: the routine's result (16-bit) */
static void run_nth_eligible_build_cases(void)
{
    struct surroundings_case surroundings;
    i16 number;

    while (read_construction_case(&surroundings, 0)) {
        number = surroundings.arguments[0];
        write_i16(nth_eligible_build(number));
    }
}

/* case: a field case: the column, the row, one number not used
 * answer: one byte of truth */
static void run_get_indian_cases(void)
{
    struct surroundings_case surroundings;

    while (read_field_case(&surroundings))
        write_truth(get_indian(surroundings.arguments[0], surroundings.arguments[1]));
}

/* case: a surroundings case: the column, the row, the nation
 * answer: the routine's result (16-bit) */
static void run_get_spotting_cases(void)
{
    struct surroundings_case surroundings;

    while (read_surroundings_case(&surroundings))
        write_i16(get_spotting(surroundings.arguments[0], surroundings.arguments[1],
                               surroundings.arguments[2]));
}

/* case: a field case: the column, the row, whether the claim is settled
 * answer: the small map's part of the feature plane */
static void run_set_indian_cases(void)
{
    struct surroundings_case surroundings;

    while (read_field_case(&surroundings)) {
        set_indian(surroundings.arguments[0], surroundings.arguments[1],
                   surroundings.arguments[2]);
        write_exactly(planes[1], SMALL_MAP_BYTES);
    }
}

/* The start of both cases about units among their surroundings; every byte of the first
 * STACK_UNIT_COUNT units that the case does not give is zero:
 *   a surroundings case; for each of the first STACK_UNIT_COUNT units what a stack case
 *   gives, its specialty byte not used; each of those units' orders, then the attack of
 *   every unit type (one byte each) */
static int read_units_in_surroundings(struct surroundings_case *surroundings)
{
    struct stack_unit units[STACK_UNIT_COUNT];
    unsigned char orders[STACK_UNIT_COUNT];
    unsigned char attacks[UNIT_TYPE_COUNT];
    int index;

    if (!(read_surroundings_case(surroundings) && read_exactly(units, sizeof units)
          && read_exactly(orders, sizeof orders) && read_exactly(attacks, sizeof attacks)))
        return 0;
    __builtin_memset(g_units, 0, STACK_UNIT_COUNT * sizeof(Unit));
    for (index = 0; index < STACK_UNIT_COUNT; index++) {
        g_units[index].link = units[index].above;
        g_units[index].link2 = units[index].below;
        g_units[index].x = units[index].x;
        g_units[index].y = units[index].y;
        g_units[index].type = units[index].type;
        g_units[index].flags = units[index].owner_and_flags;
        g_units[index].orders = orders[index];
    }
    for (index = 0; index < UNIT_TYPE_COUNT; index++)
        g_unit_types[index].attack = attacks[index];
    return 1;
}

/* case: units in surroundings: the unit, two numbers not used
 * answer: every byte of the first STACK_UNIT_COUNT units */
static void run_possibly_spot_stack_cases(void)
{
    struct surroundings_case surroundings;

    while (read_units_in_surroundings(&surroundings)) {
        possibly_spot_stack(surroundings.arguments[0]);
        write_exactly(g_units, STACK_UNIT_COUNT * sizeof(Unit));
    }
}

/* case: units in surroundings: the nation, the owner, how many units exist
 * answer: every byte of the first STACK_UNIT_COUNT units */
static void run_unfortify_cases(void)
{
    struct surroundings_case surroundings;

    while (read_units_in_surroundings(&surroundings)) {
        g_game.unit_count = surroundings.arguments[2];
        unfortify(surroundings.arguments[0], surroundings.arguments[1]);
        write_exactly(g_units, STACK_UNIT_COUNT * sizeof(Unit));
    }
}

const struct oracle_runner map_planes_runners[] = {
    { "map_alloc", run_map_alloc_cases },
    { "map_get", run_map_get_cases },
    { "map_loc", run_map_loc_cases },
    { "feature_get", run_feature_get_cases },
    { "feature_loc", run_feature_loc_cases },
    { "feature_set", run_feature_set_cases },
    { "map_plane1_test_bits", run_map_plane1_test_bits_cases },
    { "continent_get", run_continent_get_cases },
    { "continent_loc", run_continent_loc_cases },
    { "continent_at", run_continent_at_cases },
    { "square_region_set", run_square_region_set_cases },
    { "site_get", run_site_get_cases },
    { "site_loc", run_site_loc_cases },
    { "site_routine", run_site_routine_cases },
    { "terrain_is_ocean", run_terrain_is_ocean_cases },
    { "land_region_at", run_land_region_at_cases },
    { "terrain_at", run_terrain_at_cases },
    { "owner_of", run_owner_of_cases },
    { "stack_check", run_stack_check_cases },
    { "get_unit_region", run_get_unit_region_cases },
    { "pick_up_unit", run_pick_up_unit_cases },
    { "find_close_colony", run_find_close_colony_cases },
    { "unit_build_factor", run_unit_build_factor_cases },
    { "find_close_village", run_find_close_village_cases },
    { "is_city", run_is_city_cases },
    { "is_colony", run_is_colony_cases },
    { "is_village", run_is_village_cases },
    { "is_unit", run_is_unit_cases },
    { "is_hostile", run_is_hostile_cases },
    { "is_forest", run_is_forest_cases },
    { "owner_set", run_owner_set_cases },
    { "lost_city_at", run_lost_city_at_cases },
    { "find_village", run_find_village_cases },
    { "move_to_bottom", run_move_to_bottom_cases },
    { "delete_unit", run_delete_unit_cases },
    { "intern", run_intern_cases },
    { "kill_stack", run_kill_stack_cases },
    { "blow_fake_unit", run_blow_fake_unit_cases },
    { "cargo_check", run_cargo_check_cases },
    { "is_anything", run_is_anything_cases },
    { "which_move", run_which_move_cases },
    { "field_index", run_field_index_cases },
    { "in_view", run_in_view_cases },
    { "water_access", run_water_access_cases },
    { "zoc_4", run_zoc_4_cases },
    { "get_valid_square", run_get_valid_square_cases },
    { "get_yield_type", run_get_yield_type_cases },
    { "compute_yield", run_compute_yield_cases },
    { "compute_colony_yield", run_compute_colony_yield_cases },
    { "village_bribe", run_village_bribe_cases },
    { "buy_this", run_buy_this_cases },
    { "get_valid_square_2", run_get_valid_square_2_cases },
    { "square_ok", run_square_ok_cases },
    { "scan_for_one_terrain", run_scan_for_one_terrain_cases },
    { "resource_bonus", run_resource_bonus_cases },
    { "resource_at", run_resource_at_cases },
    { "valid_port", run_valid_port_cases },
    { "ocean_tile_yield", run_ocean_tile_yield_cases },
    { "count_plane1_around", run_count_plane1_around_cases },
    { "scan_for_terrain", run_scan_for_terrain_cases },
    { "adjacent_foreign_owner", run_adjacent_foreign_owner_cases },
    { "zoc_2", run_zoc_2_cases },
    { "zoc", run_zoc_cases },
    { "try_to_build", run_try_to_build_cases },
    { "map_init", run_map_init_cases },
    { "create_village", run_create_village_cases },
    { "colony_tile_nibble", run_colony_tile_nibble_cases },
    { "region_build_factor", run_region_build_factor_cases },
    { "unit_build_another", run_unit_build_another_cases },
    { "set_course_for_europe", run_set_course_for_europe_cases },
    { "get_voyage_delay", run_get_voyage_delay_cases },
    { "get_field", run_get_field_cases },
    { "colonist_find", run_colonist_find_cases },
    { "colony_owns_tile", run_colony_owns_tile_cases },
    { "eligible_to_build", run_eligible_to_build_cases },
    { "count_eligible_builds", run_count_eligible_builds_cases },
    { "nth_eligible_build", run_nth_eligible_build_cases },
    { "get_indian", run_get_indian_cases },
    { "get_spotting", run_get_spotting_cases },
    { "set_indian", run_set_indian_cases },
    { "possibly_spot_stack", run_possibly_spot_stack_cases },
    { "unfortify", run_unfortify_cases },
};
const unsigned map_planes_runner_count = sizeof map_planes_runners / sizeof map_planes_runners[0];

/* game_facts.c -- oracle runners for small routines about the year, the bells a nation
 * needs, founding fathers and treaties, a route stop's orders, terrain, where a unit is, the
 * units on a square, and 32-bit minimum and maximum.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define GAME_FACTS_NATION_PATTERN_SALT 173
#define GAME_FACTS_TRIBE_PATTERN_SALT 59
#define TRIBE_COUNT 8
#define UNIT_TYPE_COUNT 24
#define CHAINED_UNIT_COUNT 8
#define EUROPE 999
#define NOTHING_NOTED (-9)

/* The shared header does not declare these. */
extern int get_order(int slot);
extern void additional_spotting(int u, int bits);
extern int job_name(int spec);
extern int job_available(int job);

extern int InBox(int x, int y, int rx, int ry, int rw, int rh);
extern int on_screen(int x, int y);
extern void revolution_setup(void);
extern int avail_of_father(int nation, int cat);
extern int best_freedom(int nation);
extern int InRect(RECT *r, int x, int y);
extern int on_colony_map(int dx, int dy, int mode);
extern int colony_building_level(int colony, int bit);
extern int passenger(int u);

#define FATHER_COUNT 25

/* Tables the generated list of globals lacks. */
__attribute__((weak)) SpecRec g_spec_recs[28];
__attribute__((weak)) Father g_fathers[FATHER_COUNT];

/* case: the nation, the level of difficulty, the year, the game's flags, the fathers the
 *       nation has, then who controls each European nation (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_freedom_level_cases(void)
{
    i16 arguments[5 + EUROPEAN_NATION_COUNT];
    int nation;

    while (read_exactly(arguments, sizeof arguments)) {
        g_game.difficulty = (unsigned char)arguments[1];
        g_game.year = arguments[2];
        g_game.game_flags = arguments[3];
        g_nations[arguments[0]].fathers = (unsigned char)arguments[4];
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++)
            g_nation_text[nation].control = (signed char)arguments[5 + nation];
        write_i16(freedom_level(arguments[0]));
    }
}

/* case: the year (16-bit)
 * answer: the routine's result (16-bit) */
static void run_Century_cases(void)
{
    i16 year;

    while (read_exactly(&year, sizeof year)) {
        g_game.year = year;
        write_i16(Century());
    }
}

/* case: the unit, the colony, the unit's x, y and flags byte, the colony's x and y, which a
 *       case about Europe does not use (16-bit each)
 * answer: one byte of truth */
static void run_in_port_cases(void)
{
    i16 arguments[7];
    Unit *unit;

    while (read_exactly(arguments, sizeof arguments)) {
        unit = &g_units[arguments[0]];
        unit->x = (unsigned char)arguments[2];
        unit->y = (unsigned char)arguments[3];
        unit->flags = (unsigned char)arguments[4];
        if (arguments[1] != EUROPE) {
            g_colonies[arguments[1]].x = (unsigned char)arguments[5];
            g_colonies[arguments[1]].y = (unsigned char)arguments[6];
        }
        write_truth(in_port(arguments[0], arguments[1]));
    }
}

/* The next two take two 32-bit numbers.
 * case: the two numbers (32-bit each)
 * answer: the routine's result (32-bit) */
static void run_long_choice_cases(long (*choose)(long, long))
{
    i32 numbers[2];
    i32 chosen;

    while (read_exactly(numbers, sizeof numbers)) {
        chosen = choose(numbers[0], numbers[1]);
        write_exactly(&chosen, sizeof chosen);
    }
}

static void run_max_long_cases(void) { run_long_choice_cases(max_long_1018_b375); }
static void run_min_long_cases(void) { run_long_choice_cases(min_long_1018_b3a3); }
static void run_max_long_1030_ec52_cases(void) { run_long_choice_cases(max_long_1030_ec52); }
static void run_max_long_1048_dd87_cases(void) { run_long_choice_cases(max_long_1048_dd87); }
static void run_min_long_1020_a997_cases(void) { run_long_choice_cases(min_long_1020_a997); }
static void run_min_long_1028_e39c_cases(void) { run_long_choice_cases(min_long_1028_e39c); }
static void run_min_long_1048_ddb5_cases(void) { run_long_choice_cases(min_long_1048_ddb5); }

static void fill_patterned_nations(void)
{
    fill_with_pattern(g_nations, EUROPEAN_NATION_COUNT * sizeof(Nation),
                      GAME_FACTS_NATION_PATTERN_SALT);
}

/* The European nations' records hold their pattern before each case.
 * case: the nation, the father, whether the nation is to have him (16-bit each)
 * answer: every byte of the European nations' records */
static void run_set_father_cases(void)
{
    i16 arguments[3];

    while (read_exactly(arguments, sizeof arguments)) {
        fill_patterned_nations();
        set_father(arguments[0], arguments[1], arguments[2]);
        write_exactly(g_nations, EUROPEAN_NATION_COUNT * sizeof(Nation));
    }
}

/* The European nations' and the tribes' records hold their patterns before each case.
 * case: the nation, the other nation, the treaty (16-bit each)
 * answer: the routine's result (16-bit), then every byte of the European nations' records
 *         and of the tribes' */
static void run_set_treaty_cases(void)
{
    i16 arguments[3];

    while (read_exactly(arguments, sizeof arguments)) {
        fill_patterned_nations();
        fill_with_pattern(g_tribes, TRIBE_COUNT * sizeof(Tribe), GAME_FACTS_TRIBE_PATTERN_SALT);
        write_i16(set_treaty(arguments[0], arguments[1], arguments[2]));
        write_exactly(g_nations, EUROPEAN_NATION_COUNT * sizeof(Nation));
        write_exactly(g_tribes, TRIBE_COUNT * sizeof(Tribe));
    }
}

/* The European nations' records hold their pattern before each case.
 * case: the nation (16-bit), the gold it has, the amount to add (32-bit each)
 * answer: every byte of the European nations' records */
static void run_add_gold_cases(void)
{
    i16 nation;
    i32 amounts[2];

    while (read_exactly(&nation, sizeof nation) && read_exactly(amounts, sizeof amounts)) {
        fill_patterned_nations();
        g_nations[nation].gold = amounts[0];
        add_gold(nation, amounts[1]);
        write_exactly(g_nations, EUROPEAN_NATION_COUNT * sizeof(Nation));
    }
}

/* The European nations' and the tribes' records hold their patterns before each case.
 * case: the nation, the other nation, the terms (16-bit each)
 * answer: the routine's result (16-bit), then every byte of the European nations' records
 *         and of the tribes' */
static void run_treaty_change_cases(int (*change_treaty)(int, int, int))
{
    i16 arguments[3];

    while (read_exactly(arguments, sizeof arguments)) {
        fill_patterned_nations();
        fill_with_pattern(g_tribes, TRIBE_COUNT * sizeof(Tribe), GAME_FACTS_TRIBE_PATTERN_SALT);
        write_i16(change_treaty(arguments[0], arguments[1], arguments[2]));
        write_exactly(g_nations, EUROPEAN_NATION_COUNT * sizeof(Nation));
        write_exactly(g_tribes, TRIBE_COUNT * sizeof(Tribe));
    }
}

/* case: as for add_gold, the amount being taken
 * answer: as for add_gold */
static void run_subtract_gold_cases(void)
{
    i16 nation;
    i32 amounts[2];

    while (read_exactly(&nation, sizeof nation) && read_exactly(amounts, sizeof amounts)) {
        fill_patterned_nations();
        g_nations[nation].gold = amounts[0];
        subtract_gold(nation, amounts[1]);
        write_exactly(g_nations, EUROPEAN_NATION_COUNT * sizeof(Nation));
    }
}

static void run_treaty_on_cases(void) { run_treaty_change_cases(treaty_on); }
static void run_treaty_off_cases(void) { run_treaty_change_cases(treaty_off); }

/* case: the route and the stop to make current, the byte the stop's order counts hold, the
 *       routine's two arguments (16-bit each)
 * answer: the byte the stop's order counts hold afterwards */
static void run_set_num_orders_cases(void)
{
    i16 arguments[5];

    while (read_exactly(arguments, sizeof arguments)) {
        set_dest(arguments[0]);
        set_route(arguments[1]);
        g_cur_route_stop->rest[0] = (char)arguments[2];
        set_num_orders(arguments[3], arguments[4]);
        write_exactly(&g_cur_route_stop->rest[0], 1);
    }
}

/* case: the route and the stop to make current, the byte the stop's order counts hold, the
 *       colony (16-bit each)
 * answer: every byte of the stop */
static void run_new_dest_cases(void)
{
    i16 arguments[4];

    while (read_exactly(arguments, sizeof arguments)) {
        set_dest(arguments[0]);
        set_route(arguments[1]);
        g_cur_route_stop->rest[0] = (char)arguments[2];
        new_dest(arguments[3]);
        write_exactly(g_cur_route_stop, sizeof *g_cur_route_stop);
    }
}

/* case: the route and the stop to make current, the order (16-bit each)
 * answer: how far past the start of the stop the routine's result points (16-bit) */
static void run_orders_pointer_cases(void)
{
    i16 arguments[3];

    while (read_exactly(arguments, sizeof arguments)) {
        set_dest(arguments[0]);
        set_route(arguments[1]);
        write_i16((int)(orders_pointer(arguments[2]) - (char *)g_cur_route_stop));
    }
}

#define ROUTE_COUNT 12
#define ROUTE_PATTERN_SALT 67

/* The route table holds its pattern.
 * case: the route and the stop to make current, the order (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_get_order_cases(void)
{
    i16 arguments[3];

    fill_with_pattern(g_routes, ROUTE_COUNT * sizeof(RouteRec), ROUTE_PATTERN_SALT);
    while (read_exactly(arguments, sizeof arguments)) {
        set_dest(arguments[0]);
        set_route(arguments[1]);
        write_i16(get_order(arguments[2]));
    }
}

#define SPOTTED_UNIT_PATTERN_SALT 71

/* The first CHAINED_UNIT_COUNT units hold their pattern apart from the unit below each.
 * case: the unit, the flags, then for each of the first CHAINED_UNIT_COUNT units the unit
 *       below it (16-bit each)
 * answer: every byte of the first CHAINED_UNIT_COUNT units */
static void run_additional_spotting_cases(void)
{
    i16 arguments[2 + CHAINED_UNIT_COUNT];
    int index;

    while (read_exactly(arguments, sizeof arguments)) {
        fill_with_pattern(g_units, CHAINED_UNIT_COUNT * sizeof(Unit), SPOTTED_UNIT_PATTERN_SALT);
        for (index = 0; index < CHAINED_UNIT_COUNT; index++)
            g_units[index].link2 = arguments[2 + index];
        additional_spotting(arguments[0], arguments[1]);
        write_exactly(g_units, CHAINED_UNIT_COUNT * sizeof(Unit));
    }
}

#define SPECIALTY_COUNT 28
#define SPECIALTY_PATTERN_SALT 73

/* The table of specialities holds its pattern.
 * case: the speciality (16-bit)
 * answer: the routine's result (16-bit) */
static void run_job_name_cases(void)
{
    i16 specialty;

    fill_with_pattern(g_spec_recs, SPECIALTY_COUNT * sizeof(SpecRec), SPECIALTY_PATTERN_SALT);
    while (read_exactly(&specialty, sizeof specialty))
        write_i16(job_name(specialty));
}

/* The table of specialities holds its pattern.
 * case: the speciality (16-bit)
 * answer: the routine's result (16-bit) */
static void run_job_desc_cases(void)
{
    i16 specialty;

    fill_with_pattern(g_spec_recs, SPECIALTY_COUNT * sizeof(SpecRec), SPECIALTY_PATTERN_SALT);
    while (read_exactly(&specialty, sizeof specialty))
        write_i16(job_desc(specialty));
}

#define SELECTED_COLONIST 1
#define POPULATION_WITH_THE_SELECTED_COLONIST 3
#define JOBS_WITH_A_BUILDING 19
#define GOODS_KIND_COUNT 16
#define BUILDING_BYTE_COUNT 6

/* The colony of the given number is current and every byte of it that the case does not
 * give is zero; the selected colonist works inside it. Every school in the table of
 * specialities is zero but the one given.
 * case: the job; the selected colonist's speciality; the speciality whose school is given,
 *       and that school; the byte the job's entry in the table of buildings holds, when
 *       the job has one; the number of the current colony; who controls each European
 *       nation (16-bit each); the colony's stock of each kind of goods (16-bit each); the
 *       colony's building bits (one byte each)
 * answer: the routine's result (16-bit) */
static void run_job_available_cases(void)
{
    struct {
        i16 job;
        i16 specialty;
        i16 schooled_specialty;
        i16 school;
        i16 building_of_job;
        i16 colony;
        i16 controls[EUROPEAN_NATION_COUNT];
        i16 stock[GOODS_KIND_COUNT];
        unsigned char buildings[BUILDING_BYTE_COUNT];
    } job_case;
    Colony *colony;
    int nation;

    while (read_exactly(&job_case, sizeof job_case)) {
        colony = &g_colonies[job_case.colony];
        __builtin_memset(colony, 0, sizeof *colony);
        g_cur_colony_idx = job_case.colony;
        g_cur_colony_rec = colony;
        colony->pop = POPULATION_WITH_THE_SELECTED_COLONIST;
        colony->spec[SELECTED_COLONIST] = (unsigned char)job_case.specialty;
        __builtin_memcpy(colony->stock, job_case.stock, sizeof colony->stock);
        __builtin_memcpy(colony->flags, job_case.buildings, BUILDING_BYTE_COUNT);
        g_selected_colonist = SELECTED_COLONIST;
        __builtin_memset(g_spec_recs, 0, SPECIALTY_COUNT * sizeof(SpecRec));
        g_spec_recs[job_case.schooled_specialty].school = job_case.school;
        if (job_case.job >= 0 && job_case.job < JOBS_WITH_A_BUILDING)
            g_building_of_job[job_case.job] = (signed char)job_case.building_of_job;
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++)
            g_nation_text[nation].control = (signed char)job_case.controls[nation];
        write_i16(job_available(job_case.job));
    }
}

/* case: the point's column and row, then the area's corner, width and height (16-bit each)
 * answer: one byte of truth */
static void run_InBox_cases(void)
{
    i16 arguments[6];

    while (read_exactly(arguments, sizeof arguments))
        write_truth(InBox(arguments[0], arguments[1], arguments[2], arguments[3], arguments[4],
                          arguments[5]));
}

/* case: the first and last column shown, the first and last row shown, the square's column
 *       and row (16-bit each)
 * answer: one byte of truth */
static void run_on_screen_cases(void)
{
    i16 arguments[6];

    while (read_exactly(arguments, sizeof arguments)) {
        g_view_x0 = arguments[0];
        g_view_x1 = arguments[1];
        g_view_y0 = arguments[2];
        g_view_y1 = arguments[3];
        write_truth(on_screen(arguments[4], arguments[5]));
    }
}

/* case: the first and last column shown, the first and last row shown, then the area's
 *       first column, first row, count of columns and count of rows (16-bit each)
 * answer: the area's four numbers afterwards, in the same order (16-bit each) */
static void run_ConformToViewSize_cases(void)
{
    i16 arguments[8];
    int area[4];
    int index;

    while (read_exactly(arguments, sizeof arguments)) {
        g_view_x0 = arguments[0];
        g_view_x1 = arguments[1];
        g_view_y0 = arguments[2];
        g_view_y1 = arguments[3];
        for (index = 0; index < 4; index++)
            area[index] = arguments[4 + index];
        ConformToViewSize(&area[0], &area[1], &area[2], &area[3]);
        for (index = 0; index < 4; index++)
            write_i16(area[index]);
    }
}

/* case: the first and last column shown, the first and last row shown, then the area's
 *       first column, first row, last column and last row (16-bit each)
 * answer: the area's four edges afterwards, in the same order (16-bit each) */
static void run_ConformToView_cases(void)
{
    i16 arguments[8];
    int edges[4];
    int index;

    while (read_exactly(arguments, sizeof arguments)) {
        g_view_x0 = arguments[0];
        g_view_x1 = arguments[1];
        g_view_y0 = arguments[2];
        g_view_y1 = arguments[3];
        for (index = 0; index < 4; index++)
            edges[index] = arguments[4 + index];
        ConformToView(&edges[0], &edges[1], &edges[2], &edges[3]);
        for (index = 0; index < 4; index++)
            write_i16(edges[index]);
    }
}

/* case: the mother country (16-bit), then each European nation's colour (one byte each)
 * answer: each European nation's colour afterwards */
static void run_revolution_setup_cases(void)
{
    i16 mother_country;

    while (read_exactly(&mother_country, sizeof mother_country)
           && read_exactly(g_nation_colour, EUROPEAN_NATION_COUNT)) {
        g_game.mother_country_idx = mother_country;
        revolution_setup();
        write_exactly(g_nation_colour, EUROPEAN_NATION_COUNT);
    }
}

#define FATHER_BIT_BYTES 4

/* case: the nation, the category, the year (16-bit each), the bytes of the nation's
 *       founding fathers when it is a European one, then every byte of the table of
 *       founding fathers
 * answer: the routine's result (16-bit) */
static void run_avail_of_father_cases(void)
{
    i16 arguments[3];
    unsigned char father_bits[FATHER_BIT_BYTES];

    while (read_exactly(arguments, sizeof arguments)
           && read_exactly(father_bits, sizeof father_bits)
           && read_exactly(g_fathers, FATHER_COUNT * sizeof(Father))) {
        g_game.year = arguments[2];
        if (arguments[0] >= 0 && arguments[0] < EUROPEAN_NATION_COUNT)
            __builtin_memcpy(g_nations[arguments[0]].father_bits, father_bits, FATHER_BIT_BYTES);
        write_i16(avail_of_father(arguments[0], arguments[1]));
    }
}

/* case: as for avail_of_father
 * answer: the routine's result (16-bit) */
static void run_count_fathers_owned_cases(void)
{
    i16 arguments[3];
    unsigned char father_bits[FATHER_BIT_BYTES];

    while (read_exactly(arguments, sizeof arguments)
           && read_exactly(father_bits, sizeof father_bits)
           && read_exactly(g_fathers, FATHER_COUNT * sizeof(Father))) {
        if (arguments[0] >= 0 && arguments[0] < EUROPEAN_NATION_COUNT)
            __builtin_memcpy(g_nations[arguments[0]].father_bits, father_bits, FATHER_BIT_BYTES);
        write_i16(count_fathers_owned(arguments[0], arguments[1]));
    }
}

/* case: the nation, the father (16-bit each), then the bytes of the nation's founding
 *       fathers when it is a European one
 * answer: the routine's result (16-bit) */
static void run_nation_flag_is_clear_cases(void)
{
    i16 arguments[2];
    unsigned char father_bits[FATHER_BIT_BYTES];

    while (read_exactly(arguments, sizeof arguments)
           && read_exactly(father_bits, sizeof father_bits)) {
        if (arguments[0] >= 0 && arguments[0] < EUROPEAN_NATION_COUNT)
            __builtin_memcpy(g_nations[arguments[0]].father_bits, father_bits, FATHER_BIT_BYTES);
        write_i16(nation_flag_is_clear(arguments[0], arguments[1]));
    }
}

/* case: as for avail_of_father, then the number of fathers the nation has (16-bit)
 * answer: the routine's result (16-bit) */
static void run_best_freedom_cases(void)
{
    i16 arguments[3];
    unsigned char father_bits[FATHER_BIT_BYTES];
    i16 father_count;

    while (read_exactly(arguments, sizeof arguments)
           && read_exactly(father_bits, sizeof father_bits)
           && read_exactly(g_fathers, FATHER_COUNT * sizeof(Father))
           && read_exactly(&father_count, sizeof father_count)) {
        g_game.year = arguments[2];
        __builtin_memcpy(g_nations[arguments[0]].father_bits, father_bits, FATHER_BIT_BYTES);
        g_nations[arguments[0]].fathers = (unsigned char)father_count;
        write_i16(best_freedom(arguments[0]));
    }
}

/* case: the area's left, top, right and bottom edges, the point's column and row (16-bit
 *       each)
 * answer: one byte of truth */
static void run_InRect_cases(void)
{
    i16 arguments[6];
    RECT area;

    while (read_exactly(arguments, sizeof arguments)) {
        area.left = arguments[0];
        area.top = arguments[1];
        area.right = arguments[2];
        area.bottom = arguments[3];
        write_truth(InRect(&area, arguments[4], arguments[5]));
    }
}

/* case: the distance in columns and in rows, the reach (16-bit each)
 * answer: one byte of truth */
static void run_on_colony_map_cases(void)
{
    i16 arguments[3];

    while (read_exactly(arguments, sizeof arguments))
        write_truth(on_colony_map(arguments[0], arguments[1], arguments[2]));
}

#define LEVELLED_COLONY_COUNT 4
#define LEVELLED_COLONY_PATTERN_SALT 79
#define BUILDING_COUNT 42

/* The first LEVELLED_COLONY_COUNT colony records hold their pattern.
 * case: for each building the building it is built up into (one signed byte each), then
 *       the colony and the building (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_colony_building_level_cases(void)
{
    signed char greater_buildings[BUILDING_COUNT];
    i16 arguments[2];
    int building;

    fill_with_pattern(g_colonies, LEVELLED_COLONY_COUNT * sizeof(Colony),
                      LEVELLED_COLONY_PATTERN_SALT);
    while (read_exactly(greater_buildings, sizeof greater_buildings)
           && read_exactly(arguments, sizeof arguments)) {
        for (building = 0; building < BUILDING_COUNT; building++)
            g_buildings[building].next_level = greater_buildings[building];
        write_i16(colony_building_level(arguments[0], arguments[1]));
    }
}

/* case: a map square's terrain byte, as the int the routine takes (16-bit)
 * answer: the routine's result (16-bit) */
static void run_terrain_type_cases(void)
{
    i16 terrain;

    while (read_exactly(&terrain, sizeof terrain))
        write_i16(terrain_type(terrain));
}

/* Before each case the three values the routine sets hold NOTHING_NOTED.
 * case: the column, the row (16-bit each)
 * answer: the three values (16-bit each) */
static void run_arm_indians_cases(void)
{
    i16 arguments[2];

    while (read_exactly(arguments, sizeof arguments)) {
        g_pending_flag = NOTHING_NOTED;
        g_pending_col = NOTHING_NOTED;
        g_pending_row = NOTHING_NOTED;
        arm_indians(arguments[0], arguments[1]);
        write_i16(g_pending_flag);
        write_i16(g_pending_col);
        write_i16(g_pending_row);
    }
}

/* free_galleon changes nothing, so all this shows is that it returns.
 * case: one byte
 * answer: the same byte, written after the call */
static void run_free_galleon_cases(void)
{
    unsigned char marker;

    while (read_exactly(&marker, sizeof marker)) {
        free_galleon(marker);
        write_exactly(&marker, sizeof marker);
    }
}

/* The start of every case about the units on a square: every byte of the first
 * CHAINED_UNIT_COUNT units that the case does not give is zero.
 *   for each of the first CHAINED_UNIT_COUNT units the unit above it, the unit below it and
 *   its type (16-bit each), then the cargo slots and the picture of every unit type (one
 *   byte each), then the unit and the routine's other argument (16-bit each) */
struct square_case {
    i16 units[CHAINED_UNIT_COUNT][3];
    unsigned char type_holds[UNIT_TYPE_COUNT];
    unsigned char type_icons[UNIT_TYPE_COUNT];
    i16 unit;
    i16 argument;
};

static int read_square_case(struct square_case *square_case)
{
    int index;

    if (!read_exactly(square_case, sizeof *square_case))
        return 0;
    __builtin_memset(g_units, 0, CHAINED_UNIT_COUNT * sizeof(Unit));
    for (index = 0; index < CHAINED_UNIT_COUNT; index++) {
        g_units[index].link = square_case->units[index][0];
        g_units[index].link2 = square_case->units[index][1];
        g_units[index].type = (unsigned char)square_case->units[index][2];
    }
    for (index = 0; index < UNIT_TYPE_COUNT; index++) {
        g_unit_types[index].holds = square_case->type_holds[index];
        g_unit_types[index].icon = square_case->type_icons[index];
    }
    return 1;
}

/* case: a square case; the other argument is the number among the units without cargo slots
 * answer: the unit (16-bit) */
static void run_nth_noncarrier_cases(void)
{
    struct square_case square_case;

    while (read_square_case(&square_case))
        write_i16(nth_noncarrier_in_chain(square_case.unit, square_case.argument));
}

/* case: a square case; the other argument is whether a ship is wanted
 * answer: the unit the routine hands back, then its picture (16-bit each) */
static void run_pick_ship_in_chain_cases(void)
{
    struct square_case square_case;
    int shown_unit;
    int icon;

    while (read_square_case(&square_case)) {
        shown_unit = NOTHING_NOTED;
        icon = pick_ship_in_chain(square_case.unit, square_case.argument, &shown_unit);
        write_i16(shown_unit);
        write_i16(icon);
    }
}

/* case: a square case; the other argument is not used. Of each unit type the case's "holds"
 *       byte is its byte of flags here.
 * answer: the routine's result (16-bit) */
static void run_passenger_cases(void)
{
    struct square_case square_case;
    int index;

    while (read_square_case(&square_case)) {
        for (index = 0; index < UNIT_TYPE_COUNT; index++)
            g_unit_types[index].bits = square_case.type_holds[index];
        write_i16(passenger(square_case.unit));
    }
}

const struct oracle_runner game_facts_runners[] = {
    { "freedom_level", run_freedom_level_cases },
    { "Century", run_Century_cases },
    { "in_port", run_in_port_cases },
    { "max_long_1018_b375", run_max_long_cases },
    { "min_long_1018_b3a3", run_min_long_cases },
    { "set_father", run_set_father_cases },
    { "set_treaty", run_set_treaty_cases },
    { "add_gold", run_add_gold_cases },
    { "subtract_gold", run_subtract_gold_cases },
    { "treaty_on", run_treaty_on_cases },
    { "treaty_off", run_treaty_off_cases },
    { "set_num_orders", run_set_num_orders_cases },
    { "new_dest", run_new_dest_cases },
    { "orders_pointer", run_orders_pointer_cases },
    { "get_order", run_get_order_cases },
    { "additional_spotting", run_additional_spotting_cases },
    { "job_name", run_job_name_cases },
    { "job_desc", run_job_desc_cases },
    { "job_available", run_job_available_cases },
    { "InBox", run_InBox_cases },
    { "on_screen", run_on_screen_cases },
    { "ConformToView", run_ConformToView_cases },
    { "ConformToViewSize", run_ConformToViewSize_cases },
    { "revolution_setup", run_revolution_setup_cases },
    { "avail_of_father", run_avail_of_father_cases },
    { "count_fathers_owned", run_count_fathers_owned_cases },
    { "nation_flag_is_clear", run_nation_flag_is_clear_cases },
    { "best_freedom", run_best_freedom_cases },
    { "InRect", run_InRect_cases },
    { "on_colony_map", run_on_colony_map_cases },
    { "colony_building_level", run_colony_building_level_cases },
    { "passenger", run_passenger_cases },
    { "max_long_1030_ec52", run_max_long_1030_ec52_cases },
    { "max_long_1048_dd87", run_max_long_1048_dd87_cases },
    { "min_long_1020_a997", run_min_long_1020_a997_cases },
    { "min_long_1028_e39c", run_min_long_1028_e39c_cases },
    { "min_long_1048_ddb5", run_min_long_1048_ddb5_cases },
    { "terrain_type", run_terrain_type_cases },
    { "arm_indians", run_arm_indians_cases },
    { "free_galleon", run_free_galleon_cases },
    { "nth_noncarrier_in_chain", run_nth_noncarrier_cases },
    { "pick_ship_in_chain", run_pick_ship_in_chain_cases },
};
const unsigned game_facts_runner_count =
    sizeof game_facts_runners / sizeof game_facts_runners[0];

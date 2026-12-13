/* colony_jobs.c -- oracle runners for who does which job in a colony, and some small
 * routines about orders.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

/* The shared header does not declare these. */
extern int nth_guy_in_job(unsigned char job, int nth);
extern void orders_sentry(void);

#define BUILDING_COUNT 42
#define BUILDING_JOB_COUNT 19

/* case: for each building the building it is built up into, then the building of each job
 *       (one signed byte each), then the job (16-bit)
 * answer: the routine's result (16-bit) */
static void run_job_is_useful_cases(void)
{
    signed char greater_buildings[BUILDING_COUNT];
    signed char buildings_of_jobs[BUILDING_JOB_COUNT];
    i16 job;
    int index;

    while (read_exactly(greater_buildings, sizeof greater_buildings)
           && read_exactly(buildings_of_jobs, sizeof buildings_of_jobs)
           && read_exactly(&job, sizeof job)) {
        for (index = 0; index < BUILDING_COUNT; index++)
            g_buildings[index].next_level = greater_buildings[index];
        for (index = 0; index < BUILDING_JOB_COUNT; index++)
            g_building_of_job[index] = buildings_of_jobs[index];
        write_i16(job_is_useful(job));
    }
}

#define JOB_UNIT_KIND_COUNT 9

/* case: the unit kind of each job from the colonist's on (one signed byte each), then the
 *       job (16-bit)
 * answer: the routine's result (16-bit) */
static void run_unit_of_job_cases(void)
{
    signed char job_unit_kinds[JOB_UNIT_KIND_COUNT];
    i16 job;

    while (read_exactly(job_unit_kinds, sizeof job_unit_kinds) && read_exactly(&job, sizeof job)) {
        __builtin_memcpy(g_job_unit_type, job_unit_kinds, sizeof job_unit_kinds);
        write_i16(unit_of_job(job));
    }
}

#define COLONY_JOBS_PATTERN_SALT 151
#define PATTERNED_COLONY_COUNT 2

/* The first colony is current; it and the next hold their pattern apart from the first
 * colony's population. */
static void make_patterned_colony_current(int population)
{
    fill_with_pattern(g_colonies, PATTERNED_COLONY_COUNT * sizeof(Colony),
                      COLONY_JOBS_PATTERN_SALT);
    g_cur_colony_rec = &g_colonies[0];
    g_cur_colony_rec->pop = (signed char)population;
}

/* case: the byte the colony's population holds, the job, which of those doing it (16-bit
 *       each)
 * answer: the routine's result (16-bit) */
static void run_nth_guy_in_job_cases(void)
{
    i16 arguments[3];

    while (read_exactly(arguments, sizeof arguments)) {
        make_patterned_colony_current(arguments[0]);
        write_i16(nth_guy_in_job((unsigned char)arguments[1], arguments[2]));
    }
}

/* case: the byte the colony's population holds, the speciality (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_specialty_count_cases(void)
{
    i16 arguments[2];

    while (read_exactly(arguments, sizeof arguments)) {
        make_patterned_colony_current(arguments[0]);
        write_i16(specialty_count(arguments[1]));
    }
}

#define REBEL_COLONY_COUNT 4
#define NO_NATION (-1)
#define SIMON_BOLIVAR_BYTE 2
#define SIMON_BOLIVAR_BIT 0x04

struct rebel_colony {
    unsigned char nation;
    signed char population;
    i32 bells;
    i32 bells_for_full_support;
} __attribute__((packed));

/* Before each case no European power has a founding father.
 * case: how many colonies there are, the nation asked about, the European power to give
 *       Simon Bolivar or NO_NATION (16-bit each), then REBEL_COLONY_COUNT colonies: the
 *       nation and the population (one byte each), the bells and the bells for full
 *       support (32-bit each)
 * answer: the routine's result, the colony number the game remembers afterwards and the
 *         record that is current (16-bit each) */
static void run_rebel_level_cases(void)
{
    i16 arguments[3];
    struct rebel_colony colonies[REBEL_COLONY_COUNT];
    int index;

    while (read_exactly(arguments, sizeof arguments) && read_exactly(colonies, sizeof colonies)) {
        for (index = 0; index < EUROPEAN_NATION_COUNT; index++)
            __builtin_memset(g_nations[index].father_bits, 0, sizeof g_nations[index].father_bits);
        if (arguments[2] != NO_NATION)
            g_nations[arguments[2]].father_bits[SIMON_BOLIVAR_BYTE] = SIMON_BOLIVAR_BIT;
        for (index = 0; index < REBEL_COLONY_COUNT; index++) {
            g_colonies[index].nation = colonies[index].nation;
            g_colonies[index].pop = colonies[index].population;
            g_colonies[index].bells = colonies[index].bells;
            g_colonies[index].bells_cap = colonies[index].bells_for_full_support;
        }
        g_game.colony_count = arguments[0];
        g_cur_colony_idx = -1;
        g_cur_colony_rec = &g_colonies[REBEL_COLONY_COUNT - 1];
        write_i16(rebel_level(arguments[1]));
        write_i16(g_cur_colony_idx);
        write_i16((int)(g_cur_colony_rec - g_colonies));
    }
}

/* case: the point's x and y (16-bit each)
 * answer: one byte of truth */
static void run_inShipyard_cases(void)
{
    i16 point[2];

    while (read_exactly(point, sizeof point))
        write_truth(inShipyard(point[0], point[1]));
}

#define ORDERED_ROUTE_COUNT 12
#define ORDERED_ROUTE_PATTERN_SALT 163

/* Before each case the route table holds its pattern.
 * case: the route and the stop to make current, the order, the goods (16-bit each)
 * answer: every byte of the route table */
static void run_set_order_cases(void)
{
    i16 arguments[4];

    while (read_exactly(arguments, sizeof arguments)) {
        fill_with_pattern(g_routes, ORDERED_ROUTE_COUNT * sizeof(RouteRec),
                          ORDERED_ROUTE_PATTERN_SALT);
        set_dest(arguments[0]);
        set_route(arguments[1]);
        set_order(arguments[2], arguments[3]);
        write_exactly(g_routes, ORDERED_ROUTE_COUNT * sizeof(RouteRec));
    }
}

#define SENTRY_UNIT_COUNT 8
#define SENTRY_UNIT_PATTERN_SALT 167

/* Before each case the first SENTRY_UNIT_COUNT units hold their pattern.
 * case: the unit the player is giving orders to (16-bit)
 * answer: every byte of the first SENTRY_UNIT_COUNT units */
static void run_orders_sentry_cases(void)
{
    i16 selected_unit;

    while (read_exactly(&selected_unit, sizeof selected_unit)) {
        fill_with_pattern(g_units, SENTRY_UNIT_COUNT * sizeof(Unit), SENTRY_UNIT_PATTERN_SALT);
        g_game.selected_unit = selected_unit;
        orders_sentry();
        write_exactly(g_units, SENTRY_UNIT_COUNT * sizeof(Unit));
    }
}

/* case: the game's flags, the speciality (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_next_improve_cases(void)
{
    i16 arguments[2];

    while (read_exactly(arguments, sizeof arguments)) {
        g_game.game_flags = arguments[0];
        write_i16(next_improve(arguments[1]));
    }
}

/* case: the kind of unit (16-bit)
 * answer: the routine's result (16-bit) */
static void run_purchase_available_cases(void)
{
    i16 kind;

    while (read_exactly(&kind, sizeof kind))
        write_i16(purchase_available(kind));
}

/* case: the state, the taps (16-bit each)
 * answer: the routine's result, then the state afterwards (16-bit each) */
static void run_crc_cases(void)
{
    i16 arguments[2];
    int state;

    while (read_exactly(arguments, sizeof arguments)) {
        state = arguments[0];
        write_i16(crc(&state, arguments[1]));
        write_i16(state);
    }
}

#define UPKEEP_NATION_PATTERN_SALT 173

/* Before each case the European powers hold their pattern.
 * case: the European power to make current, the byte its flags hold (16-bit each)
 * answer: every byte of the European powers */
static void run_assess_upkeep_cases(void)
{
    i16 arguments[2];

    while (read_exactly(arguments, sizeof arguments)) {
        fill_with_pattern(g_nations, EUROPEAN_NATION_COUNT * sizeof(Nation),
                          UPKEEP_NATION_PATTERN_SALT);
        g_nations[arguments[0]].flags = (unsigned char)arguments[1];
        set_europe(arguments[0]);
        assess_upkeep();
        write_exactly(g_nations, EUROPEAN_NATION_COUNT * sizeof(Nation));
    }
}

/* case: the column and the row of one square, then of another (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_chebyshev_distance_xy_cases(void)
{
    i16 arguments[4];

    while (read_exactly(arguments, sizeof arguments))
        write_i16(chebyshev_distance_xy(arguments[0], arguments[1], arguments[2],
                                        arguments[3]));
}

/* case: the place, the number of entries (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_wrap_index_cases(void)
{
    i16 arguments[2];

    while (read_exactly(arguments, sizeof arguments))
        write_i16(wrap_index(arguments[0], arguments[1]));
}

/* case: the terrain (16-bit)
 * answer: the routine's result (16-bit, widened with its sign) */
static void run_terrain_tile_index_cases(void)
{
    i16 terrain;

    while (read_exactly(&terrain, sizeof terrain))
        write_i16(terrain_tile_index(terrain));
}

/* case: the goods (16-bit)
 * answer: the routine's result (16-bit) */
static void run_fold_goods_index_cases(void)
{
    i16 goods;

    while (read_exactly(&goods, sizeof goods))
        write_i16(fold_goods_index(goods));
}

#define COLONY_LIST_ENTRIES 32
#define COLONY_PROGRESS_BYTES 16

/* The colony is the patterned one, with lists of the case's own.
 * case: the byte the colony's population holds (16-bit), then the job of each of the
 *       colony's entries and the speciality of each (one byte each)
 * answer: the routine's result (16-bit) */
static void run_experts_at_work_cases(void)
{
    i16 population;
    unsigned char jobs[COLONY_LIST_ENTRIES];
    unsigned char specialties[COLONY_LIST_ENTRIES];

    while (read_exactly(&population, sizeof population) && read_exactly(jobs, sizeof jobs)
           && read_exactly(specialties, sizeof specialties)) {
        make_patterned_colony_current(population);
        __builtin_memcpy(g_cur_colony_rec->jobs, jobs, sizeof jobs);
        __builtin_memcpy(g_cur_colony_rec->spec, specialties, sizeof specialties);
        write_i16(experts_at_work());
    }
}

/* The colony is the patterned one, with teaching progress of the case's own.
 * case: the byte the colony's population holds, the colonist (16-bit each), then the
 *       bytes of the colony's teaching progress
 * answer: the routine's result (16-bit) */
static void run_spec_nibble_tier_cases(void)
{
    i16 arguments[2];
    unsigned char progress[COLONY_PROGRESS_BYTES];

    while (read_exactly(arguments, sizeof arguments) && read_exactly(progress, sizeof progress)) {
        make_patterned_colony_current(arguments[0]);
        __builtin_memcpy(g_cur_colony_rec->teach_progress, progress, sizeof progress);
        write_i16(spec_nibble_tier(arguments[1]));
    }
}

const struct oracle_runner colony_jobs_runners[] = {
    { "chebyshev_distance_xy", run_chebyshev_distance_xy_cases },
    { "wrap_index", run_wrap_index_cases },
    { "terrain_tile_index", run_terrain_tile_index_cases },
    { "fold_goods_index", run_fold_goods_index_cases },
    { "experts_at_work", run_experts_at_work_cases },
    { "spec_nibble_tier", run_spec_nibble_tier_cases },
    { "next_improve", run_next_improve_cases },
    { "purchase_available", run_purchase_available_cases },
    { "crc", run_crc_cases },
    { "assess_upkeep", run_assess_upkeep_cases },
    { "job_is_useful", run_job_is_useful_cases },
    { "unit_of_job", run_unit_of_job_cases },
    { "nth_guy_in_job", run_nth_guy_in_job_cases },
    { "specialty_count", run_specialty_count_cases },
    { "rebel_level", run_rebel_level_cases },
    { "inShipyard", run_inShipyard_cases },
    { "set_order", run_set_order_cases },
    { "orders_sentry", run_orders_sentry_cases },
};
const unsigned colony_jobs_runner_count =
    sizeof colony_jobs_runners / sizeof colony_jobs_runners[0];

/* unit_orders.c -- oracle runners for the routines about a unit's destination, who has seen
 * it, what it carries, the goods a job needs and a colonist's number in its colony.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define UNIT_ORDERS_PATTERN_SALT 83

/* The unit record a case is about holds this pattern before the case changes it. */
static Unit *patterned_unit(int unit)
{
    fill_with_pattern(&g_units[unit], sizeof(Unit), UNIT_ORDERS_PATTERN_SALT);
    return &g_units[unit];
}

/* case: the unit, the byte its record keeps the route and destination in (16-bit each)
 * answer: the destination (16-bit) */
static void run_get_unit_dest_cases(void)
{
    i16 arguments[2];

    while (read_exactly(arguments, sizeof arguments)) {
        g_units[arguments[0]].spec = (char)arguments[1];
        write_i16(get_unit_dest(arguments[0]));
    }
}

/* case: the unit, the byte its record keeps the route and destination in, the destination
 *       to set (16-bit each)
 * answer: every byte of the unit's record */
static void run_set_unit_dest_cases(void)
{
    i16 arguments[3];
    Unit *unit;

    while (read_exactly(arguments, sizeof arguments)) {
        unit = patterned_unit(arguments[0]);
        unit->spec = (char)arguments[1];
        set_unit_dest(arguments[0], arguments[2]);
        write_exactly(unit, sizeof *unit);
    }
}

/* A negative unit is no unit; the answer is then the first unit's record, which must be
 * unchanged.
 * case: the unit, the byte the reported record's flags hold, the nation (16-bit each)
 * answer: every byte of the reported record */
static void run_spot_unit_cases(void)
{
    i16 arguments[3];
    Unit *reported;

    while (read_exactly(arguments, sizeof arguments)) {
        reported = patterned_unit(arguments[0] < 0 ? 0 : arguments[0]);
        reported->flags = (unsigned char)arguments[1];
        spot_unit(arguments[0], arguments[2]);
        write_exactly(reported, sizeof *reported);
    }
}

#define CARGO_BYTE_COUNT 3
#define AMOUNT_BYTE_COUNT 6

/* case: the unit and its count of cargo slots (16-bit each), its CARGO_BYTE_COUNT cargo
 *       bytes, its AMOUNT_BYTE_COUNT amount bytes, one unused byte, then the goods to find
 *       and the amount the game has noted beforehand (16-bit each)
 * answer: the slot found, the amount the game has noted afterwards (16-bit each) */
static void run_find_cargo_cases(void)
{
    i16 unit_and_count[2];
    unsigned char holds[CARGO_BYTE_COUNT + AMOUNT_BYTE_COUNT + 1];
    i16 goods_and_noted[2];
    Unit *unit;

    while (read_exactly(unit_and_count, sizeof unit_and_count) && read_exactly(holds, sizeof holds)
           && read_exactly(goods_and_noted, sizeof goods_and_noted)) {
        unit = patterned_unit(unit_and_count[0]);
        unit->cargo_count = (unsigned char)unit_and_count[1];
        __builtin_memcpy(unit->cargo, holds, CARGO_BYTE_COUNT);
        __builtin_memcpy(unit->hold.amount, holds + CARGO_BYTE_COUNT, AMOUNT_BYTE_COUNT);
        g_cargo_amount = goods_and_noted[1];
        write_i16(find_cargo(unit_and_count[0], goods_and_noted[0]));
        write_i16(g_cargo_amount);
    }
}

#define JOB_GOODS_CAPACITY 4
#define NO_GOODS_WRITTEN (-9)

/* Before each case every entry of the list holds NO_GOODS_WRITTEN.
 * case: the job (16-bit)
 * answer: how many goods, then the JOB_GOODS_CAPACITY entries of the list (16-bit each) */
static void run_job_cargo_cases(void)
{
    i16 job;
    int goods[JOB_GOODS_CAPACITY];
    int index;

    while (read_exactly(&job, sizeof job)) {
        for (index = 0; index < JOB_GOODS_CAPACITY; index++)
            goods[index] = NO_GOODS_WRITTEN;
        write_i16(job_cargo(goods, job));
        for (index = 0; index < JOB_GOODS_CAPACITY; index++)
            write_i16(goods[index]);
    }
}

#define CHAINED_UNIT_COUNT 8
#define UNIT_TYPE_COUNT 24
#define UNIT_TYPE_JOB_PATTERN_SALT 211

/* The job of each unit type holds its pattern, which makes some types colonists and others
 * not. The first colony record is current.
 * case: for each of the first CHAINED_UNIT_COUNT units the unit below it and its type
 *       (16-bit each), then the top unit of the colony's square, the unit asked about and
 *       the byte the colony's population holds (16-bit each)
 * answer: the unit's number among the colony's people (16-bit) */
static void run_guy_number_of_unit_cases(void)
{
    i16 units[CHAINED_UNIT_COUNT][2];
    i16 arguments[3];
    int unit;

    fill_with_pattern(g_unit_type_class, UNIT_TYPE_COUNT, UNIT_TYPE_JOB_PATTERN_SALT);
    g_cur_colony_rec = &g_colonies[0];
    while (read_exactly(units, sizeof units) && read_exactly(arguments, sizeof arguments)) {
        for (unit = 0; unit < CHAINED_UNIT_COUNT; unit++) {
            g_units[unit].link2 = units[unit][0];
            g_units[unit].type = (unsigned char)units[unit][1];
        }
        g_tile_first_unit = arguments[0];
        g_cur_colony_rec->pop = (signed char)arguments[2];
        write_i16(guy_number_of_unit(arguments[1]));
    }
}

const struct oracle_runner unit_orders_runners[] = {
    { "get_unit_dest", run_get_unit_dest_cases },
    { "set_unit_dest", run_set_unit_dest_cases },
    { "spot_unit", run_spot_unit_cases },
    { "find_cargo", run_find_cargo_cases },
    { "job_cargo", run_job_cargo_cases },
    { "guy_number_of_unit", run_guy_number_of_unit_cases },
};
const unsigned unit_orders_runner_count = sizeof unit_orders_runners / sizeof unit_orders_runners[0];

/* unit_lookup.c -- oracle runners for the routines that find a unit in the unit table or
 * answer a question about one.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define UNIT_TABLE_CAPACITY 301
#define UNIT_TYPE_COUNT 24
#define UNIT_TYPE_PATTERN_SALT 149
#define FATHER_BYTE_COUNT 4

/* The original defines this in load_map_file, which is not linked here. */
__attribute__((weak)) MapSize g_map_size;

static void fill_unit_and_type_tables(void)
{
    fill_read_only_tables();
    fill_with_pattern(g_unit_types, UNIT_TYPE_COUNT * sizeof(UnitType), UNIT_TYPE_PATTERN_SALT);
}

static void write_unit_record(int unit)
{
    write_exactly(&g_units[unit], sizeof(Unit));
}

/* The unit and unit-type tables hold the position pattern apart from what a case sets.
 * case: the unit (16-bit); its type, speciality and second flags bytes; the icon byte of its
 *       type. The type must be below UNIT_TYPE_COUNT.
 * answer: the icon (16-bit) */
static void run_UnitIcon_cases(void)
{
    struct { i16 unit; unsigned char type, spec, flags2, type_icon; } icon_case;
    Unit unit_in_pattern;
    unsigned char icon_in_pattern;

    fill_unit_and_type_tables();
    while (read_exactly(&icon_case, sizeof icon_case)) {
        Unit *unit = &g_units[icon_case.unit];
        UnitType *type = &g_unit_types[icon_case.type];

        unit_in_pattern = *unit;
        icon_in_pattern = type->icon;
        unit->type = icon_case.type;
        unit->spec = (signed char)icon_case.spec;
        unit->flags2 = icon_case.flags2;
        type->icon = icon_case.type_icon;
        write_i16(UnitIcon(icon_case.unit));
        *unit = unit_in_pattern;
        type->icon = icon_in_pattern;
    }
}

#define CHAINED_UNIT_COUNT 8

/* What every case about the colony square's chain of units starts with:
 *   for each of the first CHAINED_UNIT_COUNT units the unit below it (16-bit);
 *   the type of each of those units (one byte each, below UNIT_TYPE_COUNT);
 *   the job byte of every unit type;
 *   the unit at the top of the chain (16-bit). */
struct chain_case {
    i16 units_below[CHAINED_UNIT_COUNT];
    unsigned char types[CHAINED_UNIT_COUNT];
    signed char type_jobs[UNIT_TYPE_COUNT];
    i16 first_unit;
};

static void set_up_chain_case(const struct chain_case *chain_case)
{
    int unit;

    for (unit = 0; unit < CHAINED_UNIT_COUNT; unit++) {
        g_units[unit].link2 = chain_case->units_below[unit];
        g_units[unit].type = chain_case->types[unit];
    }
    __builtin_memcpy(g_unit_type_class, chain_case->type_jobs, UNIT_TYPE_COUNT);
    g_tile_first_unit = chain_case->first_unit;
}

/* case: a chain case, then the place asked for (16-bit)
 * answer: the unit found (16-bit) */
static void run_nth_unit_with_job_cases(void)
{
    struct chain_case chain_case;
    i16 place;

    fill_unit_and_type_tables();
    while (read_exactly(&chain_case, sizeof chain_case) && read_exactly(&place, sizeof place)) {
        set_up_chain_case(&chain_case);
        write_i16(nth_unit_with_job(place));
    }
}

/* case: a chain case, then the unit asked about, the current colony's record (16-bit each)
 *       and that colony's population byte
 * answer: the colonist number (16-bit) */
static void run_guy_number_of_unit_cases(void)
{
    struct chain_case chain_case;
    i16 arguments[2];
    signed char population;

    fill_unit_and_type_tables();
    while (read_exactly(&chain_case, sizeof chain_case) && read_exactly(arguments, sizeof arguments)
           && read_exactly(&population, sizeof population)) {
        set_up_chain_case(&chain_case);
        g_cur_colony_rec = &g_colonies[arguments[1]];
        g_cur_colony_rec->pop = population;
        write_i16(guy_number_of_unit(arguments[0]));
        g_cur_colony_rec->pop = 0;
    }
}

/* case: the unit count, the nation whose turn it is, the map's width and height, the unit
 *       (16-bit each); the unit's x, y, type, flags, second flags, moves used and orders
 *       bytes; the moves byte of its type; the four bytes of founding-father bits, given to
 *       every European nation. A unit outside the table is given no record. The type must be
 *       below UNIT_TYPE_COUNT.
 * answer: whether the unit is active (one byte) */
static void run_unit_is_active_cases(void)
{
    struct {
        i16 unit_count, turn_nation, map_width, map_height, unit;
        unsigned char x, y, type, flags, flags2, moves_used, orders, type_moves;
        unsigned char fathers[FATHER_BYTE_COUNT];
    } active_case;
    Unit unit_in_pattern;
    unsigned char moves_in_pattern;
    int nation;

    fill_unit_and_type_tables();
    while (read_exactly(&active_case, sizeof active_case)) {
        int is_in_table = active_case.unit >= 0 && active_case.unit < UNIT_TABLE_CAPACITY;
        Unit *unit = &g_units[is_in_table ? active_case.unit : 0];
        UnitType *type = &g_unit_types[active_case.type];

        g_game.unit_count = active_case.unit_count;
        g_game.turn_nation = active_case.turn_nation;
        g_map_size.w = active_case.map_width;
        g_map_size.h = active_case.map_height;
        unit_in_pattern = *unit;
        moves_in_pattern = type->moves;
        if (is_in_table) {
            unit->x = active_case.x;
            unit->y = active_case.y;
            unit->type = active_case.type;
            unit->flags = active_case.flags;
            unit->flags2 = active_case.flags2;
            unit->moves_used = active_case.moves_used;
            unit->orders = active_case.orders;
            type->moves = active_case.type_moves;
        }
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++)
            __builtin_memcpy(g_nations[nation].father_bits, active_case.fathers, FATHER_BYTE_COUNT);
        write_truth(unit_is_active(active_case.unit));
        *unit = unit_in_pattern;
        type->moves = moves_in_pattern;
    }
}

/* case: the unit, the number to store (16-bit each), the unit's speciality byte beforehand
 * answer: the unit's whole record afterwards */
static void run_set_unit_dest_cases(void)
{
    i16 arguments[2];
    unsigned char spec_before;
    Unit unit_in_pattern;

    fill_read_only_tables();
    while (read_exactly(arguments, sizeof arguments) && read_exactly(&spec_before, sizeof spec_before)) {
        unit_in_pattern = g_units[arguments[0]];
        g_units[arguments[0]].spec = (signed char)spec_before;
        set_unit_dest(arguments[0], arguments[1]);
        write_unit_record(arguments[0]);
        g_units[arguments[0]] = unit_in_pattern;
    }
}

/* case: the unit, the nation (16-bit each), the flags byte beforehand of the unit, or of
 *       unit 0 when the unit's number is negative
 * answer: the whole record afterwards of that unit, or of unit 0 */
static void run_spot_unit_cases(void)
{
    i16 arguments[2];
    unsigned char flags_before;
    Unit unit_in_pattern;

    fill_read_only_tables();
    while (read_exactly(arguments, sizeof arguments) && read_exactly(&flags_before, sizeof flags_before)) {
        int unit_shown = arguments[0] >= 0 ? arguments[0] : 0;

        unit_in_pattern = g_units[unit_shown];
        g_units[unit_shown].flags = flags_before;
        spot_unit(arguments[0], arguments[1]);
        write_unit_record(unit_shown);
        g_units[unit_shown] = unit_in_pattern;
    }
}

#define CARGO_BYTE_COUNT 3
#define CARGO_AMOUNT_COUNT 6

/* case: the unit, the goods, the amount left by an earlier search (16-bit each); the unit's
 *       cargo count, its three cargo bytes and its six cargo amounts
 * answer: the slot found, the amount left for the caller (16-bit each) */
static void run_find_cargo_cases(void)
{
    i16 arguments[3];
    struct { unsigned char count, cargo[CARGO_BYTE_COUNT], amounts[CARGO_AMOUNT_COUNT]; } hold;
    Unit unit_in_pattern;

    fill_read_only_tables();
    while (read_exactly(arguments, sizeof arguments) && read_exactly(&hold, sizeof hold)) {
        Unit *unit = &g_units[arguments[0]];

        unit_in_pattern = *unit;
        unit->cargo_count = hold.count;
        __builtin_memcpy(unit->cargo, hold.cargo, sizeof hold.cargo);
        __builtin_memcpy(unit->hold.amount, hold.amounts, sizeof hold.amounts);
        g_cargo_amount = arguments[2];
        write_i16(find_cargo(arguments[0], arguments[1]));
        write_i16(g_cargo_amount);
        *unit = unit_in_pattern;
    }
}

const struct oracle_runner unit_lookup_runners[] = {
    { "UnitIcon", run_UnitIcon_cases },
    { "nth_unit_with_job", run_nth_unit_with_job_cases },
    { "guy_number_of_unit", run_guy_number_of_unit_cases },
    { "unit_is_active", run_unit_is_active_cases },
    { "set_unit_dest", run_set_unit_dest_cases },
    { "spot_unit", run_spot_unit_cases },
    { "find_cargo", run_find_cargo_cases },
};
const unsigned unit_lookup_runner_count = sizeof unit_lookup_runners / sizeof unit_lookup_runners[0];

/* unit_facts.c -- oracle runners for the routines that answer a question about one unit, a
 * speciality or a tribe.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

#define UNIT_TYPE_COUNT 24
#define UNIT_TYPE_PATTERN_SALT 149
#define UNIT_TYPE_JOB_PATTERN_SALT 211
#define FATHER_BYTE_COUNT 4
#define TYPE_STATISTIC_COUNT 4

/* The start of every case about a unit, 16 bytes:
 *   the unit's number (16-bit); its type, flags, second flags, cargo count and speciality bytes;
 *   the four bytes of founding-father bits, given to every European nation;
 *   the moves, defence, attack and holds bytes of the unit's type; the type's job byte.
 * Everything else in the unit, nation and unit-type tables is the position pattern. The type
 * must be below UNIT_TYPE_COUNT. */
struct unit_case {
    i16 unit;
    unsigned char type, flags, flags2, cargo_count, spec;
    unsigned char fathers[FATHER_BYTE_COUNT];
    unsigned char type_statistics[TYPE_STATISTIC_COUNT];
    signed char type_job;
};

/* What a case overwrote, so that the next case starts from the pattern again. */
struct pattern_kept {
    Unit unit;
    UnitType type;
    signed char type_job;
    unsigned char fathers[EUROPEAN_NATION_COUNT][FATHER_BYTE_COUNT];
};

static void fill_unit_fact_tables(void)
{
    fill_read_only_tables();
    fill_with_pattern(g_unit_types, UNIT_TYPE_COUNT * sizeof(UnitType), UNIT_TYPE_PATTERN_SALT);
    fill_with_pattern(g_unit_type_class, UNIT_TYPE_COUNT, UNIT_TYPE_JOB_PATTERN_SALT);
}

static int read_unit_case(struct unit_case *unit_case)
{
    return read_exactly(unit_case, sizeof *unit_case);
}

static void set_up_unit_case(const struct unit_case *unit_case, struct pattern_kept *kept)
{
    Unit *unit = &g_units[unit_case->unit];
    UnitType *type = &g_unit_types[unit_case->type];
    int nation;

    kept->unit = *unit;
    kept->type = *type;
    kept->type_job = g_unit_type_class[unit_case->type];
    unit->type = unit_case->type;
    unit->flags = unit_case->flags;
    unit->flags2 = unit_case->flags2;
    unit->cargo_count = unit_case->cargo_count;
    unit->spec = (char)unit_case->spec;
    type->moves = unit_case->type_statistics[0];
    type->defence = unit_case->type_statistics[1];
    type->attack = unit_case->type_statistics[2];
    type->holds = unit_case->type_statistics[3];
    g_unit_type_class[unit_case->type] = unit_case->type_job;
    for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++) {
        __builtin_memcpy(kept->fathers[nation], g_nations[nation].father_bits, FATHER_BYTE_COUNT);
        __builtin_memcpy(g_nations[nation].father_bits, unit_case->fathers, FATHER_BYTE_COUNT);
    }
}

static void put_pattern_back(const struct unit_case *unit_case, const struct pattern_kept *kept)
{
    int nation;

    g_units[unit_case->unit] = kept->unit;
    g_unit_types[unit_case->type] = kept->type;
    g_unit_type_class[unit_case->type] = kept->type_job;
    for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++)
        __builtin_memcpy(g_nations[nation].father_bits, kept->fathers[nation], FATHER_BYTE_COUNT);
}

/* case: a unit case
 * answer: the movement allowance (one byte) */
static void run_move_rate_cases(void)
{
    struct unit_case unit_case;
    struct pattern_kept kept;
    unsigned char moves;

    fill_unit_fact_tables();
    while (read_unit_case(&unit_case)) {
        set_up_unit_case(&unit_case, &kept);
        moves = move_rate(unit_case.unit);
        write_exactly(&moves, sizeof moves);
        put_pattern_back(&unit_case, &kept);
    }
}

enum turn_ender { END_UNIT_TURN, ORDERS_HOLD, PERFORM_ORDERS_FORTIFY };

/* case: a unit case, the selected unit (16-bit), the six numbers the turn routines keep
 *       (16-bit each)
 * answer: how much of the unit's movement allowance is spent and its orders (one byte
 *         each), the six numbers afterwards */
static void run_turn_ender_cases(enum turn_ender ender)
{
    struct unit_case unit_case;
    struct pattern_kept kept;
    i16 selected_unit;

    fill_unit_fact_tables();
    while (read_unit_case(&unit_case) && read_exactly(&selected_unit, sizeof selected_unit)
           && read_exactly(&g_game_brains, sizeof g_game_brains)) {
        set_up_unit_case(&unit_case, &kept);
        g_game.selected_unit = selected_unit;
        if (ender == END_UNIT_TURN)
            end_unit_turn(unit_case.unit);
        else if (ender == ORDERS_HOLD)
            orders_hold();
        else
            perform_orders_fortify(unit_case.unit);
        write_exactly(&g_units[unit_case.unit].moves_used, 1);
        write_exactly(&g_units[unit_case.unit].orders, 1);
        write_exactly(&g_game_brains, sizeof g_game_brains);
        put_pattern_back(&unit_case, &kept);
    }
}

static void run_end_unit_turn_cases(void) { run_turn_ender_cases(END_UNIT_TURN); }
static void run_orders_hold_cases(void) { run_turn_ender_cases(ORDERS_HOLD); }
static void run_perform_orders_fortify_cases(void) { run_turn_ender_cases(PERFORM_ORDERS_FORTIFY); }

/* case: a unit case
 * answer: the job (16-bit) */
static void run_job_of_unit_cases(void)
{
    struct unit_case unit_case;
    struct pattern_kept kept;

    fill_unit_fact_tables();
    while (read_unit_case(&unit_case)) {
        set_up_unit_case(&unit_case, &kept);
        write_i16(job_of_unit(unit_case.unit));
        put_pattern_back(&unit_case, &kept);
    }
}

/* case: a unit case
 * answer: whether the unit is a colonist (one byte) */
static void run_is_colonist_cases(void)
{
    struct unit_case unit_case;
    struct pattern_kept kept;

    fill_unit_fact_tables();
    while (read_unit_case(&unit_case)) {
        set_up_unit_case(&unit_case, &kept);
        write_truth(is_colonist(unit_case.unit));
        put_pattern_back(&unit_case, &kept);
    }
}

#define COMBAT_SIDE_COUNT 2

/* case: a unit case, the `attacking` argument, then the flag word and the base strength each
 *       side has beforehand, attacker first (16-bit each)
 * answer: the strength, then both flag words and both base strengths afterwards (16-bit each) */
static void run_get_combat_cases(void)
{
    struct unit_case unit_case;
    struct pattern_kept kept;
    i16 attacking;
    i16 flags_before[COMBAT_SIDE_COUNT];
    i16 strengths_before[COMBAT_SIDE_COUNT];
    int side;

    fill_unit_fact_tables();
    while (read_unit_case(&unit_case) && read_exactly(&attacking, sizeof attacking)
           && read_exactly(flags_before, sizeof flags_before)
           && read_exactly(strengths_before, sizeof strengths_before)) {
        set_up_unit_case(&unit_case, &kept);
        for (side = 0; side < COMBAT_SIDE_COUNT; side++) {
            g_combat_flags[side] = flags_before[side];
            g_combat_str[side] = strengths_before[side];
        }
        write_i16(get_combat(unit_case.unit, attacking));
        for (side = 0; side < COMBAT_SIDE_COUNT; side++)
            write_i16(g_combat_flags[side]);
        for (side = 0; side < COMBAT_SIDE_COUNT; side++)
            write_i16(g_combat_str[side]);
        put_pattern_back(&unit_case, &kept);
    }
}

#define CARGO_BYTE_COUNT 3
#define CARGO_AMOUNT_COUNT 6

/* case: a unit case, the goods (16-bit), the unit's three cargo bytes and six cargo amounts
 * answer: the usable slots and the room (16-bit each) */
static void run_cargo_holds_free_cases(void)
{
    struct unit_case unit_case;
    struct pattern_kept kept;
    i16 goods;
    unsigned char cargo[CARGO_BYTE_COUNT];
    unsigned char amounts[CARGO_AMOUNT_COUNT];
    int usable_slots;
    int room;

    fill_unit_fact_tables();
    while (read_unit_case(&unit_case) && read_exactly(&goods, sizeof goods)
           && read_exactly(cargo, sizeof cargo) && read_exactly(amounts, sizeof amounts)) {
        set_up_unit_case(&unit_case, &kept);
        __builtin_memcpy(g_units[unit_case.unit].cargo, cargo, sizeof cargo);
        __builtin_memcpy(g_units[unit_case.unit].hold.amount, amounts, sizeof amounts);
        room = 0;
        usable_slots = cargo_holds_free(unit_case.unit, goods, &room);
        write_i16(usable_slots);
        write_i16(room);
        put_pattern_back(&unit_case, &kept);
    }
}

/* case: a tribe (16-bit), its level byte
 * answer: the radius (16-bit) */
static void run_tribe_radius_cases(void)
{
    i16 tribe;
    unsigned char level;
    unsigned char level_in_pattern;

    fill_read_only_tables();
    while (read_exactly(&tribe, sizeof tribe) && read_exactly(&level, sizeof level)) {
        level_in_pattern = g_tribes[tribe].level;
        g_tribes[tribe].level = level;
        write_i16(tribe_radius(tribe));
        g_tribes[tribe].level = level_in_pattern;
    }
}

/* The next two take one speciality.
 * case: the speciality (16-bit)
 * answer: any_spec one byte of truth; ColonistIcon its result (16-bit) */
static void run_any_spec_cases(void)
{
    i16 speciality;

    while (read_exactly(&speciality, sizeof speciality))
        write_truth(any_spec(speciality));
}

static void run_ColonistIcon_cases(void)
{
    i16 speciality;

    while (read_exactly(&speciality, sizeof speciality))
        write_i16(ColonistIcon(speciality));
}

const struct oracle_runner unit_facts_runners[] = {
    { "move_rate", run_move_rate_cases },
    { "end_unit_turn", run_end_unit_turn_cases },
    { "orders_hold", run_orders_hold_cases },
    { "perform_orders_fortify", run_perform_orders_fortify_cases },
    { "job_of_unit", run_job_of_unit_cases },
    { "is_colonist", run_is_colonist_cases },
    { "get_combat", run_get_combat_cases },
    { "cargo_holds_free", run_cargo_holds_free_cases },
    { "tribe_radius", run_tribe_radius_cases },
    { "any_spec", run_any_spec_cases },
    { "ColonistIcon", run_ColonistIcon_cases },
};
const unsigned unit_facts_runner_count = sizeof unit_facts_runners / sizeof unit_facts_runners[0];

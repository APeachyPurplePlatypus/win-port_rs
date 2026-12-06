/* colony_people.c -- oracle runners for the routines about the current colony's buildings
 * and people, what a unit carries and where it is bound, the units on a square, and the
 * kind of unit a nation fields.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

/* The shared header does not declare this one. */
extern int get_job(int colonist);

#define PATTERNED_COLONY_COUNT 4
#define COLONY_PEOPLE_PATTERN_SALT 89
#define BUILDING_COUNT 42
#define BUILDING_JOB_COUNT 19
#define UNIT_TYPE_COUNT 24
#define UNIT_TYPE_JOB_PATTERN_SALT 211
#define CHAINED_UNIT_COUNT 8
#define UNIT_PEOPLE_PATTERN_SALT 97

static void fill_patterned_colonies(void)
{
    fill_with_pattern(g_colonies, PATTERNED_COLONY_COUNT * sizeof(Colony),
                      COLONY_PEOPLE_PATTERN_SALT);
}

/* The first PATTERNED_COLONY_COUNT colony records hold their pattern.
 * case: the colony number the game was last asked for, the building (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_has_building_cases(void)
{
    i16 arguments[2];

    fill_patterned_colonies();
    while (read_exactly(arguments, sizeof arguments)) {
        g_cur_colony_idx = arguments[0];
        write_i16(has_building(arguments[1]));
    }
}

/* case: for each building the building it is built up from (one signed byte each), then
 *       the building asked about (16-bit)
 * answer: the first building of its line (16-bit) */
static void run_base_building_cases(void)
{
    signed char lesser_buildings[BUILDING_COUNT];
    i16 building;
    int index;

    while (read_exactly(lesser_buildings, sizeof lesser_buildings)
           && read_exactly(&building, sizeof building)) {
        for (index = 0; index < BUILDING_COUNT; index++)
            g_buildings[index].prev_level = lesser_buildings[index];
        write_i16(base_building(building));
    }
}

/* case: the job, the byte its table entry holds when the job has one (16-bit each)
 * answer: the building (16-bit) */
static void run_building_of_job_cases(void)
{
    i16 arguments[2];

    while (read_exactly(arguments, sizeof arguments)) {
        if (arguments[0] >= 0 && arguments[0] < BUILDING_JOB_COUNT)
            g_building_of_job[arguments[0]] = (signed char)arguments[1];
        write_i16(building_of_job(arguments[0]));
    }
}

/* The start of every case about one of the colony's people: the first colony record is
 * current and holds its pattern apart from its population; the first CHAINED_UNIT_COUNT
 * units hold their pattern apart from the unit below each and its type; the job of each
 * unit type holds its pattern.
 *   the byte the colony's population holds, the top unit of the colony's square, then for
 *   each of the first CHAINED_UNIT_COUNT units the unit below it and its type (16-bit each) */
struct people_case {
    i16 population;
    i16 first_unit;
    i16 units[CHAINED_UNIT_COUNT][2];
};

static void set_up_people_case(const struct people_case *people_case)
{
    int unit;

    fill_patterned_colonies();
    fill_with_pattern(g_units, CHAINED_UNIT_COUNT * sizeof(Unit), UNIT_PEOPLE_PATTERN_SALT);
    fill_with_pattern(g_unit_type_class, UNIT_TYPE_COUNT, UNIT_TYPE_JOB_PATTERN_SALT);
    g_cur_colony_rec = &g_colonies[0];
    g_cur_colony_rec->pop = (signed char)people_case->population;
    g_tile_first_unit = people_case->first_unit;
    for (unit = 0; unit < CHAINED_UNIT_COUNT; unit++) {
        g_units[unit].link2 = people_case->units[unit][0];
        g_units[unit].type = (unsigned char)people_case->units[unit][1];
    }
}

/* case: a people case, then the person asked about (16-bit)
 * answer: the routine's result (16-bit) */
static void run_person_fact_cases(int (*fact_of)(int))
{
    struct people_case people_case;
    i16 person;

    while (read_exactly(&people_case, sizeof people_case) && read_exactly(&person, sizeof person)) {
        set_up_people_case(&people_case);
        write_i16(fact_of(person));
    }
}

static void run_get_job_cases(void) { run_person_fact_cases(get_job); }
static void run_get_specialty_cases(void) { run_person_fact_cases(get_specialty); }

/* case: a people case, then the person and the speciality (16-bit each)
 * answer: every byte of the first colony record, then of the first CHAINED_UNIT_COUNT units */
static void run_set_specialty_cases(void)
{
    struct people_case people_case;
    i16 arguments[2];

    while (read_exactly(&people_case, sizeof people_case)
           && read_exactly(arguments, sizeof arguments)) {
        set_up_people_case(&people_case);
        set_specialty(arguments[0], arguments[1]);
        write_exactly(g_colonies, sizeof(Colony));
        write_exactly(g_units, CHAINED_UNIT_COUNT * sizeof(Unit));
    }
}

/* The unit record a case is about holds its pattern before the case changes it. */
static Unit *patterned_unit(int unit)
{
    fill_with_pattern(&g_units[unit], sizeof(Unit), UNIT_PEOPLE_PATTERN_SALT);
    return &g_units[unit];
}

/* case: the unit, the slot, the goods (16-bit each)
 * answer: the routine's result (16-bit), then every byte of the unit's record */
static void run_set_cargo_cases(void)
{
    i16 arguments[3];
    Unit *unit;

    while (read_exactly(arguments, sizeof arguments)) {
        unit = patterned_unit(arguments[0]);
        write_i16(set_cargo(arguments[0], arguments[1], arguments[2]));
        write_exactly(unit, sizeof *unit);
    }
}

/* The next two change one unit's record.
 * case: the unit and the routine's other two arguments, the second of which is unused by a
 *       routine that takes only one (16-bit each)
 * answer: every byte of the unit's record */
static void run_set_cargo_amount_cases(void)
{
    i16 arguments[3];
    Unit *unit;

    while (read_exactly(arguments, sizeof arguments)) {
        unit = patterned_unit(arguments[0]);
        set_cargo_amount(arguments[0], arguments[1], arguments[2]);
        write_exactly(unit, sizeof *unit);
    }
}

static void run_set_unit_route_cases(void)
{
    i16 arguments[3];
    Unit *unit;

    while (read_exactly(arguments, sizeof arguments)) {
        unit = patterned_unit(arguments[0]);
        set_unit_route(arguments[0], arguments[1]);
        write_exactly(unit, sizeof *unit);
    }
}

/* The start of every case about a stack: the first CHAINED_UNIT_COUNT units hold their
 * pattern apart from what the case gives.
 *   for each of the first CHAINED_UNIT_COUNT units the unit above it, the unit below it, its
 *   type and its flags byte (16-bit each) */
struct stack_case {
    i16 units[CHAINED_UNIT_COUNT][4];
};

static void set_up_stack_case(const struct stack_case *stack_case)
{
    int unit;

    fill_with_pattern(g_units, CHAINED_UNIT_COUNT * sizeof(Unit), UNIT_PEOPLE_PATTERN_SALT);
    for (unit = 0; unit < CHAINED_UNIT_COUNT; unit++) {
        g_units[unit].link = stack_case->units[unit][0];
        g_units[unit].link2 = stack_case->units[unit][1];
        g_units[unit].type = (unsigned char)stack_case->units[unit][2];
        g_units[unit].flags = (unsigned char)stack_case->units[unit][3];
    }
}

/* case: a stack case, then the unit and the nation (16-bit each)
 * answer: every byte of the first CHAINED_UNIT_COUNT units */
static void run_spot_stack_cases(void)
{
    struct stack_case stack_case;
    i16 arguments[2];

    while (read_exactly(&stack_case, sizeof stack_case)
           && read_exactly(arguments, sizeof arguments)) {
        set_up_stack_case(&stack_case);
        spot_stack(arguments[0], arguments[1]);
        write_exactly(g_units, CHAINED_UNIT_COUNT * sizeof(Unit));
    }
}

/* case: a stack case, then the unit (16-bit)
 * answer: whether its square holds a ship (one byte) */
static void run_any_ship_in_stack_cases(void)
{
    struct stack_case stack_case;
    i16 unit;

    while (read_exactly(&stack_case, sizeof stack_case) && read_exactly(&unit, sizeof unit)) {
        set_up_stack_case(&stack_case);
        write_truth(any_ship_in_stack(unit));
    }
}

/* The original exchanges two of its own 16-bit ints; here int is wider, so the numbers are
 * widened for the call and narrowed again for the answer.
 * case: the two numbers (16-bit each)
 * answer: the two numbers afterwards (16-bit each) */
static void run_swap_cases(void)
{
    i16 numbers[2];
    int first;
    int second;

    while (read_exactly(numbers, sizeof numbers)) {
        first = numbers[0];
        second = numbers[1];
        swap(&first, &second);
        write_i16(first);
        write_i16(second);
    }
}

/* case: the game's flags, the control byte of each European power (16-bit each), then the
 *       arm and the nation (16-bit each)
 * answer: the unit type (16-bit) */
static void run_type_of_army_cases(void)
{
    i16 flags;
    i16 controls[EUROPEAN_NATION_COUNT];
    i16 arguments[2];
    int nation;

    while (read_exactly(&flags, sizeof flags) && read_exactly(controls, sizeof controls)
           && read_exactly(arguments, sizeof arguments)) {
        g_game.game_flags = flags;
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++)
            g_nation_text[nation].control = (signed char)controls[nation];
        write_i16(type_of_army(arguments[0], arguments[1]));
    }
}

const struct oracle_runner colony_people_runners[] = {
    { "has_building", run_has_building_cases },
    { "base_building", run_base_building_cases },
    { "building_of_job", run_building_of_job_cases },
    { "get_job", run_get_job_cases },
    { "get_specialty", run_get_specialty_cases },
    { "set_specialty", run_set_specialty_cases },
    { "set_cargo", run_set_cargo_cases },
    { "set_cargo_amount", run_set_cargo_amount_cases },
    { "set_unit_route", run_set_unit_route_cases },
    { "spot_stack", run_spot_stack_cases },
    { "any_ship_in_stack", run_any_ship_in_stack_cases },
    { "swap", run_swap_cases },
    { "type_of_army", run_type_of_army_cases },
};
const unsigned colony_people_runner_count =
    sizeof colony_people_runners / sizeof colony_people_runners[0];

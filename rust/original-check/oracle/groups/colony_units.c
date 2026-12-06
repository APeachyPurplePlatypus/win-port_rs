/* colony_units.c -- oracle runners for the routines that load and unload a unit's cargo,
 * count a colony's buildings and workers, say whether a unit can move, and pick the picture
 * of a unit or of one of a colony's people.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

/* The shared header does not declare these. */
extern int get_job(int colonist);
extern unsigned char move_rate(int unit);

/* The original defines this in load_map_file, which is not linked here. */
__attribute__((weak)) MapSize g_map_size;

#define PATTERNED_UNIT_COUNT 16
#define CARGO_UNIT_PATTERN_SALT 61
#define PATTERNED_COLONY_COUNT 4
#define COLONY_UNITS_COLONY_PATTERN_SALT 131
#define BUILDING_COUNT 42
#define UNIT_TYPE_COUNT 24
#define CHAINED_UNIT_COUNT 8
#define CARGO_BYTE_COUNT 3
#define CARGO_AMOUNT_COUNT 6
#define FATHER_BYTE_COUNT 4
#define AMOUNT_NOT_NOTED (-7)
#define STACK_MARK 0x5a5a5a5a
#define MARKED_STACK_WORDS 256

static void fill_patterned_units(void)
{
    fill_with_pattern(g_units, PATTERNED_UNIT_COUNT * sizeof(Unit), CARGO_UNIT_PATTERN_SALT);
}

static void write_patterned_units(void)
{
    write_exactly(g_units, PATTERNED_UNIT_COUNT * sizeof(Unit));
}

/* The first PATTERNED_UNIT_COUNT units hold their pattern apart from the unit's slot count.
 * case: the unit, the slot, the byte the unit's slot count holds (16-bit each)
 * answer: the routine's result, the amount the game noted or AMOUNT_NOT_NOTED (16-bit each),
 *         then every byte of the first PATTERNED_UNIT_COUNT units */
static void run_unload_cargo_cases(void)
{
    i16 arguments[3];

    while (read_exactly(arguments, sizeof arguments)) {
        fill_patterned_units();
        g_units[arguments[0]].cargo_count = (unsigned char)arguments[2];
        g_cargo_amount = AMOUNT_NOT_NOTED;
        write_i16(unload_cargo(arguments[0], arguments[1]));
        write_i16(g_cargo_amount);
        write_patterned_units();
    }
}

/* stow_cargo returns a value it never set when nothing is left for a new slot: whatever the
 * stack held. Filling the stack with a mark first makes that value the mark. */
static __attribute__((noinline)) void mark_stack(void)
{
    volatile unsigned marked_words[MARKED_STACK_WORDS];
    int index;

    for (index = 0; index < MARKED_STACK_WORDS; index++)
        marked_words[index] = STACK_MARK;
}

/* The first PATTERNED_UNIT_COUNT units hold their pattern apart from what the case gives.
 * case: the unit, the goods, the amount, the byte the unit's slot count holds, the unit's
 *       type, the slots a unit of that type has (16-bit each), then the unit's
 *       CARGO_BYTE_COUNT cargo bytes and its CARGO_AMOUNT_COUNT amounts (one byte each)
 * answer: the routine's result, or the low half of STACK_MARK when it set none (16-bit),
 *         then every byte of the first PATTERNED_UNIT_COUNT units */
static void run_stow_cargo_cases(void)
{
    i16 arguments[6];
    unsigned char contents[CARGO_BYTE_COUNT + CARGO_AMOUNT_COUNT];
    Unit *unit;

    while (read_exactly(arguments, sizeof arguments) && read_exactly(contents, sizeof contents)) {
        fill_patterned_units();
        unit = &g_units[arguments[0]];
        unit->cargo_count = (unsigned char)arguments[3];
        unit->type = (unsigned char)arguments[4];
        g_unit_types[unit->type].holds = (unsigned char)arguments[5];
        __builtin_memcpy(unit->cargo, contents, CARGO_BYTE_COUNT);
        __builtin_memcpy(unit->hold.amount, contents + CARGO_BYTE_COUNT, CARGO_AMOUNT_COUNT);
        mark_stack();
        write_i16(stow_cargo(arguments[0], arguments[1], arguments[2]));
        write_patterned_units();
    }
}

/* The first PATTERNED_COLONY_COUNT colony records hold their pattern.
 * case: for each building the building it is built up into (one signed byte each), then the
 *       colony number the game was last asked for and the building (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_building_level_cases(void)
{
    signed char greater_buildings[BUILDING_COUNT];
    i16 arguments[2];
    int index;

    fill_with_pattern(g_colonies, PATTERNED_COLONY_COUNT * sizeof(Colony),
                      COLONY_UNITS_COLONY_PATTERN_SALT);
    while (read_exactly(greater_buildings, sizeof greater_buildings)
           && read_exactly(arguments, sizeof arguments)) {
        for (index = 0; index < BUILDING_COUNT; index++)
            g_buildings[index].next_level = greater_buildings[index];
        g_cur_colony_idx = arguments[0];
        write_i16(building_level(arguments[1]));
    }
}

/* The first colony record is current and holds its pattern apart from its population.
 * case: the byte the colony's population holds, the job (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_job_count_cases(void)
{
    i16 arguments[2];

    fill_with_pattern(g_colonies, sizeof(Colony), COLONY_UNITS_COLONY_PATTERN_SALT);
    g_cur_colony_rec = &g_colonies[0];
    while (read_exactly(arguments, sizeof arguments)) {
        g_cur_colony_rec->pop = (signed char)arguments[0];
        write_i16(job_count(arguments[1]));
    }
}

/* Every byte of the unit's record that the case does not give is zero. Every European
 * nation has the fathers the case gives.
 * case: the unit, the count of units, the nation whose turn it is, the map's width and
 *       height, then the unit's x, y, type, flags byte, second flags byte, moves used and
 *       orders, and the movement allowance of its type (16-bit each), then the bytes of
 *       the nations' fathers
 * answer: one byte of truth */
struct activity_case {
    i16 unit;
    i16 unit_count;
    i16 turn_nation;
    i16 map_width;
    i16 map_height;
    i16 x;
    i16 y;
    i16 type;
    i16 flags;
    i16 flags2;
    i16 moves_used;
    i16 orders;
    i16 moves_of_type;
    unsigned char fathers[FATHER_BYTE_COUNT];
};

static void run_unit_is_active_cases(void)
{
    struct activity_case activity_case;
    Unit *unit;
    int nation;

    while (read_exactly(&activity_case, sizeof activity_case)) {
        g_game.unit_count = activity_case.unit_count;
        g_game.turn_nation = activity_case.turn_nation;
        g_map_size.w = activity_case.map_width;
        g_map_size.h = activity_case.map_height;
        if (activity_case.unit >= 0) {
            unit = &g_units[activity_case.unit];
            __builtin_memset(unit, 0, sizeof *unit);
            unit->x = (unsigned char)activity_case.x;
            unit->y = (unsigned char)activity_case.y;
            unit->type = (unsigned char)activity_case.type;
            unit->flags = (unsigned char)activity_case.flags;
            unit->flags2 = (unsigned char)activity_case.flags2;
            unit->moves_used = (unsigned char)activity_case.moves_used;
            unit->orders = (unsigned char)activity_case.orders;
            g_unit_types[unit->type].moves = (unsigned char)activity_case.moves_of_type;
        }
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++)
            __builtin_memcpy(g_nations[nation].father_bits, activity_case.fathers,
                             FATHER_BYTE_COUNT);
        write_truth(unit_is_active(activity_case.unit));
    }
}

/* case: the unit, its type, its speciality, its second flags byte, the picture of its type
 *       (16-bit each)
 * answer: the picture (16-bit) */
static void run_UnitIcon_cases(void)
{
    i16 arguments[5];
    Unit *unit;

    while (read_exactly(arguments, sizeof arguments)) {
        unit = &g_units[arguments[0]];
        unit->type = (unsigned char)arguments[1];
        unit->spec = (char)arguments[2];
        unit->flags2 = (unsigned char)arguments[3];
        g_unit_types[unit->type].icon = (unsigned char)arguments[4];
        write_i16(UnitIcon(arguments[0]));
    }
}

/* The first colony record is current; every byte of it that the case does not give is zero,
 * and so is every byte of the first CHAINED_UNIT_COUNT units.
 * case: the byte the colony's population holds, the top unit of the colony's square, the
 *       person asked about, the job and the speciality the colony record holds for that
 *       person when it works inside, then for each of the first CHAINED_UNIT_COUNT units the
 *       unit below it, its type and its speciality (16-bit each), then the job (one signed
 *       byte each) and the picture (one byte each) of every unit type
 * answer: the picture (16-bit) */
struct picture_case {
    i16 population;
    i16 first_unit;
    i16 person;
    i16 job_inside;
    i16 specialty_inside;
    i16 units[CHAINED_UNIT_COUNT][3];
    signed char type_jobs[UNIT_TYPE_COUNT];
    unsigned char type_icons[UNIT_TYPE_COUNT];
};

static void set_up_picture_case(const struct picture_case *picture_case)
{
    int index;

    __builtin_memset(&g_colonies[0], 0, sizeof(Colony));
    g_cur_colony_rec = &g_colonies[0];
    g_cur_colony_rec->pop = (signed char)picture_case->population;
    if (picture_case->person >= 0 && picture_case->person < picture_case->population) {
        g_cur_colony_rec->jobs[picture_case->person] = (unsigned char)picture_case->job_inside;
        g_cur_colony_rec->spec[picture_case->person] =
            (unsigned char)picture_case->specialty_inside;
    }
    g_tile_first_unit = picture_case->first_unit;
    __builtin_memset(g_units, 0, CHAINED_UNIT_COUNT * sizeof(Unit));
    for (index = 0; index < CHAINED_UNIT_COUNT; index++) {
        g_units[index].link2 = picture_case->units[index][0];
        g_units[index].type = (unsigned char)picture_case->units[index][1];
        g_units[index].spec = (char)picture_case->units[index][2];
    }
    for (index = 0; index < UNIT_TYPE_COUNT; index++) {
        g_unit_type_class[index] = picture_case->type_jobs[index];
        g_unit_types[index].icon = picture_case->type_icons[index];
    }
}

static void run_get_icon_cases(void)
{
    struct picture_case picture_case;

    while (read_exactly(&picture_case, sizeof picture_case)) {
        set_up_picture_case(&picture_case);
        write_i16(get_icon(picture_case.person));
    }
}

const struct oracle_runner colony_units_runners[] = {
    { "unload_cargo", run_unload_cargo_cases },
    { "stow_cargo", run_stow_cargo_cases },
    { "building_level", run_building_level_cases },
    { "job_count", run_job_count_cases },
    { "unit_is_active", run_unit_is_active_cases },
    { "UnitIcon", run_UnitIcon_cases },
    { "get_icon", run_get_icon_cases },
};
const unsigned colony_units_runner_count =
    sizeof colony_units_runners / sizeof colony_units_runners[0];

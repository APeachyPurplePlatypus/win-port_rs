/* colony_units.c -- oracle runners for the routines that load and unload a unit's cargo,
 * count a colony's buildings and workers and take a worker out, say whether a unit can
 * move and what kind it is, pick the picture of a unit or of one of a colony's people, and
 * answer a few questions about a colony, a settlement and the market.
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
#define BUILDING_BIT_BYTE_COUNT 6
#define COLONY_JOB_COUNT 32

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

/* The first PATTERNED_UNIT_COUNT units and the first PATTERNED_COLONY_COUNT colonies hold
 * their patterns apart from the unit's slot count.
 * case: the unit, the slot, the byte the unit's slot count holds, the current colony (16-bit
 *       each)
 * answer: the amount the game noted or AMOUNT_NOT_NOTED (16-bit), every byte of the first
 *         PATTERNED_UNIT_COUNT units, then every byte of the first PATTERNED_COLONY_COUNT
 *         colonies */
static void run_colony_unload_slot_cases(void)
{
    i16 arguments[4];

    while (read_exactly(arguments, sizeof arguments)) {
        fill_patterned_units();
        fill_with_pattern(g_colonies, PATTERNED_COLONY_COUNT * sizeof(Colony),
                          COLONY_UNITS_COLONY_PATTERN_SALT);
        g_units[arguments[0]].cargo_count = (unsigned char)arguments[2];
        g_cur_colony_rec = &g_colonies[arguments[3]];
        g_cargo_amount = AMOUNT_NOT_NOTED;
        colony_unload_slot(arguments[0], arguments[1]);
        write_i16(g_cargo_amount);
        write_patterned_units();
        write_exactly(g_colonies, PATTERNED_COLONY_COUNT * sizeof(Colony));
    }
}

/* The first PATTERNED_UNIT_COUNT units and the first PATTERNED_COLONY_COUNT colonies hold
 * their patterns apart from what the case gives.
 * case: the unit, the goods, the most wanted, the current colony, the colony's stock of the
 *       goods, the unit's orders, the byte the unit's slot count holds, the unit's type, the
 *       slots a unit of that type has (16-bit each)
 * answer: the amount the game noted (16-bit), every byte of the first PATTERNED_UNIT_COUNT
 *         units, then every byte of the first PATTERNED_COLONY_COUNT colonies */
static void run_cargo_to_ship_cases(void)
{
    i16 arguments[9];
    Unit *unit;

    while (read_exactly(arguments, sizeof arguments)) {
        fill_patterned_units();
        fill_with_pattern(g_colonies, PATTERNED_COLONY_COUNT * sizeof(Colony),
                          COLONY_UNITS_COLONY_PATTERN_SALT);
        g_cur_colony_rec = &g_colonies[arguments[3]];
        g_cur_colony_rec->stock[arguments[1]] = arguments[4];
        unit = &g_units[arguments[0]];
        unit->orders = (unsigned char)arguments[5];
        unit->cargo_count = (unsigned char)arguments[6];
        unit->type = (unsigned char)arguments[7];
        g_unit_types[unit->type].holds = (unsigned char)arguments[8];
        g_cargo_amount = AMOUNT_NOT_NOTED;
        cargo_to_ship(arguments[0], arguments[1], arguments[2]);
        write_i16(g_cargo_amount);
        write_patterned_units();
        write_exactly(g_colonies, PATTERNED_COLONY_COUNT * sizeof(Colony));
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
 * answer: one byte of truth, for each of the three routines that take such a case */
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

static void run_activity_cases(int (*is_active)(int))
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
        write_truth(is_active(activity_case.unit));
    }
}

static void run_unit_is_active_cases(void) { run_activity_cases(unit_is_active); }
static void run_unit_special_active_cases(void) { run_activity_cases(unit_special_active); }
static void run_enemy_is_active_cases(void) { run_activity_cases(enemy_is_active); }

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

/* The first colony record is the one the game was last asked for; every byte of it that the
 * case does not give is zero.
 * case: for each building the building it is built up into (one signed byte each), the
 *       colony's BUILDING_BIT_BYTE_COUNT bytes of building bits, then the building (16-bit)
 * answer: the routine's result (16-bit); only best_building takes the building */
struct standing_buildings_case {
    signed char greater_buildings[BUILDING_COUNT];
    unsigned char building_bits[BUILDING_BIT_BYTE_COUNT];
    i16 building;
};

static int read_standing_buildings_case(struct standing_buildings_case *buildings_case)
{
    int index;

    if (!read_exactly(buildings_case, sizeof *buildings_case))
        return 0;
    for (index = 0; index < BUILDING_COUNT; index++)
        g_buildings[index].next_level = buildings_case->greater_buildings[index];
    __builtin_memset(&g_colonies[0], 0, sizeof(Colony));
    __builtin_memcpy(g_colonies[0].flags, buildings_case->building_bits, BUILDING_BIT_BYTE_COUNT);
    g_cur_colony_idx = 0;
    return 1;
}

static void run_best_building_cases(void)
{
    struct standing_buildings_case buildings_case;

    while (read_standing_buildings_case(&buildings_case))
        write_i16(best_building(buildings_case.building));
}

static void run_colony_fact_cases(int (*fact_of_colony)(void))
{
    struct standing_buildings_case buildings_case;

    while (read_standing_buildings_case(&buildings_case))
        write_i16(fact_of_colony());
}

static void run_colony_map_status_cases(void) { run_colony_fact_cases(colony_map_status); }
static void run_colony_max_size_cases(void) { run_colony_fact_cases(colony_max_size); }
static void run_get_colony_defense_cases(void) { run_colony_fact_cases(get_colony_defense); }

/* The first colony record is current; every byte of it that the case does not give is zero.
 * case: the byte the colony's population holds, the top unit of the colony's square, the
 *       building, then for each of the first CHAINED_UNIT_COUNT units the unit below it and
 *       its type (16-bit each), then for each building the building it is built up from and
 *       the job worked in it, the job of every unit type (one signed byte each), and the job
 *       of each of the colony's COLONY_JOB_COUNT colonists (one byte each)
 * answer: the routine's result (16-bit) */
struct workers_case {
    i16 population;
    i16 first_unit;
    i16 building;
    i16 units[CHAINED_UNIT_COUNT][2];
    signed char lesser_buildings[BUILDING_COUNT];
    signed char jobs_of_buildings[BUILDING_COUNT];
    signed char type_jobs[UNIT_TYPE_COUNT];
    unsigned char colonist_jobs[COLONY_JOB_COUNT];
};

static int read_workers_case(struct workers_case *workers_case)
{
    int index;

    if (!read_exactly(workers_case, sizeof *workers_case))
        return 0;
    __builtin_memset(&g_colonies[0], 0, sizeof(Colony));
    g_cur_colony_rec = &g_colonies[0];
    g_cur_colony_rec->pop = (signed char)workers_case->population;
    __builtin_memcpy(g_cur_colony_rec->jobs, workers_case->colonist_jobs, COLONY_JOB_COUNT);
    g_tile_first_unit = workers_case->first_unit;
    for (index = 0; index < CHAINED_UNIT_COUNT; index++) {
        g_units[index].link2 = workers_case->units[index][0];
        g_units[index].type = (unsigned char)workers_case->units[index][1];
    }
    for (index = 0; index < BUILDING_COUNT; index++) {
        g_buildings[index].prev_level = workers_case->lesser_buildings[index];
        g_job_of_building[index] = workers_case->jobs_of_buildings[index];
    }
    for (index = 0; index < UNIT_TYPE_COUNT; index++)
        g_unit_type_class[index] = workers_case->type_jobs[index];
    return 1;
}

static void run_guys_at_building_cases(void)
{
    struct workers_case workers_case;

    while (read_workers_case(&workers_case))
        write_i16(guys_at_building(workers_case.building));
}

#define TALLIED_GOODS_COUNT 20
#define LEAST_AMOUNT_MADE 40
#define AMOUNT_MADE_STEP 7
#define NOTE_BEFORE 0x5a5a

/* Before each case the colony makes LEAST_AMOUNT_MADE of the first kind of goods and
 * AMOUNT_MADE_STEP more of each kind after it, the amount of every second kind negative.
 * case: a case about workers, then the bells the press and the newspaper add (16-bit)
 * answer: the routine's result, then the goods, the picture and the extra number it notes,
 *         NOTE_BEFORE beforehand (16-bit each) */
static void run_output_of_building_cases(void)
{
    struct workers_case workers_case;
    i16 bells_extra;
    int goods;
    int amount;
    int notes[3];

    while (read_workers_case(&workers_case) && read_exactly(&bells_extra, sizeof bells_extra)) {
        for (goods = 0; goods < TALLIED_GOODS_COUNT; goods++) {
            amount = LEAST_AMOUNT_MADE + AMOUNT_MADE_STEP * goods;
            g_prod[goods] = goods % 2 ? -amount : amount;
        }
        g_bells_extra = (unsigned char)bells_extra;
        notes[0] = notes[1] = notes[2] = NOTE_BEFORE;
        write_i16(output_of_building(workers_case.building, &notes[0], &notes[1], &notes[2]));
        write_i16(notes[0]);
        write_i16(notes[1]);
        write_i16(notes[2]);
    }
}

/* case: the byte the current colony's population holds, the person, the job (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_job_transfer_type_cases(void)
{
    i16 arguments[3];

    g_cur_colony_rec = &g_colonies[0];
    while (read_exactly(arguments, sizeof arguments)) {
        g_cur_colony_rec->pop = (signed char)arguments[0];
        write_i16(job_transfer_type(arguments[1], arguments[2]));
    }
}

/* The first colony record is current and holds its pattern apart from its population.
 * case: the colonist, the byte the colony's population holds, what the game holds for
 *       "the job menu is at work" (16-bit each)
 * answer: every byte of the colony's record */
static void run_delete_colonist_cases(void)
{
    i16 arguments[3];

    g_cur_colony_rec = &g_colonies[0];
    while (read_exactly(arguments, sizeof arguments)) {
        fill_with_pattern(g_colonies, sizeof(Colony), COLONY_UNITS_COLONY_PATTERN_SALT);
        g_cur_colony_rec->pop = (signed char)arguments[1];
        g_job_popup_active = arguments[2];
        delete_colonist(arguments[0]);
        write_exactly(g_colonies, sizeof(Colony));
    }
}

/* case: the speciality (16-bit)
 * answer: the routine's result (16-bit) */
static void run_job_index_cases(void)
{
    i16 specialty;

    while (read_exactly(&specialty, sizeof specialty))
        write_i16(job_index(specialty));
}

/* The next two take one unit.
 * case: the unit, its type (16-bit each)
 * answer: one byte of truth */
static void run_unit_kind_question_cases(int (*is_of_kinds)(int))
{
    i16 arguments[2];

    while (read_exactly(arguments, sizeof arguments)) {
        g_units[arguments[0]].type = (unsigned char)arguments[1];
        write_truth(is_of_kinds(arguments[0]));
    }
}

static void run_is_armed_cases(void) { run_unit_kind_question_cases(is_armed); }
static void run_is_horse_cases(void) { run_unit_kind_question_cases(is_horse); }

/* Every European nation has Magellan or none of the fathers.
 * case: the unit, its type, the byte its slot count holds, the movement allowance of its
 *       type, its flags byte, whether the nations have Magellan (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_blockade_speed_cases(void)
{
    static const unsigned char only_magellan[FATHER_BYTE_COUNT] = { 0x20, 0, 0, 0 };
    i16 arguments[6];
    Unit *unit;
    int nation;

    while (read_exactly(arguments, sizeof arguments)) {
        unit = &g_units[arguments[0]];
        unit->type = (unsigned char)arguments[1];
        unit->cargo_count = (unsigned char)arguments[2];
        g_unit_types[unit->type].moves = (unsigned char)arguments[3];
        unit->flags = (unsigned char)arguments[4];
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++) {
            __builtin_memset(g_nations[nation].father_bits, 0, FATHER_BYTE_COUNT);
            if (arguments[5])
                __builtin_memcpy(g_nations[nation].father_bits, only_magellan, FATHER_BYTE_COUNT);
        }
        write_i16(blockade_speed(arguments[0]));
    }
}

/* case: the colony, the nation, the byte the colony's owner holds, what the game holds for
 *       "the whole map is shown", then the colony's byte for each European nation
 *       (16-bit each)
 * answer: one byte of truth */
static void run_can_see_cases(void)
{
    i16 arguments[4 + EUROPEAN_NATION_COUNT];
    Colony *colony;
    int nation;

    while (read_exactly(arguments, sizeof arguments)) {
        colony = &g_colonies[arguments[0]];
        colony->nation = (unsigned char)arguments[2];
        g_game.reveal_all = arguments[3];
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++)
            colony->hist_pop[nation] = (unsigned char)arguments[4 + nation];
        write_truth(can_see(arguments[0], arguments[1]));
    }
}

/* case: the amount, the current nation, the level of difficulty, then who controls each
 *       European nation (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_cargo_diff_adjust_cases(void)
{
    i16 arguments[3 + EUROPEAN_NATION_COUNT];
    int nation;

    while (read_exactly(arguments, sizeof arguments)) {
        g_cur_nation = arguments[1];
        g_game.difficulty = (unsigned char)arguments[2];
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++)
            g_nation_text[nation].control = (signed char)arguments[3 + nation];
        write_i16(cargo_diff_adjust(arguments[0]));
    }
}

/* case: the settlement, the byte its owner holds, its flags byte, the level of the owner's
 *       tribe (16-bit each)
 * answer: the routine's result (16-bit) */
static void run_base_defenders_cases(void)
{
    i16 arguments[4];
    Settlement *settlement;

    while (read_exactly(arguments, sizeof arguments)) {
        settlement = &g_settlements[arguments[0]];
        settlement->owner = (unsigned char)arguments[1];
        settlement->flags = (unsigned char)arguments[2];
        g_tribes[settlement->owner - 4].level = (unsigned char)arguments[3];
        write_i16(base_defenders(arguments[0]));
    }
}

const struct oracle_runner colony_units_runners[] = {
    { "unload_cargo", run_unload_cargo_cases },
    { "colony_unload_slot", run_colony_unload_slot_cases },
    { "cargo_to_ship", run_cargo_to_ship_cases },
    { "stow_cargo", run_stow_cargo_cases },
    { "building_level", run_building_level_cases },
    { "job_count", run_job_count_cases },
    { "unit_is_active", run_unit_is_active_cases },
    { "unit_special_active", run_unit_special_active_cases },
    { "enemy_is_active", run_enemy_is_active_cases },
    { "best_building", run_best_building_cases },
    { "colony_map_status", run_colony_map_status_cases },
    { "colony_max_size", run_colony_max_size_cases },
    { "get_colony_defense", run_get_colony_defense_cases },
    { "guys_at_building", run_guys_at_building_cases },
    { "output_of_building", run_output_of_building_cases },
    { "job_transfer_type", run_job_transfer_type_cases },
    { "delete_colonist", run_delete_colonist_cases },
    { "job_index", run_job_index_cases },
    { "is_armed", run_is_armed_cases },
    { "is_horse", run_is_horse_cases },
    { "blockade_speed", run_blockade_speed_cases },
    { "can_see", run_can_see_cases },
    { "cargo_diff_adjust", run_cargo_diff_adjust_cases },
    { "base_defenders", run_base_defenders_cases },
    { "UnitIcon", run_UnitIcon_cases },
    { "get_icon", run_get_icon_cases },
};
const unsigned colony_units_runner_count =
    sizeof colony_units_runners / sizeof colony_units_runners[0];

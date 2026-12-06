/* oracle.c -- runs one original routine over a stream of cases.
 *
 *     oracle < routine-name-and-cases > results
 *
 * Built as a 32-bit program together with the original routines' own source files, because
 * the game's records only have their real sizes there. Standard input starts with the
 * routine's name in a field of ROUTINE_NAME_BYTES padded with zeros (colonization.h declares
 * main(void), so it cannot come as an argument). Then come the cases, each a fixed number of
 * bytes, and each is answered with a fixed number of bytes on standard output. The layouts are
 * written above each runner below; the Rust tests in this crate write the cases and compare
 * the answers with the port's.
 *
 * `int` is 32 bits here and was 16 in the 1995 program. Cases must keep every intermediate
 * value inside 16 bits, where the two agree.
 *
 * colonization.h declares the C runtime its own way, so this file uses the compiler's
 * built-ins and the raw descriptors 0 and 1 instead of <stdio.h>.
 */
#include "port/types.h"
#include "colonization.h"
#include "records.h"

extern long read(int descriptor, void *buffer, unsigned long count);
extern long write(int descriptor, const void *buffer, unsigned long count);

#define ROUTINE_NAME_BYTES 32
#define UNIT_UNDER_TEST 0
#define EUROPEAN_NATION_COUNT 4
#define CHAINED_UNIT_COUNT 8
#define LISTED_RECORD_COUNT 4

/* ---- the game's globals that the routines under test use ------------------------------ */

#define UNIT_TABLE_CAPACITY 301
#define COLONY_TABLE_CAPACITY 48
#define TRIBE_COUNT 8
#define SETTLEMENT_TABLE_CAPACITY 84

Unit g_units[UNIT_TABLE_CAPACITY];
Colony g_colonies[COLONY_TABLE_CAPACITY];
Nation g_nations[EUROPEAN_NATION_COUNT];
NationText g_nation_text[EUROPEAN_NATION_COUNT];
Tribe g_tribes[TRIBE_COUNT];
Settlement g_settlements[SETTLEMENT_TABLE_CAPACITY];
GameState g_game;
MapSize g_map_size;
int g_stub_a;

int g_cur_colony_idx;
Colony *g_cur_colony_rec;
char g_cur_colony_is_players;
char g_grid_marks_done;
int g_cur_tribe;
int g_cur_tribe_nation;
Tribe *g_cur_tribe_rec;
int g_cur_settlement;
Settlement *g_cur_settlement_rec;
int g_cur_nation;
Nation *g_cur_nation_rec;

/* ---- what the routines under test call outside themselves ----------------------------- */

static unsigned char messages_shown;
static i16 last_message_argument;
static long ticks_to_report;

/* The runtime library's generator, as src/host/borland_rtl.c has it. */
static unsigned long generator_state;

int popm(char *text_key, int argument)
{
    (void)text_key;
    messages_shown++;
    last_message_argument = (i16)argument;
    return 0;
}

int rand_rtl(void)
{
    generator_state = (generator_state * 0x015A4E35UL + 1) & 0xffffffffUL;
    return (int)((generator_state >> 16) & 0x7FFF);
}

void srand_rtl(unsigned seed)
{
    generator_state = (unsigned short)seed;
}

long MSGetTicks_1040_aaa0(void)
{
    return ticks_to_report;
}

/* ---- reading cases and writing answers ------------------------------------------------ */

static int read_exactly(void *buffer, unsigned long count)
{
    unsigned long done = 0;
    while (done < count) {
        long got = read(0, (char *)buffer + done, count - done);
        if (got <= 0)
            return 0;
        done += (unsigned long)got;
    }
    return 1;
}

static void write_exactly(const void *buffer, unsigned long count)
{
    unsigned long done = 0;
    while (done < count) {
        long put = write(1, (const char *)buffer + done, count - done);
        if (put <= 0)
            __builtin_abort();
        done += (unsigned long)put;
    }
}

static void write_generator_state(void)
{
    u32 state = (u32)generator_state;
    write_exactly(&state, sizeof state);
}

static void write_i16(int value)
{
    i16 narrowed = (i16)value;
    write_exactly(&narrowed, sizeof narrowed);
}

static void write_truth(int value)
{
    unsigned char is_true = (unsigned char)(value != 0);
    write_exactly(&is_true, sizeof is_true);
}

/* ---- tables filled with a known pattern ----------------------------------------------- */

/* Routines that only read a table are run over one filled so that every byte depends on its
 * position; the Rust tests fill theirs the same way (original-check's `pattern_byte`). */
#define PATTERN_STEP 31
#define PATTERN_MODULUS 251
#define UNIT_PATTERN_SALT 7
#define NATION_PATTERN_SALT 101
#define TRIBE_PATTERN_SALT 53

static void fill_with_pattern(void *table, unsigned long byte_count, unsigned salt)
{
    unsigned char *bytes = (unsigned char *)table;
    unsigned long position;
    for (position = 0; position < byte_count; position++)
        bytes[position] = (unsigned char)((position * PATTERN_STEP + salt) % PATTERN_MODULUS);
}

static void fill_read_only_tables(void)
{
    fill_with_pattern(g_units, sizeof g_units, UNIT_PATTERN_SALT);
    fill_with_pattern(g_nations, sizeof g_nations, NATION_PATTERN_SALT);
    fill_with_pattern(g_tribes, sizeof g_tribes, TRIBE_PATTERN_SALT);
}

/* ---- one runner per routine ----------------------------------------------------------- */

/* case: unit record, control byte of each European nation
 * answer: unit record, messages shown, last message argument */
static void run_use_tools_cases(void)
{
    signed char controls[EUROPEAN_NATION_COUNT];
    int nation;

    while (read_exactly(&g_units[UNIT_UNDER_TEST], sizeof(Unit)) && read_exactly(controls, sizeof controls)) {
        for (nation = 0; nation < EUROPEAN_NATION_COUNT; nation++)
            g_nation_text[nation].control = controls[nation];
        messages_shown = 0;
        last_message_argument = 0;
        use_tools(UNIT_UNDER_TEST);
        write_exactly(&g_units[UNIT_UNDER_TEST], sizeof(Unit));
        write_exactly(&messages_shown, sizeof messages_shown);
        write_exactly(&last_message_argument, sizeof last_message_argument);
    }
}

/* case: unit record, new owner (16-bit)
 * answer: unit record */
static void run_set_owner_cases(void)
{
    i16 owner;

    while (read_exactly(&g_units[UNIT_UNDER_TEST], sizeof(Unit)) && read_exactly(&owner, sizeof owner)) {
        set_owner(UNIT_UNDER_TEST, owner);
        write_exactly(&g_units[UNIT_UNDER_TEST], sizeof(Unit));
    }
}

/* case: for each of the first CHAINED_UNIT_COUNT units its two links (16-bit each), then the
 *       unit to start from (16-bit)
 * answer: the routine's result (16-bit) */
static void run_unit_chain_cases(int (*walk_chain)(int))
{
    i16 links[CHAINED_UNIT_COUNT][2];
    i16 start;
    i16 found;
    int unit;

    while (read_exactly(links, sizeof links) && read_exactly(&start, sizeof start)) {
        for (unit = 0; unit < CHAINED_UNIT_COUNT; unit++) {
            g_units[unit].link = links[unit][0];
            g_units[unit].link2 = links[unit][1];
        }
        found = (i16)walk_chain(start);
        write_exactly(&found, sizeof found);
    }
}

static void run_next_unit_cases(void) { run_unit_chain_cases(next_unit); }
static void run_top_unit_cases(void) { run_unit_chain_cases(top_unit); }
static void run_bottom_unit_cases(void) { run_unit_chain_cases(bottom_unit); }

/* case: map width, map height, x, y (16-bit each)
 * answer: 1 when the square is on the map, else 0 (one byte) */
static void run_on_map_cases(void)
{
    i16 square[2];
    unsigned char is_on_map;

    while (read_exactly(&g_map_size, sizeof g_map_size) && read_exactly(square, sizeof square)) {
        is_on_map = (unsigned char)(on_map(square[0], square[1]) != 0);
        write_exactly(&is_on_map, sizeof is_on_map);
    }
}

/* case: generator state (32-bit), lowest, highest (16-bit each)
 * answer: the number drawn (16-bit), generator state afterwards (32-bit) */
static void run_rand_range_cases(void)
{
    u32 state;
    i16 bounds[2];
    i16 drawn;

    while (read_exactly(&state, sizeof state) && read_exactly(bounds, sizeof bounds)) {
        generator_state = state;
        drawn = (i16)rand_range(bounds[0], bounds[1]);
        write_exactly(&drawn, sizeof drawn);
        write_generator_state();
    }
}

/* case: the seed (32-bit)
 * answer: generator state afterwards (32-bit) */
static void run_random_reseed_cases(void)
{
    i32 seed;

    while (read_exactly(&seed, sizeof seed)) {
        random_reseed(seed);
        write_generator_state();
    }
}

/* case: the tick count the clock reports (32-bit)
 * answer: generator state afterwards (32-bit) */
static void run_clock_reseed_cases(void (*reseed_from_clock)(void))
{
    i32 ticks;

    while (read_exactly(&ticks, sizeof ticks)) {
        ticks_to_report = ticks;
        reseed_from_clock();
        write_generator_state();
    }
}

static void activate_ignoring_its_argument(void) { random_activate(0); }

static void run_randmize_cases(void) { run_clock_reseed_cases(randmize); }
static void run_random_activate_cases(void) { run_clock_reseed_cases(activate_ignoring_its_argument); }

/* case: map width, map height, x, y (16-bit each)
 * answer: 1 when the square is anywhere on the map, else 0 (one byte) */
static void run_map_index_in_range_cases(void)
{
    i16 square[2];

    while (read_exactly(&g_map_size, sizeof g_map_size) && read_exactly(square, sizeof square))
        write_truth(map_index_in_range(square[0], square[1]));
}

/* case: colony count, viewing nation (16-bit each), control byte of each European nation, the
 *       owner of each of the first LISTED_RECORD_COUNT colonies, the colony asked for (16-bit)
 * answer: the number remembered, the record chosen (16-bit each), whether it is the viewing
 *         player's, whether the grid marks are still flagged done (one byte each) */
static void run_set_colony_cases(void)
{
    i16 counts[2];
    signed char controls[EUROPEAN_NATION_COUNT];
    unsigned char owners[LISTED_RECORD_COUNT];
    i16 asked_for;
    int index;

    while (read_exactly(counts, sizeof counts) && read_exactly(controls, sizeof controls)
           && read_exactly(owners, sizeof owners) && read_exactly(&asked_for, sizeof asked_for)) {
        g_game.colony_count = counts[0];
        g_game.view_nation = counts[1];
        for (index = 0; index < EUROPEAN_NATION_COUNT; index++)
            g_nation_text[index].control = controls[index];
        for (index = 0; index < LISTED_RECORD_COUNT; index++)
            g_colonies[index].nation = owners[index];
        g_grid_marks_done = 1;
        set_colony(asked_for);
        write_i16(g_cur_colony_idx);
        write_i16((int)(g_cur_colony_rec - g_colonies));
        write_truth(g_cur_colony_is_players);
        write_truth(g_grid_marks_done);
    }
}

static void write_current_tribe(void)
{
    write_i16(g_cur_tribe);
    write_i16(g_cur_tribe_nation);
    write_i16((int)(g_cur_tribe_rec - g_tribes));
}

/* case: the tribe asked for (16-bit)
 * answer: the number remembered, the tribe's nation, the record chosen (16-bit each) */
static void run_set_tribe_cases(void)
{
    i16 asked_for;

    while (read_exactly(&asked_for, sizeof asked_for)) {
        set_tribe(asked_for);
        write_current_tribe();
    }
}

#define SETTLEMENT_CURRENT_BEFORE 3
#define TRIBE_CURRENT_BEFORE 5

/* Before each case settlement SETTLEMENT_CURRENT_BEFORE and tribe TRIBE_CURRENT_BEFORE are
 * current, so a call that changes nothing shows.
 * case: settlement count (16-bit), the owner of each of the first LISTED_RECORD_COUNT
 *       settlements, the settlement asked for (16-bit)
 * answer: the number remembered, the settlement record chosen (16-bit each), then the current
 *         tribe as run_set_tribe_cases writes it */
static void run_set_village_cases(void)
{
    i16 settlement_count;
    unsigned char owners[LISTED_RECORD_COUNT];
    i16 asked_for;
    int index;

    while (read_exactly(&settlement_count, sizeof settlement_count) && read_exactly(owners, sizeof owners)
           && read_exactly(&asked_for, sizeof asked_for)) {
        g_game.settlement_count = settlement_count;
        for (index = 0; index < LISTED_RECORD_COUNT; index++)
            g_settlements[index].owner = owners[index];
        g_cur_settlement_rec = &g_settlements[SETTLEMENT_CURRENT_BEFORE];
        set_tribe(TRIBE_CURRENT_BEFORE);
        set_village(asked_for);
        write_i16(g_cur_settlement);
        write_i16((int)(g_cur_settlement_rec - g_settlements));
        write_current_tribe();
    }
}

/* case: the European nation to make current, its boycotted-goods word, the goods (16-bit each)
 * answer: the nation remembered (16-bit), whether the goods is boycotted (one byte) */
static void run_boycott_cases(void)
{
    i16 arguments[3];

    while (read_exactly(arguments, sizeof arguments)) {
        g_nations[arguments[0]].boycott = arguments[1];
        set_europe(arguments[0]);
        write_i16(g_cur_nation);
        write_truth(boycott(arguments[2]));
    }
}

/* The next five read the pattern-filled tables.
 * case: the routine's two arguments (16-bit each)
 * answer: has_father one byte of truth; the others their result (16-bit) */
static void run_has_father_cases(void)
{
    i16 arguments[2];

    fill_read_only_tables();
    while (read_exactly(arguments, sizeof arguments))
        write_truth(has_father(arguments[0], arguments[1]));
}

static void run_two_argument_reader_cases(int (*read_table)(int, int))
{
    i16 arguments[2];

    fill_read_only_tables();
    while (read_exactly(arguments, sizeof arguments))
        write_i16(read_table(arguments[0], arguments[1]));
}

static void run_get_treaty_cases(void) { run_two_argument_reader_cases(get_treaty); }
static void run_pissed_cases(void) { run_two_argument_reader_cases(pissed); }
static void run_get_cargo_cases(void) { run_two_argument_reader_cases(get_cargo); }
static void run_get_cargo_amount_cases(void) { run_two_argument_reader_cases(get_cargo_amount); }

/* case: an anger figure (16-bit)
 * answer: its level (16-bit) */
static void run_piss_factor_cases(void)
{
    i16 anger;

    while (read_exactly(&anger, sizeof anger))
        write_i16(piss_factor(anger));
}

/* ---- choosing the runner -------------------------------------------------------------- */

static const struct {
    const char *routine;
    void (*run_cases)(void);
} RUNNERS[] = {
    { "use_tools", run_use_tools_cases },
    { "set_owner", run_set_owner_cases },
    { "next_unit", run_next_unit_cases },
    { "top_unit", run_top_unit_cases },
    { "bottom_unit", run_bottom_unit_cases },
    { "on_map", run_on_map_cases },
    { "rand_range", run_rand_range_cases },
    { "random_reseed", run_random_reseed_cases },
    { "randmize", run_randmize_cases },
    { "random_activate", run_random_activate_cases },
    { "map_index_in_range", run_map_index_in_range_cases },
    { "set_colony", run_set_colony_cases },
    { "set_tribe", run_set_tribe_cases },
    { "set_village", run_set_village_cases },
    { "boycott", run_boycott_cases },
    { "has_father", run_has_father_cases },
    { "get_treaty", run_get_treaty_cases },
    { "pissed", run_pissed_cases },
    { "get_cargo", run_get_cargo_cases },
    { "get_cargo_amount", run_get_cargo_amount_cases },
    { "piss_factor", run_piss_factor_cases },
};

#define UNKNOWN_ROUTINE_EXIT_CODE 2

int main(void)
{
    char routine[ROUTINE_NAME_BYTES + 1];
    unsigned runner;

    if (!read_exactly(routine, ROUTINE_NAME_BYTES))
        return UNKNOWN_ROUTINE_EXIT_CODE;
    routine[ROUTINE_NAME_BYTES] = 0;
    for (runner = 0; runner < sizeof RUNNERS / sizeof RUNNERS[0]; runner++) {
        if (__builtin_strcmp(routine, RUNNERS[runner].routine) == 0) {
            RUNNERS[runner].run_cases();
            return 0;
        }
    }
    return UNKNOWN_ROUTINE_EXIT_CODE;
}

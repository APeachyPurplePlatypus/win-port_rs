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

/* ---- the game's globals that the routines under test use ------------------------------ */

Unit g_units[301];
NationText g_nation_text[12];
MapSize g_map_size;
int g_stub_a;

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

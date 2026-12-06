/* random.c -- oracle runners for the random-number routines.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 */
#include "oracle_support.h"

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

const struct oracle_runner random_runners[] = {
    { "rand_range", run_rand_range_cases },
    { "random_reseed", run_random_reseed_cases },
    { "randmize", run_randmize_cases },
    { "random_activate", run_random_activate_cases },
};
const unsigned random_runner_count = sizeof random_runners / sizeof random_runners[0];

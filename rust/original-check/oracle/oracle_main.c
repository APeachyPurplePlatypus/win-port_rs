/* oracle_main.c -- reads which routine to run, then hands the cases to its runner.
 *
 *     oracle < routine-name-and-cases > results
 *
 * Standard input starts with the routine's name in a field of ROUTINE_NAME_BYTES padded with
 * zeros (colonization.h declares main(void), so it cannot come as an argument).
 */
#include "oracle_support.h"

extern long read(int descriptor, void *buffer, unsigned long count);
extern long write(int descriptor, const void *buffer, unsigned long count);

#define ROUTINE_NAME_BYTES 32
#define UNKNOWN_ROUTINE_EXIT_CODE 2
#define STANDARD_INPUT 0
#define STANDARD_OUTPUT 1

/* One entry per group; the build script writes this table from the files in groups/. */
extern const struct oracle_group oracle_groups[];
extern const unsigned oracle_group_count;

int read_exactly(void *buffer, unsigned long count)
{
    unsigned long done = 0;
    while (done < count) {
        long got = read(STANDARD_INPUT, (char *)buffer + done, count - done);
        if (got <= 0)
            return 0;
        done += (unsigned long)got;
    }
    return 1;
}

void write_exactly(const void *buffer, unsigned long count)
{
    unsigned long done = 0;
    while (done < count) {
        long put = write(STANDARD_OUTPUT, (const char *)buffer + done, count - done);
        if (put <= 0)
            __builtin_abort();
        done += (unsigned long)put;
    }
}

void write_i16(int value)
{
    i16 narrowed = (i16)value;
    write_exactly(&narrowed, sizeof narrowed);
}

void write_truth(int value)
{
    unsigned char is_true = (unsigned char)(value != 0);
    write_exactly(&is_true, sizeof is_true);
}

#define PATTERN_STEP 31
#define PATTERN_MODULUS 251

void fill_with_pattern(void *table, unsigned long byte_count, unsigned salt)
{
    unsigned char *bytes = (unsigned char *)table;
    unsigned long position;
    for (position = 0; position < byte_count; position++)
        bytes[position] = (unsigned char)((position * PATTERN_STEP + salt) % PATTERN_MODULUS);
}

void fill_read_only_tables(void)
{
    fill_with_pattern(g_units, 301 * sizeof(Unit), UNIT_PATTERN_SALT);
    fill_with_pattern(g_nations, EUROPEAN_NATION_COUNT * sizeof(Nation), NATION_PATTERN_SALT);
    fill_with_pattern(g_tribes, 8 * sizeof(Tribe), TRIBE_PATTERN_SALT);
}

static const struct oracle_runner *find_runner(const char *routine)
{
    unsigned group;
    unsigned runner;

    for (group = 0; group < oracle_group_count; group++)
        for (runner = 0; runner < *oracle_groups[group].runner_count; runner++)
            if (__builtin_strcmp(routine, oracle_groups[group].runners[runner].routine) == 0)
                return &oracle_groups[group].runners[runner];
    return 0;
}

int main(void)
{
    char routine[ROUTINE_NAME_BYTES + 1];
    const struct oracle_runner *runner;

    if (!read_exactly(routine, ROUTINE_NAME_BYTES))
        return UNKNOWN_ROUTINE_EXIT_CODE;
    routine[ROUTINE_NAME_BYTES] = 0;
    runner = find_runner(routine);
    if (runner == 0)
        return UNKNOWN_ROUTINE_EXIT_CODE;
    runner->run_cases();
    return 0;
}

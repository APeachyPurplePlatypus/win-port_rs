/* oracle.c -- runs one original routine over a stream of cases.
 *
 *     oracle < routine-name-and-cases > results
 *
 * Built as a 32-bit program together with the original routines' own source files, because
 * the game's records only have their real sizes there. Each case is a fixed number of bytes
 * on standard input and each result a fixed number on standard output; the Rust tests in
 * this crate write the cases and compare the results with the port's.
 *
 * colonization.h declares the C runtime its own way, so this file uses the compiler's
 * built-ins and the raw descriptors 0 and 1 instead of <stdio.h>.
 */
#include "port/types.h"
#include "colonization.h"
#include "records.h"

extern long read(int descriptor, void *buffer, unsigned long count);
extern long write(int descriptor, const void *buffer, unsigned long count);

#define UNIT_UNDER_TEST 0
#define EUROPEAN_NATION_COUNT 4
#define ROUTINE_NAME_BYTES 32

Unit g_units[301];
NationText g_nation_text[12];

static unsigned char messages_shown;
static i16 last_message_argument;

int popm(char *text_key, int argument)
{
    (void)text_key;
    messages_shown++;
    last_message_argument = (i16)argument;
    return 0;
}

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

/* case: unit record, control byte of each European nation
 * result: unit record, messages shown, last message argument */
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
 * result: unit record */
static void run_set_owner_cases(void)
{
    i16 owner;

    while (read_exactly(&g_units[UNIT_UNDER_TEST], sizeof(Unit)) && read_exactly(&owner, sizeof owner)) {
        set_owner(UNIT_UNDER_TEST, owner);
        write_exactly(&g_units[UNIT_UNDER_TEST], sizeof(Unit));
    }
}

/* colonization.h declares main(void), so the routine's name arrives on standard input, in
 * a field of ROUTINE_NAME_BYTES padded with zeros, ahead of the cases. */
int main(void)
{
    char routine[ROUTINE_NAME_BYTES + 1];

    if (!read_exactly(routine, ROUTINE_NAME_BYTES))
        return 2;
    routine[ROUTINE_NAME_BYTES] = 0;
    if (__builtin_strcmp(routine, "use_tools") == 0)
        run_use_tools_cases();
    else if (__builtin_strcmp(routine, "set_owner") == 0)
        run_set_owner_cases();
    else
        return 2;
    return 0;
}

/* system_resources.c -- oracle runners for the game's own ways to the system's resources.
 *
 * Each runner reads fixed-size cases from standard input and writes a fixed-size answer for
 * each; the layouts are written above the runners. See oracle_support.h.
 *
 * The system's resource calls are stood in for: each notes what it was given and answers
 * what the case says. The stand-in for the call that finds a resource by name writes a
 * low line over each space of the name, as the system's own call does, which shows that
 * the routine hands over the caller's own bytes.
 */
#include "oracle_support.h"

#define NAME_BYTES 12
#define KIND_BYTES 4

enum resource_call { NO_CALL, GET, FIND, LOCK, UNLOCK, RELEASE };

/* One call on the system: which, the kind and the number or name it was given, and the
 * resource it was given; what a call is not given is nought. */
static struct {
    unsigned char call;
    char kind[KIND_BYTES];
    i16 number;
    unsigned int resource;
    char name[NAME_BYTES];
    unsigned char calls_made;
} __attribute__((packed)) noted;

static unsigned int system_answer;

__attribute__((weak)) void *MSGetResource(char *kind, int number)
{
    noted.call = GET;
    __builtin_memcpy(noted.kind, kind, KIND_BYTES);
    noted.number = number;
    noted.calls_made++;
    return (void *)system_answer;
}

__attribute__((weak)) void *MSGetNamedResource(unsigned char *kind, unsigned char *name)
{
    int position;

    noted.call = FIND;
    __builtin_memcpy(noted.kind, kind, KIND_BYTES);
    __builtin_memcpy(noted.name, name, NAME_BYTES);
    for (position = 0; position < NAME_BYTES; position++)
        if (name[position] == ' ')
            name[position] = '_';
    noted.calls_made++;
    return (void *)system_answer;
}

static void note_resource(int call, void *resource)
{
    noted.call = call;
    noted.resource = (unsigned int)resource;
    noted.calls_made++;
}

__attribute__((weak)) void *MSLockResource(void *resource)
{
    note_resource(LOCK, resource);
    return (void *)system_answer;
}

__attribute__((weak)) void MSUnlockResource(void *resource) { note_resource(UNLOCK, resource); }
__attribute__((weak)) void MSReleaseResource(void *resource) { note_resource(RELEASE, resource); }

/* case:   the kind's four letters, a number (16-bit), a name of NAME_BYTES bytes, a
 *         resource and what the system answers (32-bit each)
 * answer: what the routine gives (32-bit, nought where it gives nothing), the name
 *         afterwards, and the call noted */
static struct {
    char kind[KIND_BYTES];
    i16 number;
    char name[NAME_BYTES];
    unsigned int resource;
    unsigned int system_answer;
} __attribute__((packed)) given;

static int read_resource_case(void)
{
    if (!read_exactly(&given, sizeof given))
        return 0;
    __builtin_memset(&noted, 0, sizeof noted);
    system_answer = given.system_answer;
    return 1;
}

static void write_resource_answer(void *result)
{
    unsigned int answer = (unsigned int)result;

    write_exactly(&answer, sizeof answer);
    write_exactly(given.name, sizeof given.name);
    write_exactly(&noted, sizeof noted);
}

#define GET_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_resource_case()) \
            write_resource_answer(routine(given.kind, given.number)); \
    }
#define FIND_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_resource_case()) \
            write_resource_answer(routine((long *)given.kind, given.name)); \
    }
#define LOCK_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_resource_case()) \
            write_resource_answer(routine((void *)given.resource)); \
    }
#define SILENT_RUNNER(routine) \
    static void run_##routine##_cases(void) \
    { \
        while (read_resource_case()) { \
            routine((void *)given.resource); \
            write_resource_answer(0); \
        } \
    }

GET_RUNNER(MSGetResource_1010_2d16)
GET_RUNNER(MSGetResource_1060_8884)
FIND_RUNNER(resource_find_1040_a976)
FIND_RUNNER(resource_find_1050_8d9c)
LOCK_RUNNER(MSLockResource_1010_2d39)
LOCK_RUNNER(MSLockResource_1040_a99c)
LOCK_RUNNER(MSLockResource_1050_8dc2)
LOCK_RUNNER(MSLockResource_1060_88a7)
SILENT_RUNNER(MSUnlockResource_1010_2d72)
SILENT_RUNNER(MSUnlockResource_1040_a9bc)
SILENT_RUNNER(MSUnlockResource_1050_8e02)
SILENT_RUNNER(MSReleaseResource_1010_2d8e)
SILENT_RUNNER(MSReleaseResource_1040_a9d8)
SILENT_RUNNER(MSReleaseResource_1050_8e1e)

const struct oracle_runner system_resources_runners[] = {
    { "MSGetResource_1010_2d16", run_MSGetResource_1010_2d16_cases },
    { "MSGetResource_1060_8884", run_MSGetResource_1060_8884_cases },
    { "resource_find_1040_a976", run_resource_find_1040_a976_cases },
    { "resource_find_1050_8d9c", run_resource_find_1050_8d9c_cases },
    { "MSLockResource_1010_2d39", run_MSLockResource_1010_2d39_cases },
    { "MSLockResource_1040_a99c", run_MSLockResource_1040_a99c_cases },
    { "MSLockResource_1050_8dc2", run_MSLockResource_1050_8dc2_cases },
    { "MSLockResource_1060_88a7", run_MSLockResource_1060_88a7_cases },
    { "MSUnlockResource_1010_2d72", run_MSUnlockResource_1010_2d72_cases },
    { "MSUnlockResource_1040_a9bc", run_MSUnlockResource_1040_a9bc_cases },
    { "MSUnlockResource_1050_8e02", run_MSUnlockResource_1050_8e02_cases },
    { "MSReleaseResource_1010_2d8e", run_MSReleaseResource_1010_2d8e_cases },
    { "MSReleaseResource_1040_a9d8", run_MSReleaseResource_1040_a9d8_cases },
    { "MSReleaseResource_1050_8e1e", run_MSReleaseResource_1050_8e1e_cases },
};
const unsigned system_resources_runner_count = sizeof system_resources_runners / sizeof system_resources_runners[0];

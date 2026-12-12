/* host_stubs.c -- stand-ins for what the original routines call outside the game's rules. */
#include "oracle_support.h"

unsigned char messages_shown;
i16 last_message_argument;
long ticks_to_report;
/* How far the clock moves at each reading. */
long ticks_step;
/* The runtime library's generator, as src/host/borland_rtl.c has it. */
unsigned long generator_state;

void *memory_by_handle[MEMORY_HANDLE_COUNT];
unsigned char memory_locks_asked;

__attribute__((weak)) void *MSHLock(int handle)
{
    memory_locks_asked++;
    return handle != 0 ? memory_by_handle[handle] : 0;
}

/* The C++ runtime the original's `new` and `delete` call, which the oracle, linked as C,
 * lacks. This compiler keeps the count of an array of objects with a destructor in a cookie
 * in front of the array that `new[]` gives, which the 1995 compiler did not; a plain `delete`
 * of such an array, as `declaration_of_independence` makes, is given the block the cookie
 * starts. */
#define ARRAY_COOKIE_BYTES 4
#define ARRAYS_HELD 16

extern void *malloc(unsigned size);
extern void free(void *block);

static void *arrays_held[ARRAYS_HELD];

void *allocate_object(unsigned size) __asm__("_Znwj");
void *allocate_array(unsigned size) __asm__("_Znaj");
void release_object(void *object) __asm__("_ZdlPv");
void release_array(void *block) __asm__("_ZdaPv");

void *allocate_object(unsigned size) { return malloc(size); }

void *allocate_array(unsigned size)
{
    void *block = malloc(size);
    int held;

    for (held = 0; held < ARRAYS_HELD; held++) {
        if (arrays_held[held] == 0) {
            arrays_held[held] = block;
            break;
        }
    }
    return block;
}

void release_object(void *object)
{
    void *block = object;
    int held;

    for (held = 0; held < ARRAYS_HELD; held++) {
        if (arrays_held[held] != 0 &&
            (char *)arrays_held[held] + ARRAY_COOKIE_BYTES == (char *)object) {
            block = arrays_held[held];
            arrays_held[held] = 0;
            break;
        }
    }
    free(block);
}

void release_array(void *block)
{
    int held;

    for (held = 0; held < ARRAYS_HELD; held++)
        if (arrays_held[held] == block)
            arrays_held[held] = 0;
    free(block);
}

/* The check a modern compiler adds to `new[]`, which the oracle's counts never fail. */
void __cxa_throw_bad_array_new_length(void) {}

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

long MSGetTicks(void)
{
    long ticks = ticks_to_report;

    ticks_to_report += ticks_step;
    return ticks;
}

void write_generator_state(void)
{
    u32 state = (u32)generator_state;
    write_exactly(&state, sizeof state);
}
